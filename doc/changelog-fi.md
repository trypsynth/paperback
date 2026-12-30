# Versiohistoria

## Versio 1.3

### Lisätty

#### iOS
* Välilehtien alapuolella oleva Kuuntele- ja Lue-tilojen valintakytkin korvaa valikon tilanvaihtokomennot. Kuuntele-tilassa näytetään nykyinen luku, pidempi tekstikatkelma ja liukusäädin, jolla voi siirtyä kirjan eri kohtiin. Lukupalkin säätimet näyttävät painikkeilta.
* Lue-tilassa näytetään kirjan kuvat ja niiden kuvaukset kuvateksteinä.
* Paperbackin omat väriasetukset, paperinsävyisen sivun asetus ja mahdollisuus valita kirjan tekstille päätteellinen fontti. iPadissa rivien pituus pidetään sopivana lukemista varten.
* Kun kirjoja ei ole avoinna, Paperback esittelee ominaisuuksiaan ja näyttää Avaa kirja- ja Kokeile esimerkkikirjaa -painikkeet. Jälkimmäinen avaa englanninkielisen, kuvitetun Liisan seikkailut ihmemaassa -kirjan.

#### Asiakirjojen skannaaminen
* Tallenna skannaus nimellä -toiminnolla skannauksen voi tallentaa myös JPEG-kuvina tai PDF-tiedostona. Kumpikaan ei sisällä tunnistettua tekstiä, vaan pelkät sivujen kuvat.
* Skannaa asiakirja -toiminto tukee Windowsissa dokumenttikameroita, kuten Freedom Scientificin PEARL-kameraa. Skannaa seuraava sivu -painikkeen jokaisella painalluksella otetaan yksi kuva, jota kirkastetaan tekstintunnistusta varten.

#### Tekstistä puheeksi
* Tekstistä puheeksi -toiminto tukee Windowsissa myös 32-bittisiä puheääniä. Jos SAPI 4 -puhesyntetisaattoreita on asennettuna, asetusten Ääni-välilehdellä on käytettävissä erillinen SAPI 4 -vaihtoehto. 32- ja 64-bittiset SAPI 5 -puheäänet näkyvät samassa luettelossa, ja puheäänen nimestä ilmenee, onko se 32- vai 64-bittinen. Valintaruudulla voi piilottaa 32-bittiset puheäänet, joista on asennettuna myös 64-bittinen versio. Vanhan puhesyntetisaattorin kaatuminen ei sulje kirjaa eikä keskeytä lukemista.

#### Uudet tiedostomuodot
* BES-sovelluksella ja muilla samaa tiedostomuotoa käyttävillä muokkaussovelluksilla luodut japaninkieliset pistekirjoitustiedostot (`.bes`, `.bet`), jotka muunnetaan kana-kirjoitukseksi alkuperäiset otsikkomerkinnät säilyttäen.

#### Yleiset
* Windowsissa ja macOSissa kuvat näytetään tekstin osana niihin liittyvien kappaleiden alapuolella.
* VoiceOver tunnistaa macOSissa asiakirjan linkit ja näyttää ne Linkit-roottorissa. Linkin napsauttaminen avaa sen samoin kuin Enter-näppäimen painalluskin.
* Paperback ilmoittaa Amazonista ostettujen Kindle-kirjojen sekä Adoben, Applen ja Readium LCP:n DRM-tekniikalla suojattujen EPUB-kirjojen olevan DRM-suojattuja sen sijaan, että niiden avaaminen epäonnistuisi ilman asianmukaista selitystä.
* Uusi lukemisjärjestysvaihtoehto säilyttää rivinvaihdot ja PDF-tiedoston alkuperäisen lukemisjärjestyksen ilman palstojen tunnistamista. Tämän ansiosta taulukon monirivisten solujen sisältö pysyy yhtenäisenä. Vaihtoehto löytyy asetusten Asiakirjat-välilehdeltä sekä kohdasta Näytä > Lukemisjärjestys. Jos rivinvaihtojen säilyttäminen oli aiemmin valittuna, uusi lukemisjärjestys otetaan automaattisesti käyttöön. Komentorivillä saman lukemisjärjestyksen voi valita komennolla `pb --layout drawn-lines`.
* Jos teksti-, HTML-, Markdown- tai reStructuredText-asiakirjan merkit eivät näy oikein, sen merkistökoodauksen voi vaihtaa Näytä-valikon Merkistökoodaus-kohdasta. Androidissa toiminto löytyy Lisää vaihtoehtoja -valikosta. Komentorivillä saman voi tehdä komennolla `pb --encoding`, ja komento `pb --list-encodings` näyttää luettelon käytettävissä olevista merkistökoodauksista.

### Muutettu
* Tekstitiedostojen vanhemmat merkistökoodaukset, kuten Windows-1250 ja Windows-1251, tunnistetaan aiempaa luotettavammin, kun tiedoston kieli vastaa Paperbackissa tai käyttöjärjestelmässä käytettävää kieltä.
* Lukunäkymän uudessa oletusarvoisessa ulkoasussa teksti rivittyy automaattisesti, fontti on aiempaa suurempi ja otsikot lihavoituja. Marginaalit ja kappalevälit ovat myös käytössä.
* Jos hylkäät päivitysehdotuksen, Paperback odottaa 12 tuntia ennen kuin ehdottaa päivitystä uudelleen sen sijaan, että kysyisi siitä jokaisen käynnistyksen yhteydessä. Voit valita asetusten Yleiset-välilehdellä odotusajaksi yhden tunnin, päivän tai seuraavan käynnistyksen. Tarkista päivitykset -komento toimii edelleen heti.
* Lisää vaihtoehtoja -valikon toiminnot on ryhmitelty iOSissa. Äskettäin avattujen asiakirjojen luettelo avataan Avaa kirja -painikkeen kautta ja Sulje kaikki -toiminto löytyy välilehtien yhteydestä. Sanamäärä-toiminto on poistettu valikosta, mutta sanojen määrä näkyy edelleen Asiakirjan tiedot -kohdassa.
* Asetusten puhenopeudella ja äänenkorkeudella sekä lukupalkin nopeudella on kullakin iOSissa oma VoiceOverilla käytettävä säädin. Edistymisliukusäädin ilmoittaa vain prosenttiosuuden.
* Linuxissa esitetään käyttöönoton yhteydessä samat kysymykset kuin Windowsin asennusohjelmassa. Paperback näkyy Avaa sovelluksella -valikossa kaikkien tuettavien tiedostomuotojen kohdalla, ja tiedostonhallintaohjelmat tunnistavat nyt myös pistekirjoitus-, Info-, OS/2- ja Kindle-tiedostot.

### Korjattu
* Kiinan- ja japaninkielisten kirjojen jokainen kirjoitusmerkki ja kana-merkki lasketaan erilliseksi sanaksi. Tämän ansiosta sanamäärät ja arvioidut lukuajat ovat aiempaa tarkempia.
* Macilla luodut, äänikirjan osia sisältävät ZIP-paketit avautuvat nyt huomattavasti nopeammin, eikä Macin piilotiedostoja enää tulkita ääniraidoiksi.
* iOSin versiossa 27.2 pitkät kappaleet luetaan nyt loppuun asti, eikä seuraavaan kappaleeseen enää siirrytä ennenaikaisesti.
* iOSin lukitusnäytössä näkyy, kuinka pitkälle äänikirjan toisto on edennyt ja mikä äänikirjan kokonaiskesto on.
* Uudelleen käynnistyksen yhteydessä avatut kirjat näkyvät iOSissa avoimina äskettäin avattujen asiakirjojen luettelossa. Jokainen kirja näkyy luettelossa vain kerran ja Paperbackin omaan kansioon tallennetut kirjat löytyvät myös sovelluksen uudelleenasennuksen jälkeen.
* Rivi- ja kappalevälit toimivat nyt oikein Linuxissa.
* Yläindeksit, kuten merkinnän O(n²) numero 2, säilyvät samalla rivillä muun tekstin osana, kun PDF-tiedostoa luetaan palstoittain. Tekstin viimeisen rivin kohdalla oleva sivunumero poistetaan, jotta lauseen lukeminen ei keskeydy.

## Versio 1.2

### Lisätty

#### Asiakirjan skannaaminen
* Tiedosto > Skannaa asiakirja -toiminnolla voit skannata paperiasiakirjoja skannerin lasilta tai arkinsyöttölaitteella joko yksi- tai kaksipuolisesti. Paperback käyttää käyttöjärjestelmän omaa skannaustukea, joka mahdollistaa myös verkkoskannereiden käytön. Sovellus ilmoittaa skannauksen jokaisesta vaiheesta, käsittelee sivut tekstintunnistuksella sitä mukaa kuin niitä skannataan ja kääntää ylösalaisin tai vinossa skannatut sivut automaattisesti oikein päin. Skannaus avautuu Paperbackissa luettavana asiakirjana, josta voi etsiä tekstiä ja jonka voi viedä  muihin tiedostomuotoihin.
* Skannaa uudelleen -toiminnolla voit korvata epäonnistuneen skannauksen. Kaksipuolisista skannauksista voidaan jättää pois tyhjät puolet. Tallenna skannaus nimellä -toiminnolla voit tallentaa skannauksen tunnistettuine teksteineen haluamaasi sijaintiin. Jos Paperback kaatuu, kaikki kesken jääneen skannauksen siihen mennessä valmistuneet sivut palautetaan.

#### Tekstistä puheeksi
* Minkä tahansa asiakirjan voi luettaa tekstistä puheeksi -toiminnolla Windowsissa OneCore- tai SAPI 5 -puheäänillä ja macOSissa järjestelmän omilla puheäänillä. `Ctrl+Välilyönti` aloittaa ja keskeyttää lukemisen, kelausnäppäimillä voi siirtyä kappaleiden välillä, ja nopeuden sekä äänenvoimakkuuden säätönäppäimet toimivat samoin kuin äänikirjoissa.
* Valitse puheääni, puhenopeus, äänenkorkeus ja kappaleiden välinen tauko Asetusten Ääni-välilehdellä. Voit kokeilla asetuksia Toista näyte -painikkeella ja määrittää yksittäiselle kirjalle oman puheäänen.
* Lukeminen alkaa kohdistimen kohdalta ja jatkuu uudesta kohdasta aina kohdistinta siirtäessäsi. Kohdistin siirtyy lukemisen aikana sanasta toiseen sitä mukaa kuin ne luetaan.
* Asetusten Ääni-välilehdellä olevan käyttäjän sanaston avulla voi muuttaa sanojen lukutapaa. Kukin sääntö korvaa tietyn sanan tai muun tekstin. Säännöt voivat kohdistua kokonaisiin sanoihin tai niissä voidaan käyttää säännöllisiä lausekkeita. Sääntöjä on myös mahdollista ottaa käyttöön tai poistaa käytöstä.

#### Pistekirjoitus
* Braille Ready File -tiedostojen (`.brf`) ja PEF-kirjojen pistekirjoitus muunnetaan avattaessa tavalliseksi tekstiksi Asetuksissa valitun pistetaulukon avulla.
* eBraille-kirjat (`.ebrl`) avataan ensisijaisesti tavallisena tekstinä. Jos sitä ei ole, pistekirjoitus muunnetaan tavalliseksi tekstiksi kirjassa määritetyn pistetaulukon avulla.
* National Library Service -palvelun BARD-pistekirjat avataan kaikkine niteineen yhtenä kirjana joko ZIP-paketista tai sen purkamisen jälkeen `.bopf`-tiedostosta. Pistekirjoitus muunnetaan tavalliseksi tekstiksi paketissa määritetyn pistetaulukon avulla.
* Asetusten Asiakirjat-välilehdellä voi määrittää, että pistekirjat säilytetään Unicode-pistekirjoituksena pistenäytöllä lukemista varten. Tällöin ruudunlukija näyttää alkuperäisen pistekirjoituksen sen sijaan, että tavallinen teksti muunnettaisiin uudelleen pistekirjoitukseksi. Komentokehotteessa annettava `pb --keep-braille` -komento toimii samoin.
* Myös eri maiden pistekirjoituksen ASCII-koodauksilla tallennetut tiedostot tunnistetaan. Tällaisia koodauksia käytetään esimerkiksi Norjassa, Tanskassa, Ranskassa, Espanjassa, Slovakiassa, Tšekissä ja Unkarissa.

#### Asiakirjojen muuntaminen Scribe for Documents -palvelulla
* Voit muuntaa asiakirjoja Windowsissa ja macOSissa Pneuma Solutionsin Scribe for Documents -palvelulla valitsemalla Palvelut > Scribe > Muunna asiakirja. Sivut tulevat luettaviksi sitä mukaa kuin niiden muunnos valmistuu. Avoinna olevan asiakirjan muunnos näytetään kyseisen asiakirjan välilehdellä.
* Kirjaudu Scribe-palveluun asetusikkunan Scribe-välilehdellä. Samalla välilehdellä voit myös tarkistaa jäljellä olevien Scribe-sivujen määrän ja määrittää tilisi uusien muunnosten oletusasetukset.
* Palvelut > Scribe > Omat asiakirjat -toiminnolla voit avata uudelleen aiemmin muuntamiasi asiakirjoja tai siirtää niitä roskakoriin.

#### Uudet tiedostomuodot
* XPS- ja OpenXPS-asiakirjat.
* RAR-paketit ja RAR-muodossa olevat sarjakuvat (`.cbr`).
* Pakkaamattomat, gzip-pakatut sekä useaan tiedostoon jaetut GNU Info -ohjeet valikkoineen, ristiviittauksineen ja hakemistoineen.
* OS/2:n ohjetiedostot ja -kirjat kuvineen ja linkkeineen (`.inf`, `.hlp`).
* PalmDOC-kirjat.
* `.shtml`-sivut ja pakkaamattomat EPUB-kirjat, jotka avataan niiden `.opf`-tiedostosta.
* MP3- tai M4B-tiedostoja sisältävä ZIP-paketti avataan yhtenä äänikirjana.
* Qt Assistantin ja Qt Creatorin lukemat ohjetiedostot, kuten ohjelmistokehyksen itsensä ja CMake-ohjelman dokumentaatio (`.qch`).
* QRead-kirjat eli sovelluksen avaamien kirjojen tallennetut kopiot (`.qrd`). Ne avautuvat ensimmäisellä kerralla kohdasta, johon lukeminen QReadissa jäi.
 
#### Äänikirjat
* Siirry aikaan -toiminnolla (`Ctrl+J`) voi siirtyä äänitteen haluttuun kohtaan antamalla ajan, esimerkiksi `1:23:45` tai `+5:00`.
* `=` ilmoittaa myös kirjan nykyisen toistokohdan ja kokonaiskeston. `Vaihto+=` ilmoittaa samat tiedot nykyisestä luvusta. Toiminto löytyy myös Ääni-valikosta nimellä Ilmoita luvun edistyminen.
* Siirry prosenttiin -toiminto aloittaa toiston suoraan valitusta kohdasta eikä kyseisen luvun alusta.
* Äänikirjan toistoa voi ohjata kuulokkeiden toisto-, tauko- ja kelauspainikkeilla. Jos oletusarvoinen äänentoistolaite vaihtuu, toisto alkaa käyttää automaattisesti uutta oletuslaitetta.

#### Yleiset
* Ohje-valikon Ilmoita ongelmasta -toiminnolla voi lähettää raportin ilmenneestä ongelmasta. Toimintoa tarjotaan myös seuraavan käynnistyksen yhteydessä, jos Paperback sulkeutui odottamattomasti.
* Tekstimuotoisessa kirjassa `Vaihto+=` ilmoittaa luvun lukemisen edistymisen ja jäljellä olevien sanojen määrän.
* EPUB- ja HTML-kirjoissa näytetään myös kuvauksettomat kuvat, jos ne ovat riittävän suuria ollakseen kirjan varsinaista sisältöä, kuten skannattuja kirjeitä tai kuvituksia.
* Kaavoihin voi siirtyä myös silloin, kun ne ovat linkkejä tai sijaitsevat taulukon soluissa.
* Sisennetyt lainaukset, kuvat, määritelmäluettelot, sivuhuomautukset, rivinvaihdot sekä ylä- ja alaindeksit säilyvät HTML-muotoon vietäessä.
* Ruudunlukijat ilmoittavat Windowsissa asiakirjaa luettaessa linkkien kohdalla ”linkki”. Linkin voi avata napsauttamalla tai painamalla `Enter`-näppäintä.
* PDF-asiakirjojen virheellistä lukemisjärjestystä voi korjata uudella lukemisjärjestyksen asetuksella, joka löytyy Asetukset-ikkunan Asiakirjat-välilehdeltä ja asiakirjakohtaisesti Näytä-valikon Lukemisjärjestys-kohdasta. Palstoittainen asettelu tunnistaa palstat tekstin sijainnin perusteella asiakirjan oman lukemisjärjestyksen sijaan. Myös rivinvaihdot voidaan säilyttää. Uusi asetus korvaa aiemman asetuksen, jolla rivit pidettiin erillisinä. Sama toiminto on käytettävissä `pb`-komentorivityökalun `--layout` -valitsimella.

#### iOS ja Android
* Siirry-toiminnossa on äänikirjoille tarkoitettu Aika-tila, jonka voi avata iPadin näppäimistöllä painamalla `Cmd+J`. Toistonäkymässä näytetään nykyinen toistokohta ja kirjan kokonaiskesto.
* Navigointitarkkuuden valinta tallennetaan kirjakohtaisesti.
* Lisää vaihtoehtoja -valikon Sulje kaikki -toiminto sulkee kaikki avoimet asiakirjat.
* Lukunäkymän yläpalkissa on painike kirjanmerkkien ja muistiinpanojen käsittelyä varten. Muistiinpano lisätään tai kirjanmerkkiluettelo avataan painamalla kyseistä painiketta pitkään tai käyttämällä sen ruudunlukijatoimintoja. Kirjanmerkit ja muistiinpanot tallennetaan mobiili- ja työpöytäversioissa samalla tavalla, joten ne ovat helposti siirrettävissä versioiden välillä kopioimalla kirjojen `.paperback`-tiedostot. Myös työpöytäversion kirjanmerkkipikanäppäimet toimivat näppäimistöä käytettäessä.
* Tekstistä puheeksi -lukupalkin alapuolella näkyvän edistymistiedon voi vaihtaa näyttämään luvun edistymistä napauttamalla sitä. Näytettäviä tietoja ovat luvun nimi, luettu osuus prosentteina ja jäljellä olevien sanojen määrä tai äänikirjan tapauksessa luvun aikatiedot.
* PDF-asiakirjojen virheellisen lukemisjärjestyksen korjaamiseen tarkoitettu lukemisjärjestyksen asetus löytyy Asetukset-ikkunasta ja PDF- sekä XPS-asiakirjoille tiedostokohtaisesti Lisää vaihtoehtoja -valikosta.
* Android-version Asetukset-ikkunaan on lisätty käyttäjän sanasto, ja molemmat mobiiliversiot käsittelevät nyt sen sääntöjä täsmälleen samalla tavalla kuin työpöytäversio. iOSissa aiemmin tallennetut säännöt siirretään automaattisesti sovelluksen ensimmäisen käynnistyksen yhteydessä.

#### pb
* Paperbackin pb-komentorivityökalu käsittelee useimpia tekstimuotoja 2–4 kertaa aiempaa nopeammin ja pystyy muuntamaan useita asiakirjoja samanaikaisesti. Muunnosten enimmäismäärä määräytyy suorittimien määrän tai `--jobs`-valitsimella annetun arvon perusteella.
* `--braille-table`-valitsin määrittää pistekirjan pistetaulukon, `--list-braille-tables` luettelee käytettävissä olevat pistetaulukot ja `--version` näyttää pb:n versionumeron.

### Muutettu
* Asetukset on ryhmitelty aihealueittain kuudelle eri välilehdelle.
* PDF-asiakirjat, laajat CHM-muodossa olevat hakuteokset ja MOBI-kirjat avautuvat aiempaa nopeammin.
* Windows-version asennusohjelmassa on aiempaa vähemmän valintoja. Paperback näkyy Avaa sovelluksessa -valikossa kaikkien tuettujen tiedostomuotojen kohdalla, ja oletussovellukseksi määrittämistä tarjotaan vain EPUB-kirjoille ja PDF-asiakirjoille. Käynnistä-valikon pikakuvake luodaan nyt oletusarvoisesti.
* Windows-version asennusohjelma avautuu Windowsin näyttökielellä, jos Paperback tukee sitä. Muussa tapauksessa asennusohjelma pyytää valitsemaan käytettävän kielen.

### Korjattu

#### Yleiset
* Välimerkkejä sisältävät pikanäppäimet toimivat kaikilla näppäimistöasetteluilla. Niiden toiminta perustuu näppäinten fyysisiin sijainteihin yhdysvaltalaisella näppäimistöllä.
* Paperback ei enää lakkaa vastaamasta, kun Asetukset avataan `Vaihto`-näppäintä ja välimerkkiä käyttävällä pikanäppäimellä tai komentoriviltä avataan tiedosto, jota ei voida lukea. Jumiutumista ei enää tapahdu myöskään silloin, kun tekstintunnistuksen tulokset avautuvat, toisesta Paperbackin kopiosta lähetetty tiedosto avataan tai uniajastimen ilmoitus puhutaan valintaikkunan ollessa avoinna.
* Erittäin monitasoiset HTML- ja XML-asiakirjarakenteet eivät enää aiheuta sovelluksen kaatumista.
* Jos asetustiedostoa ei voida avata, se säilytetään `.bad`-päätteisenä eikä sitä korvata uudella. Tallennus ei myöskään enää jätä asetustiedostoa keskeneräiseksi.
* Tiedosto-valikon Lopeta-komento tallentaa ikkunan koon ja avoinna olevan välilehden sekä poistaa ilmoitusalueen kuvakkeen.
* Paperback ei enää kuormita suoritinydintä tarpeettomasti ollessaan piilotettuna ilmoitusalueelle. Suljettujen valintaikkunoiden muistinkäyttö on myös korjattu.
* Jos Paperback on jo käynnissä, useiden tiedostojen avaaminen avaa nyt ne kaikki.
* Asiakirjan nimi ilmoitetaan heti sen avautuessa riippumatta siitä, sulkeutuuko valintaikkuna ensin.
* Sisällysluettelossa ilmoitetaan luvun nimen lisäksi sen numero.
* Lukukohta ei enää siirry macOSissa ja Linuxissa asiakirjan loppuun, jos se on liian suuri kerralla avattavaksi, eikä virheellistä sijaintia enää tallenneta lukukohdaksi.
* Äänentoisto jatkuu macOSissa uudella oletusarvoisella äänilaitteella esimerkiksi kuulokkeita irrotettaessa, eikä Paperbackia tarvitse enää käynnistää uudelleen.
* VoiceOver lukee macOSissa kunkin asetusryhmän ohjausobjektit ryhmän osana, ilmoittaa numerokenttien, kuten Lukunopeus-kentän, nimet niiden selitteiden mukaisesti eikä enää lue pudotusvalikon nimeä kahdesti.

#### Asiakirjat
* Taulukoiden avulla asetellut sivut luetaan tavallisena tekstinä, jolloin Etsi-toiminto, `Enter`-näppäin ja otsikoiden käsittely toimivat niissä oikein.
* Word-asiakirjojen numeroitujen luetteloiden numerointi alkaa aina määritetystä aloitusnumerosta, kun numerointi aloitetaan alusta.
* OpenDocument-taulukoiden otsikkorivien ja riviryhmien sisältämiä rivejä ei enää jätetä pois.
* DTBook-kirjojen sisäkkäisten luetteloiden tasot säilytetään.
* Vioittuneet MOBI-tiedostot eivät enää kaada sovellusta.
* Jos man-ohjesivu ohjaa toiselle ohjesivulle, jota ei löydy, puuttuvan sivun nimi ilmoitetaan.
* Keski-Euroopassa ja muissa maissa käytettävillä kansallisilla koodisivuilla tallennetut tekstitiedostot sekä DOS-tekstitiedostot avautuvat nyt oikein ilman sanojen keskelle ilmestyviä virheellisiä merkkejä.
* Sisällysluettelon kohdasta siirrytään otsikkorivin alkuun, vaikka sen ankkuri sijaitsisi rivin keskellä, esimerkiksi ison alkukirjaimen perässä. Otsikko luetaan alkuperäisessä järjestyksessään.
* Markdown-vienti ei enää lisää tyhjiä lihavointi- tai kursivointimerkintöjä.

#### iOS ja Android
* iOS: Tekstistä puheeksi -toiminnolla lukeminen ei enää pysähdy ensimmäisen kappaleen jälkeen iOS 27.3:ssa.
* iOS: Ladatun kirjan sulkeminen toimii nyt oikein.
* Android: Samalla rivillä emojin jäljessä olevia linkkejä, kuvia ja taulukoita ei enää sijoiteta väärään kohtaan.
* Avoinna oleva asiakirja suljetaan, kun se poistetaan äskettäin avattujen asiakirjojen luettelosta. Toiminnallisuus on nyt sama kuin Windows-versiossa.
* iOS: VoiceOver ei enää tarjoa Poista-toimintoa kahdesti äskettäin avattujen asiakirjojen luettelossa. Lisäksi Tekstin koko- ja Kappaleiden välinen tauko -asetukset näkyvät kumpikin omana säädettävänä ohjausobjektinaan.

#### Linux
* Linux-versio toimii taas Ubuntu 24.04:ssä ja muissa järjestelmissä, joissa käytetään samaa glibc-kirjaston versiota.
* Käynnissä olevaan Paperbackiin lähetetty tiedosto avautuu heti.

## Versio 1.1

### Lisätty

#### Yleiset
* Unkarinkielinen käännös ja käyttöohje.
* Avaa asiakirjoja URL-osoitteista kaikilla alustoilla. `F5` lataa ne uudelleen.
* `F5` päivittää asiakirjan.
* `Ctrl+1–9` siirtää johonkin yhdeksästä ensimmäisestä avoinna olevasta asiakirjasta.
* `Ctrl+Sarkain` ja `Ctrl+Vaihto+Sarkain` vaihtavat asiakirjaa macOSissa ja Linuxissa.
* Valitut asiakirjat avautuvat omiin välilehtiinsä Avaa- ja Kaikki asiakirjat -valintaikkunoista.
* Kuvan tallennus pikavalikosta.
* Kirjanmerkkien ja muistiinpanojen vienti teksti- tai HTML-muodossa.
* Lokitason määrittämisen ja Etsi-toiminnon hakutuloksen valitsemisen asetukset.
* Ikkunan pikanäppäimeksi voi määrittää minkä tahansa näppäimen Pikanäppäimet-valintaikkunan uudella Järjestelmänlaajuiset-välilehdellä.
* Kopioinnin yhteydessä ilmoitetaan kopioidun tekstin määrä, ja teksti säilyy leikepöydällä myös Paperbackin sulkemisen jälkeen.
* Jokaisella valikkokomennolla on oma pikanäppäimensä kaikissa tuetuissa kielissä.
* Jos ZIP-pakettia ei voida lukea sellaisenaan, sen sisältämät asiakirjat näytetään luettelona.

#### Uudet tiedostomuodot
* Word for Windows 1 ja 2, Word for DOS, Word for Mac 4 ja 5 sekä Word 6:n ja 95:n Unicode-versiot.
* PowerPoint 95.
* ZIP-pakattu FictionBook (`.fb2.zip`).
* DAISY 3 -kirjat, joissa on vain ZIP-pakattu DTBook-asiakirja tai pelkkää ääntä.

#### Tekstintunnistus
* Tekstintunnistus Linuxissa Tesseractin avulla.
* Tunnista nykyisen sivun teksti (`Ctrl+Vaihto+R`) suorittaa tekstintunnistuksen uudelleen, vaikka sivulla olisi jo tekstiä.
* `Enter`-näppäimen painaminen kuvan kohdalla tunnistaa sen tekstin.
* Tekstintunnistus säilyttää sivun asettelun ja tallentaa tunnistetun tekstin myöhempää käyttöä varten.
* Usean sivun tekstintunnistuksella on mahdollista tunnistaa uudelleen myös tekstiä sisältäviä sivuja. Se käsittelee useita sivuja samanaikaisesti, ja tunnistus keskeytetään asiakirjaa suljettaessa.

#### Äänikirjat
* Toistonopeuden voi säätää kaikilla alustoilla jopa nelinkertaiseksi, ja valittu nopeus säilyy myös sovelluksen uudelleenkäynnistyksen jälkeen.
* Äänenvoimakkuuden säätimet.

#### PDF-asiakirjat
* Uusi PDF-moottori, joka on aiempaa nopeampi, hyödyntää kaikkia suorittimen ytimiä eikä tarvitse pdfium-kirjastoa.
* Otsikoiden tunnistaminen myös rakenteellisesti merkitsemättömiltä sivuilta sekä aiempaa paremmat asiakirjojen nimet.
* Asetus, joka säilyttää sivujen toistuvat ylä- ja alatunnisteet.

#### Muut asiakirjat
* Word: numeroitujen ja luettelomerkittyjen luetteloiden, ala- ja loppuviitteiden, kommenttien, kuvien vaihtoehtoisten tekstien, luetteloissa navigoimisen sekä Wordin omien sivujakojen tuki.
* OpenDocument: loppuviitteet ja kommentit näytetään tekstin lopussa.
* Asiakirjojen nimet ja tekijätiedot luetaan Word-, PowerPoint-, OpenDocument-, RTF-, Markdown- ja reStructuredText-tiedostojen metatiedoista.
* Sarjakuvat: nimi, käsikirjoittaja, sivutyypit ja kirjanmerkit luetaan ComicInfo.xml-tiedostosta.
* FB2: otsikot, sisällysluettelo ja runojen säkeiden erottaminen omille riveilleen.
* MOBI-, KF8- ja ZIP-pakattujen DAISY-kirjojen kuvat on mahdollista tallentaa ja niissä oleva teksti tunnistaa tekstintunnistuksen avulla.
* Dollarimerkeillä rajattujen matemaattisten kaavojen tunnistaminen Markdown-asiakirjoissa.
* Sphinx-direktiivien tuki reStructuredText-asiakirjoissa.
* Kuvien kohdalla lukee [Kuva], jos niillä ei ole kuvauksia.

#### iOS ja Android
* Asetuksiin on lisätty kielen valintakohta.
* Asiakirjan tiedot -toiminto näyttää lukemisen edistymisen sekä äänikirjan tiedostojen määrän ja kokonaiskeston.
* Tekstitilan asetus tallennetaan.
* Tekstistä puheeksi -toiminnolla lukeminen jatkuu keskeytyksettä haun jälkeen.
* iOS: Tekstitila on uudistettu VoiceOveria varten. Lue kaikki -toiminto lukee koko kirjan, roottoritoiminnoilla voi siirtyä kaikkialle kirjan sisältöön, luettelot ja taulukot tunnistetaan oikein, kolmen sormen pyyhkäisyllä vaihdetaan sivua ja kolmen sormen napautuksella ilmoitetaan sivunumero ja lukemisen edistyminen prosentteina.
* iOS: Kullekin kirjalle voi määrittää oman puheäänen, puhenopeuden ja äänenkorkeuden kirjakohtaisissa puheasetuksissa.
* iOS: Salasanalla suojattujen asiakirjojen tuki.
* iOS: ZIP-pakattuja DAISY-kirjoja ja MP3-äänikirjoja voi jakaa Paperbackiin muista sovelluksista.
* iOS: Uniajastin pysäyttää myös äänikirjojen toiston.
* iOS: Slovakin ja ukrainan kielen tuki.
* Android: Puhenopeuden ja äänenkorkeuden muutokset vaikuttavat myös parhaillaan luettavaan kappaleeseen ja toimivat järjestelmän oletusarvoisella puhemoottorilla.
* Android: Toimii myös x86_64-arkkitehtuuriin perustuvissa laitteissa.

#### macOS
* Yleissovellus, joka toimii suoraan sekä Intel- että Apple Silicon -suorittimilla.
* Sovelluksen mukana toimitetaan pb-komentorivityökalu.

#### pb-komentorivityökalu
* Muunna yksittäisiä sivuja, kokonaisia kansioita, tiedostoluettelossa olevia tiedostoja (`--files-from`) tai URL-osoitteista avattuja asiakirjoja.

### Muutettu
* Valikkorivin rakenne on uudistettu, ja siinä on nyt kahdeksan valikkoa.
* Tilarivillä lukee nyt ”Edistyminen” aiemman ”Lukeminen”-tekstin sijaan.
* Valikkokomentojen suorittamisesta ilmoitetaan nyt selvästi valikon sulkeutuessa.
* Paperback suljetaan normaalisti päivityksen yhteydessä ja tuodaan etualalle uudelleenkäynnistyksen jälkeen.
* Erittäin suurten tekstitiedostojen avaaminen kuluttaa huomattavasti vähemmän muistia, eikä neljän gigatavun kokorajoitusta enää ole.
* MOBI-, Word- ja HTML-tiedostojen muuntaminen, Etsi kaikki -toiminto sekä Kaikki asiakirjat -ikkunassa hakeminen ovat aiempaa nopeampia.
* Windows-version ohjelmatiedoston koko on pienentynyt kolmella megatavulla.

### Korjattu

#### Yleiset
* Välimerkkejä käyttävät pikanäppäimet toimivat myös näppäimistöasetteluilla, joissa välimerkkien kirjoittamiseen tarvitaan Vaihto-näppäintä. Pikanäppäinasetuksissa ilmoitetaan pikanäppäimistä, joita ei voi käyttää nykyisellä näppäimistöasettelulla.
* Kohdistus palaa asiakirjaan `Win+D`-näppäinyhdistelmän käytön jälkeen.
* Kaatumisia, jotka aiheutuivat uuden asiakirjan kirjanmerkkien avaamisesta, Etsi kaikki -toiminnon käytöstä ja joidenkin vioittuneiden MOBI-tiedostojen avaamisesta.
* Etsi-toiminto valitsee säännöllisiä lausekkeita käytettäessä koko hakutuloksen.
* Tilarivillä ei enää vaihdella äänentoiston ja tekstin edistymistietojen välillä äänikirjan ollessa avoinna.
* Sanamäärään lasketaan mukaan myös tekstintunnistuksella tunnistettu teksti.
* Skannatuilla sivuilla ei enää ilmoiteta erikseen sivun kuvaa.
* Asennusohjelman PATH-asetus.
* Päivitystoiminto löytää Linuxissa lataamansa tiedostot, ja AppImage päivitetään AppImage-muodossa.
* Word- ja OpenDocument-asiakirjojen kommenttirivi näytetään nyt käännettynä.

#### Asiakirjat
* Windows Write -tiedostot avautuivat binäärimuodossa.
* PDF: Tekstin toistuminen sivunvaihtojen kohdalla rakenteellisesti merkityissä PDF-asiakirjoissa, toisen palstan lukeminen ennen ensimmäistä, välilyöntien ja rivin lopussa olevien yhdysmerkkien katoaminen, Type 3 -fontteja käyttävän tekstin käsittely sekä sisällysluetteloiden pisteviivat.
* RTF: Pelkät CR-rivinvaihdot, ajatusviivoilla merkityt luettelot, ensimmäistä kappaletta edeltävä teksti, aksenttimerkkejä ja kiinalaisia, japanilaisia tai korealaisia merkkejä sisältävän tekstin käsittely, kenoviivan koodauksen jälkeisen tekstin katoaminen sekä .doc-tarkenteella tallennettujen RTF-tiedostojen käsittely.
* Sellaisten Word- ja PowerPoint-tiedostojen avaaminen, joiden tiedostorakenne on vioittunut mutta jotka Microsoft Word pystyy silti avaamaan.
* Tekstin käsittely Wordin muutosmerkinnöissä, kentissä ja taulukon soluissa.
* PowerPoint-esitysten linkkien, tekstiä sisältämättömien diojen ja emojien käsittely.
* Taulukon soluissa olevien `<`- ja `&`-merkkien käsittely Word-, PowerPoint- ja OpenDocument-tiedostoissa.
* LibreOfficen uusilla versioilla luotujen salasanasuojattujen OpenDocument-tiedostojen avaaminen.
* CHM-tiedostojen koodisivujen ja HTML- sekä DAISY-tiedostojen merkistökoodausten tunnistaminen.
* ZIP-pakattujen DAISY-kirjojen viittausten virheellisen kirjainkoon käsittely sekä ongelma, jonka vuoksi DAISY 2.02 -kirjojen luvuista luettiin vain ensimmäinen lause.
* `.so`-direktiivillä toiseen ohjesivuun viittaavien man-ohjesivujen käsittely.
* Markdown-asiakirjojen alussa olevien metatietojen lukeminen tavallisena tekstinä.

#### macOS
* Rivien alkuun siirtyminen, toimintojen käynnistäminen näppäimistöllä ja kopioinnista annettavat ilmoitukset.
* VoiceOverin pikavalikkokomento avaa nyt Paperbackin oman pikavalikon.
* Valikkokomentojen pikanäppäinten ilmoittaminen ei enää keskeytä komentojen suorittamisesta annettavia ilmoituksia.

#### iOS ja Android
* iOS: Sovelluksen käynnistyminen ei enää keskeydy suuria kirjoja palautettaessa.
* iOS: Sovellus avautuu uudelleen sille välilehdelle, jolla olit lukemassa. Välilehden sulkeminen ei enää käynnistä edellisen kirjan tekstistä puheeksi -lukutoimintoa, ja äskettäin avatut asiakirjat säilyvät oikeassa järjestyksessä.
* iOS: Äänikirjojen sisältöä ei enää pureta uudelleen jokaisella käynnistyskerralla.
* iOS: Käyttäjän sanaston säännöllisissä lausekkeissa voi nyt käyttää `\1`-takaisinviittausta.
* Android: Salasanalla suojattujen asiakirjojen lukeminen tekstistä puheeksi -toiminnolla.
* Android: Edellinen-komento ei enää aloita ensimmäisen kappaleen tekstistä puheeksi -toiminnolla lukemista uudelleen asiakirjan alussa, eikä tekstitilan vieritys enää siirrä odottamatta toiseen kohtaan.
* Android: Akkua kuluu nyt vähemmän tekstistä puheeksi -toiminnolla luettaessa ja sen ollessa keskeytettynä.

## Versio 1.0

Tämä on ensimmäinen julkaisu kaikille viidelle alustalle: Windowsille, macOSille, Linuxille, iOSille ja Androidille. iOS- ja Android-sovellukset ovat saatavilla App Storesta ja Google Playsta.

### Lisätty

#### Yleistä
* Linux-tuki AppImage- ja tar.gz-paketteina sekä työpöytäintegraatiolla, jonka ansiosta asiakirjat avautuvat suoraan tiedostonhallinnasta.
* Valinnan alkukohdan merkitseminen näppäinyhdistelmällä `Alt+F9`, valinnan alkukohdan ja nykyisen sijainnin välisen tekstin kopiointi näppäinyhdistelmällä `Alt+F10` ja valinnan alkukohtaan palaaminen näppäinyhdistelmällä `Alt+Vaihto+F9`. Näin voit kopioida pitkän tekstijakson tarvitsematta valita sitä Vaihto- ja nuolinäppäimillä. Kaikki kolme toimintoa löytyvät Työkalut-valikon kohdasta Valitse ja kopioi.
* =-näppäin ilmoittaa nyt sekä prosenttiarvon että sivunumeron (esim. ”15 %, sivu 30”). Toiminto säilyy ennallaan, jos asiakirjassa ei ole sivunumeroita.
* Tietoja-ikkunassa näkyvät nyt Paperbackin lisenssi ja kaikki kääntäjät.
* Ukrainankielinen käännös.

#### Uudet tiedostomuodot
* Sarjakuvapaketit (`.cbz`).
* Lukuihin jaetut M4B-äänikirjat.
* Gzip-pakatut tai pakkaamattomat `man`- ja BSD `mdoc` -muodossa olevat man-sivut.
* Tavalliset ja lukuihin jaetut MP3-äänikirjat.
* reStructuredText-asiakirjat.
* Windows Write -tiedostot (`.wri`).
* WinHelp-ohjetiedostot (`.hlp`).
* Word 6- ja 95-asiakirjat.

#### Tekstintunnistus
* Skannatuille PDF-asiakirjojen sivuille voidaan nyt suorittaa tekstintunnistus Windowsin ja macOSin omalla tekstintunnistustoiminnolla. Suorita tunnistus skannatulle sivulle painamalla `Enter` sen kohdalla tai käytä tietylle sivualueelle usean sivun tunnistusta (`Ctrl+Vaihto+O`).

#### Navigointi
* EPUB- ja HTML-tiedostojen MathML-kaavat näytetään AsciiMath-muodossa MathCATia käyttäen. Navigoi kaavojen välillä painamalla `M` tai `Vaihto+M` ja avaa alkuperäinen MathML kaavanäkymässä painamalla `Enter` tai `Välilyönti`.
* Etsi-valintaikkunassa on uusi Etsi kaikki -painike, joka näyttää kaikki hakusanan sisältävät rivit, mikä mahdollistaa siirtymisen suoraan halutulle riville.
* Elementtilista (`F7`) näyttää nyt asiakirjan taulukot, luettelot ja sivut.
* Siirry riville-, Siirry sivulle- ja Siirry prosenttiin -toiminnot tukevat nyt merkintöjä `+n` ja `-n`, joilla voit siirtyä suhteessa nykyiseen sijaintiisi.
* EPUB- ja MOBI-kirjat sekä CHM-ohjetiedostot, joissa ei ole omia otsikoita, saavat nyt otsikkonavigoinnin sisällysluettelostaan.
* KF8- eli AZW3-kirjat tukevat nyt luvuittain navigointia.
* Pelkän kuvan sisältävillä EPUB-kirjan sivuilla näytetään nyt kuvasta ilmoittava rivi, jotta niille on mahdollista siirtyä, eikä niitä enää ohiteta.

#### Äänikirjat
* Toistonopeuden muuttaminen puolikkaasta kolminkertaiseen. Käytä näppäinyhdistelmiä `Ctrl+Vaihto+.` ja `Ctrl+Vaihto+,` tai Työkalut-valikkoa.
* Äänikirjojen kirjanmerkit ja muistiinpanot muistavat nyt tarkan kohdan, johon ne lisättiin.
* Seuraava ja edellinen sijainti (`Alt+Vasen nuoli` ja `Alt+Oikea nuoli`) toimivat nyt äänikirjoissa.
* Äänikirjan kuuntelun edistymistä mitataan nyt tallenteen keston perusteella, joten Siirry prosenttiin -komento ja tilarivi näyttävät kirjan todellisen kohdan.

#### Äskettäin avatut asiakirjat
* Tyhjennä äskettäin avattujen luettelo -toiminto Äskettäin avatut -alivalikkoon.

#### PDF-asiakirjat
* Asetus, joka pitää PDF-tiedoston kaikki rivit erillisinä sen sijaan, että ne yhdistettäisiin kappaleiksi.
* PDF-tiedostojen kuvat ja kuvitukset ilmoitetaan.
* PDF-tiedostojen merkitsemättömät kuvat ilmoitetaan nyt, jos tiedostossa on lukemisjärjestys, eikä niitä enää jätetä kirjasta kokonaan pois.

#### Selainnäkymä
* Selainnäkymässä voidaan nyt avata mikä tahansa asiakirja , eikä pelkästään EPUB-, HTML- ja Markdown-tiedostoja.

#### Luettavuus
* Otsikot näytetään nyt niiden tasoa vastaavassa koossa, ja kuvat sekä taulukot erotetaan selkeästi ympäröivästä tekstistä.

#### Pb-komentorivityökalu
* Komento `pb --list-formats` näyttää luettelon kaikista tiedostomuodoista, joita pb pystyy lukemaan.
* Työkalu ilmoittaa nyt, mitä tiedostoa se ei voinut lukea ja miksi.

### Korjattu

#### Yleiset
* Sovelluksen käynnistyksen yhteydessä uudelleen avatun kirjan lukeminen alkaa nyt heti eikä vasta sulkemisen ja uudelleen avaamisen jälkeen.
* Asiakirjan, jonka tiedostoa ei enää löydy, voi nyt poistaa Kaikki asiakirjat -luettelosta. Aiemmin se jäi luetteloon poiston vahvistamisesta huolimatta.
* Kaatuminen Paperbackia suljettaessa.
* Ikkuna piilotetaan nyt heti Paperbackia suljettaessa sen sijaan, että se jäisi näkyviin tallennuksen ajaksi.
* Suurikokoiset kirjat, joissa on vähän muotoilua, avautuvat nyt noin puolet nopeammin.
* Ruudunlukija ei enää keskeytä valikosta valittujen toimintojen aiheuttamia ilmoituksia, kuten ”Asiakirjassa ei ole äänitettä”.
* Avaa viimeksi suljettu -toiminto ei ole enää käytettävissä asiakirjan avaamisen jälkeen, jos uudelleen avattavia tiedostoja ei ole.
* Paperback ei enää yritä toistuvasti avata äskettäin avattujen asiakirjojen luettelosta hävinneitä asiakirjoja, ja luetteloon tallennettavien asiakirjojen määrää on myös rajoitettu.
* Vanha INI-asetustiedosto poistetaan sen jälkeen, kun se on siirretty uuteen muotoon.
* Fontin- ja värinmääritysikkunoiden otsikot sekä Vie muodossa -valikko on nyt käännetty vietnamiksi.
* Päivityksen jälkeen uudelleen käynnistyvän sovelluksen ikkuna siirtyy nyt etualalle sen sijaan, että jäisi Alt+Sarkain-järjestyksessä viimeiseksi.
* Automaattinen rivitys otetaan nyt käyttöön suurikokoisissa asiakirjoissa heti sen sijaan, että koko tiedosto avattaisiin uudelleen.

#### Navigointi
* `Alt+Vasen nuoli` -näppäinkomennolla palataan nyt vanhemman sijainnin asemesta edelliseen kohtaan.
* Kirjanmerkin merkkiääni ei enää kuulu heti samalle riville tultaessa vaan pelkästään kirjanmerkin kohdalle siirryttäessä.
* Sisällysluettelon, elementtilistan tai Siirry-ikkunan sulkeminen siirtää kohdistimen heti halutulle riville ilman, että ruudunlukija lukee koko ikkunaa uudelleen.
* Siirry riville-, Siirry sivulle- ja Siirry prosenttiin -toiminnot hylkäävät nyt asiakirjan ulkopuoliset numerot sen sijaan, että siirtäisivät muualle.
* NVDA ei enää keskeytä ilmoitusta, joka kertoo, ettei asiakirjassa ole sivuja.
* Kohdistuksen paikka ei muutu, kun sisällysluettelossa painetaan OK-painiketta siirtämättä kohdistinta senhetkisestä sijainnista.
* Sisällysluettelo, elementtilista ja kirjanmerkkiluettelo eivät enää hidastele tai jumiudu kirjoissa, joissa on tuhansia kohteita.
* Ylä- ja alanuolinäppäimillä vaihdettu sarake on nyt asiakirjakohtainen sen sijaan, että se olisi sama kaikilla välilehdillä.

#### Äänikirjat
* Äänitteen toiston pikanäppäin on nyt macOSissa `Ctrl+Välilyönti`, koska `Cmd+Välilyönti` on varattu Spotlight-haulle.

#### PDF-asiakirjat
* Ongelma, jonka vuoksi Apple Pages -sovelluksesta viedyt PDF-tiedostot luettiin pelkkänä tekstinä ilman niihin sisältyviä otsikoita ja luetteloita.
* Ongelma, jonka vuoksi PDF-tiedostojen kappaleet ja otsikot katkesivat jokaiselta riviltä ja sanat jakautuivat välilyöntien kohdalta.
* Ongelma, jonka vuoksi PDF-tiedostojen numeroidut otsikot yhdistyivät yhdeksi otsikoksi.
* Ongelma, jonka vuoksi PDF-tiedostot avautuivat tyhjinä, jos niiden rakennepuu ei sisältänyt tekstiä.
* Tasalevyisellä fontilla näytettäviä rivejä, kuten koodia, ei enää yhdistetä kappaleiksi.
* Ylä- ja alatunnisteita ei enää lueta jokaisella merkitsemättömien PDF-tiedostojen sivulla.
* Otsikko ja sivunumero eivät enää toistu jokaisella sivulla kappaleiden välissä PDF-tiedostoissa, joissa ylä- ja alatunnisteet on merkitty tavalliseksi tekstiksi.
* PDF-tiedostoissa näytetään nyt niiden oikea otsikko tiedostonimen sijaan.

#### MOBI- ja AZW3-kirjat
* Suurikokoiset MOBI-kirjat eivät enää aiheuta muistin loppumista, eikä niitä enää katkaista 20 megatavun kohdalla.
* MOBI- ja AZW3-kirjat avautuvat nyt huomattavasti nopeammin.
* MOBI-kirjojen sisällysluettelon katoaminen.
* Ongelma, jonka vuoksi MOBI-kirjojen teksti muuttui lukukelvottomaksi tietueiden vaihtumiskohdassa.

#### Selainnäkymä
* Suurikokoisen kirjan koko sisältöä ei käsitellä kerralla selainnäkymässä.
* Selainnäkymä näyttää nyt asiakirjan kokonaan lukutilan mukaisesti, eikä vain pientä osaa siitä.

#### Muut tiedostomuodot
* Windows-1251-merkistökoodausta käyttävät FictionBook-kirjat (.fb2) avautuvat nyt oikein. Suurin osa FB2-kirjoista on tällaisia.
* FictionBook-kirjat, joissa käytetään määrittelemätöntä nimiavaruutta tai HTML-entiteettiä, avautuvat nyt eikä niitä enää hylätä virheellisinä.
* Vanhoja merkistökoodauksia käyttävät kirjat avautuvat nyt huomattavasti nopeammin.
* Joidenkin kiinankielisten tekstitiedostojen avautuminen lukukelvottomina.
* Salasanalla suojattuja OpenDocument-tiedostoja ei enää väitetä virheellisiksi, vaan sovellus pyytää salasanaa niitä avattaessa.
* Salasanalla suojatut vanhat PowerPoint-esitykset avautuvat nyt, eikä niiden dioista enää katoa tekstiä.
* RTF-päätteellä tallennetut tekstitiedostot avautuvat nyt sen sijaan, että niistä annettaisiin virheilmoitus.
* RTF-tiedostojen muotoilukoodit eivät näy enää tekstinä.

### iOS ja Android

iOS- ja Android-sovellukset tukevat samoja tiedostomuotoja kuin työpöytäversio, ja niissä on lisäksi seuraavat ominaisuudet:

* Tekstistä puheeksi -toiminnolla lukeminen valitsemallasi äänellä, nopeudella ja äänenkorkeudella, puhenopeuden muuttaminen lukupalkissa sekä valinnainen tauko kappaleiden välissä.
* DAISY-, M4B- ja MP3-äänikirjojen toisto, joka jatkuu taustalla ja lukitusnäytöllä.
* Navigointi lukupalkista otsikoiden, sivujen, linkkien, taulukoiden, luetteloiden ja muiden elementtien perusteella, minkä lisäksi käytössä ovat sisällysluettelo ja Etsi-toiminto.
* Uniajastin, sanamäärä ja asiakirjan vienti sekä iOSissa käyttäjän sanasto. iOSissa vienti tapahtuu jakovalikosta, joten kirjan voi lähettää toiseen sovellukseen tai tallentaa Tiedostot-appiin joko muussa tai alkuperäisessä tiedostomuodossa.
* Tekstikoon, rivivälin ja suurikontrastisen tekstin asetukset.
* Samat pikanäppäimet kuin työpöytäversiossa.

## Versio 0.9.2
* Ruudunlukija ei enää lue äänikirjoissa peräkkäisiä välilyöntejä kohdistuksen siirtyessä kirjan tekstinäkymään.
* Äänikirjoissa ilmoitetaan nyt kulloisenkin äänitiedoston nimi lukujen välillä siirryttäessä.
* Sovellus ilmoittaa nyt äänikirjojen todellisen keston sen sijaan, että kaikkien väitettäisiin olevan 24 tunnin mittaisia
* Kun selainnäkymässä on siirrytty linkin osoittamaan kohtaan, näkymän sulkeminen Esc-näppäimellä ei aiheuta enää vianmääritysilmoitusta.
* Valitse kaikki -toiminnon jälkeinen kopiointi kattaa nyt koko asiakirjan eikä pelkkää näytettävää osaa.
* Etsi-toiminto siirtää suoraan löytämälleen riville eikä ruudunlukija enää lue koko ikkunaa uudelleen kohdistuksen palatessa kirjaan.
* Korjattu ongelma, jonka vuoksi ylimääräisen ZIP64-lohkon sisältämät EPUB-tiedostot aiheuttivat ”Invalid local file header” -virheilmoituksen sen sijaan, että olisivat avautuneet normaalisti.
* Pitkissä asiakirjoissa ei enää palata alkuun, kun niitä luetaan ruudunlukijan jatkuvalla luvulla.
* Selainnäkymän linkit siirtävät nyt osoittamaansa kohtaan eivätkä aiheuta enää ”Tiedostoa ei löydy” -ilmoitusta.
* Automaattinen ”Asiakirja päivitetty” -ilmoitus odottaa nyt ruudunlukijan puheen päättymistä eikä keskeytä sitä enää kesken lauseen.
* Asetukset-ikkunan Yleiset-välilehden sarkainjärjestys noudattaa nyt näytön järjestystä, ja päivityskanava on heti päivitystarkistuksen jälkeen.
* Avaa sovelluksessa -valikossa ei näytetä enää sovelluksen koko kuvausta vaan pelkkä ”Paperback”.
* Sanamäärä- ja Asiakirjan tiedot -ikkunoissa näytetään nyt äänikirjan tiedostomäärä sekä kokonaiskesto.

## Versio 0.9.1
* Kirjanmerkkien ja muistiinpanojen merkkiäänet toistuvat nyt macOSissa.
* DAISY-kirjojen ääni kuuluu nyt macOSissa, eikä niiden aikajanaa seurata äänettömästi.
* Korjattu ongelma, jonka vuoksi kaarevat lainausmerkit, ajatusviivat ja vastaavat merkit katosivat RTF-asiakirjoista yhdistäen samalla ympäröivät sanat toisiinsa.
* Korjattu ongelma, jonka vuoksi RTF-kuvien raakadata vuoti asiakirjaan tekstisotkuna.
* Korjattu ongelma, jonka vuoksi Äskettäin avatut -alivalikossa säilyi vanhentuneita merkintöjä, kunnes valikon sisältö muodostettiin uudelleen.
* Valikkojen pikanäppäimet ovat palanneet kaikkiin käännöksiin, joten esimerkiksi venäjänkielistä käyttöliittymää käytettäessä valikkokohteita on taas mahdollista avata korostetuilla näppäimillä.
* Suurikokoiset CHM-asiakirjat avautuvat nyt jopa seitsemän kertaa nopeammin.
* Avatut asiakirjat rekisteröidään Windowsiin, joten ne näkyvät nyt tehtäväpalkin pikavalikossa ja Käynnistä-valikon äskettäin avattujen tiedostojen luettelossa.
* Asetukset-valikon englanninkielinen nimi (Options) on muutettu muotoon Settings, mikä vastaa mobiilisovelluksia sekä macOS-käyttöjärjestelmän käytäntöä.
* Paperback muistaa nyt ikkunan sijainnin, koon ja suurennetun tilan käynnistysten välillä.
* Monikkomuodot on nyt käännetty, joten lukumääriä sisältävät viestit toimivat oikein kielissä, joissa tarvitaan yhtä useampaa monikkomuotoa.
* DAISY-kirjan ncc.html-tiedoston valitseminen avaa nyt koko äänikirjan pelkän tekstin sijaan.
* Muokkaa pikanäppäimiä -ikkunan toimintojen nimet ovat nyt käännettävissä eri kielille.
* Asiakirjan nimi näkyy nyt ensimmäisenä otsikkopalkissa, joten avoinna olevat kirjat on helpompi erottaa toisistaan tehtäväpalkissa ja Alt+Sarkain-näppäimiä käytettäessä.
* Päivitysikkuna on nyt käännetty eri kielille.

## Versio 0.9.0

### Lisätty

#### Yleiset
* Pb-niminen komentorivityökalu, jolla voi muuntaa nopeasti minkä tahansa Paperbackin tukeman tiedostomuodon HTML:ksi, Markdowniksi tai pelkäksi tekstiksi.
* Asetusz, joka päivittää muilla sovelluksilla muokattujen asiakirjojen sisällön automaattisesti tekstinäkymään.
* Näytä lähdekoodi -vaihtoehto, joka avaa asiakirjan lähdekoodin uuteen välilehteen, josta on hyötyä esimerkiksi Markdown-tiedostojen muokkauksessa.
* Asiakirjan teksti näytetään nyt sivuittain, minkä ansiosta jopa kymmeniä miljoonia sanoja sisältävät kirjat avautuvat vain parissa sekunnissa. Ilmoitathan, jos havaitset toiminnassa jotain poikkeavaa.

#### Tuettavat käyttöjärjestelmät
* Tuki ARM64-pohjaiselle Windowsille.
* Tuki macOSille.
* Koko näytön tilan käyttöönotto tai käytöstä poisto.

#### Kaikki asiakirjat -valintaikkuna
* Etsi-painike sellaisten kirjojen etsimiseen, joiden hakemistopolut ovat muuttuneet.
* Tilasuodatin ja tilarivi, joiden avulla voit suodattaa asiakirjoja tilan perusteella sekä nähdä näytettävien ja valittujen asiakirjojen määrän.
* `Ctrl+Vaihto+A`-pikanäppäin kaikkien asiakirjojen valinnan perumiseen.

#### Asetukset ja luettavuus
* Luettavuus-välilehti, jossa on seuraavat asetukset:
    * Automaattinen rivitys (siirretty Yleiset-välilehdeltä)
    * Näytä taulukot tekstin osana (uusi tässä versiossa, katso jäljempää)
    * Fontti
    * Taustaväri
    * Riviväli
    * Kappaleväli
    * Kirjainväli
    * Tekstin tasaus
* Automaattisen rivityksen asetus ja sille oma pikanäppäin.
* Taulukoiden näyttötavan määrittävä asetus sekä yhtenäistetty taulukoiden esitystapa kaikille asiakirjoille.

#### Navigointi
* Lisätty tuki säilöittäin navigoimiselle.
* Asetus, joka siirtää kohdistimen navigoitaessa rivin alkuun, kuten ruudunlukijoiden selaustilassa.
* Kohdistimen sijainnin kirjassa prosentteina ilmoittava =-pikanäppäin.

#### Kirjanmerkit
* Tuki tilapäisille kirjanmerkeille, joita voi olla yksi kussakin asiakirjassa, ja ne säilyvät myös asiakirjan sulkemisen jälkeen. Lisää painamalla / ja siirry siihen painamalla \.

#### Sanamäärä
* Sanamäärä-valintaikkunaan arvioitu lukuaika sekä mahdollisuus oman lukunopeuden määrittämiseen, jotta tästä tiedosta on oikeasti hyötyä.
* Jos tekstiä on valittuna Sanamäärä-valintaikkunaa avattaessa, näkymässä näytetään nyt valittujen sanojen määrä.

#### Pikanäppäimet
* Helppokäyttöinen valintaikkuna, jossa voi muokata kaikkia sovelluksen pikanäppäimiä.
* Muokattava pikanäppäin Paperbackin palauttamiseen ilmaisinalueelta.

#### Kielet
* Hollannin-, puolan- ja suomenkieliset käännökset.

#### Vienti
* Vientitoimintoa on laajennettu siten, että se mahdollistaa viennin pelkän tekstin lisäksi myös HTML- ja Markdown-muotoihin.

#### Päivittäjä
* Peruuta-painike käynnissä olevan päivityksen valintaikkunaan.
* Päivittäjä varmistaa nyt, ettei ladattua tiedostoa ole peukaloitu.

#### Selainnäkymä
* Selainnäkymä avautuu nyt nykyisessä lukukohdassa.

#### DAISY-kirjat
* DAISY 2.0 -kirjojen tuki.
* DAISY 2.02 -äänikirjojen tuki.

#### Äänikirjat
* Mahdollisuus äänikirjojen kuunteluun. Sovellus tukee ZIP-tiedostoiksi pakattuja tai niistä purettuja pelkkää ääntä tai sekä tekstiä että ääntä sisältäviä DAISY-kirjoja.
* Äänitteen toiston ja pysäytyksen, eteen- ja taaksepäin kelauksen sekä kelattaessa käytettävän aikasiirtymän muuttamisen näppäinkomennot ja valikkokohteet.
* Asetukset, joilla lukukohdistin seuraa äänitteen toistokohtaa, määritetään äänitteen kelauksen aikasiirtymä ja valitaan, jatkuuko toisto seuraavasta luvusta nykyisen luvun loppua pidemmälle kelattaessa.

#### CHM-asiakirjat
* Luetteloiden, luettelokohteiden, kuvitusten ja kuvien tuki.

#### PowerPoint
* PowerPoint-esitykset tukevat nyt taulukoita.

### Korjattu

#### Yleiset
* Vanhoja CJK-merkistöjä, kuten GBK, Big5 ja Shift_JIS, käyttäviä asiakirjoja ei näytetä enää pelkkänä merkkisotkuna.
* Avaa viimeksi suljettu -toiminto yritti avata sovelluksen mukana toimitettavan readme-tiedoston.
* Kohdistus ei siirtynyt oikein valitulle välilehdelle Paperbackin uudelleenkäynnistyksen jälkeen.
* Verkkolevyillä sijaitsevien tiedostojen käsittelyä on parannettu. Avaa asiakirjan kansio -toiminto siirtää nyt kohdistuksen asianmukaisesti verkkolevyllä olevan tiedoston kohdalle, eikä hakemistopoluissa ole enää outoja merkkejä.
* Työpöytäversiossa .paperback-tiedostoja ei enää avata automaattisesti asiakirjoja palautettaessa, vaan tiedoston löytyessä pyydetään vahvistus.
* Avaa asiakirjan kansio -toiminto siirtää nyt kohdistuksen kyseisen tiedoston kohdalle Resurssienhallinnassa.
* Käytössä oleva kieli otetaan nyt huomioon Readme-tiedostoa avattaessa.
* Paperbackin käyttöliittymä mukautuu nyt oikein tarkoilla näytöillä.
* Valikko päivittyy nyt oikein ja kohdistus siirtyy asiakirjan tekstiin, kun ohje avataan Paperbackissa.
* Windowsissa on otettu käyttöön huomattavasti turvallisempi prosessien välinen viestintämenetelmä.
* Aktiivisen asiakirjan nimi luetaan nyt välilehteä vaihdettaessa.
* Suurikokoisten asiakirjojen muistinkäyttöä on vähennetty puolittamalla sisäisten merkkikohtaisten indeksitaulukoiden koko.

#### Kaikki asiakirjat -valintaikkuna
* Asiakirjan tiedot- ja Kaikki asiakirjat -valintaikkunat eivät sulkeutuneet Esc-näppäimellä.
* Otsikkopalkki ei päivittynyt, kun asiakirja suljettiin Kaikki asiakirjat -valintaikkunasta.
* Readme.html-tiedostoa ei enää lisätä Kaikki asiakirjat -luetteloon, kun se avataan Vaihto+F1-pikanäppäimellä.
* Asiakirjojen poistaminen Äskettäin avatut asiakirjat -valintaikkunasta sulkee nyt myös niiden aktiiviset välilehdet.
* Hakusuodatin säilytetään nyt myös asiakirjan poistamisen jälkeen.

#### Navigointi
* Ruudunlukija puhui joissakin tilanteissa väärän rivin asiakirjassa liikuttaessa.
* Siirry riville-, Siirry sivulle- ja Siirry prosenttiin -toiminnot siirsivät kohdistimen suurikokoisissa asiakirjoissa väärään kohtaan.
* Etsi- ja Etsi seuraava -toiminnot eivät huomioineet suurikokoisten asiakirjojen näkyvissä olevaa osaa.

#### Kirjanmerkit
* Merkkiääni toistetaan nyt vain sellaisten sanojen kohdalla, joihin on lisätty kirjanmerkki tai muistiinpano.

#### Luettavuus
* Automaattisen rivityksen käyttöönotto siirsi kohdistuksen asiakirjan alkuun.

#### Selainnäkymä
* Selainnäkymäikkunan kokoa voi nyt muuttaa, eikä se avaudu enää liian pienenä.
* Kuvat näytetään nyt oikein selainnäkymässä.

#### Päivittäjä
* Päivittäjä näyttää nyt versiotiedoissa oikein Markdown-kooditunnisteiden sisällön.

#### DAISY-kirjat
* DAISY-kirjoista näytettiin tilarivillä virheellisiä tietoja.
* Virheellisen koodausmäärityksen sisältävien DAISY-kirjojen lataaminen.

#### RTF-asiakirjat
* Muita kuin latinalaisia kirjaimia sisältävien RTF-asiakirjojen jäsennys.
* RTF-tiedostojen `\pict`-ryhmien käsittely, jotta upotettujen kuvien tiedot eivät enää päädy asiakirjan tekstiin.

#### Mobi- ja AZW3-kirjat
* Mobi-kirjojen filepos-ankkurit rikkoivat HTML-elementtejä ja aiheuttivat merkkisotkua kirjan tekstiin.
* Vanhojen Mobi-kirjojen linkkien toiminta.
* AZW3-kirjojen jäsennystä on parannettu huomattavasti.

#### Word-asiakirjat
* Eri kielisiä tyylinimiä sisältävien Word-asiakirjojen otsikoita ei näytetty oikein.

#### HTML- ja XHTML-asiakirjat
* XHTML-asiakirjojen dl-, dt- ja dd-elementit eivät tehneet rivinvaihtoja.

#### PDF-asiakirjat
* Paperback käyttää nyt virheellisesti merkityille PDF-tiedostoille varavaihtoehtona pelkän tekstin poimimista.
* Paperback ei enää kaadu avattaessa PDF-asiakirjoja, joiden otsikoissa ja/tai kirjanmerkeissä on ohjausmerkkejä.

## Versio 0.8.5
* Lisätty sivujen tuki EPUB-kirjoille.
* Lisätty tuki salatuille Microsoft Office -asiakirjoille. Tällä hetkellä tuetaan vanhaa ja uudempaa Wordia sekä uudempaa PowerPointia, ja vanhan PowerPointin tuki on tulossa myöhemmin.
* Lisätty tuki vanhoille Microsoft Word -asiakirjoille.
* Lisätty tuki vanhoille PowerPoint-esityksille.
* Lisätty tuki mobi- ja AZW3-kirjoille.
* Lisätty tuki tunnisteita sisältäville PDF-tiedostoille.
* Lisätty Ctrl+Q-näppäinkomento sovelluksen lopettamista varten.
* Lisätty tuki sekä DAISY- että Word-muodossa oleville Booksharen pakatuille kirjoille.
* Upotettujen kuvien vaihtoehtoisen tekstin pitäisi nyt näkyä oikein.
* CHM-asiakirjoissa tuetaan nyt asianmukaisesti sisäisten linkkien navigointia.
* Korjattu ”Siirry sivulle” -toiminnon virhe, jonka vuoksi tietylle sivulle siirtyminen oli aina yhden numeron verran pielessä.
* Korjattu ongelma, jonka vuoksi ”Avaa muodossa” -valintaikkuna ei sulkeutunut Esc-näppäimellä.
* Korjattu lukijan pikavalikko, joka ei avautunut hiiren oikealla painikkeella eikä sovellusnäppäimellä.
* Korjattu ongelma, jonka vuoksi kohdistus siirtyi toisinaan väärään asiakirjaan, kun niitä avattiin komentoriviltä.
* Pelkkiä kuvia sisältävät PDF-tiedostot tunnistetaan taas ja sovellus ilmoittaa niistä.
* Kuvien ja kuvitusten välillä on nyt mahdollista liikkua G/Vaihto+G- ja F/Vaihto+F-näppäimillä.
* Paperback noudattaa nyt sovelluksen tumman tilan asetusta.
* DAISY XML -tuki on poistettu, koska sitä ei enää tarvita.
* Palattu käyttämään alkuperäistä Win32:n ensimmäisen kirjaimen navigointia sisällysluettelopuussa.
* Asiakirjan avaamisvirheestä ilmoittava ikkuna näyttää nyt yksityiskohtaisempia virheilmoituksia.
* Selainnäkymä avautuu nyt paljon nopeammin ja sulavammin.

## Versio 0.8.2
* Lisätty sivujen tuki RTF-asiakirjoille.
* Korjattu virhe, jonka vuoksi EPUB-kirjojen ulkoiset linkit avattiin automaattisesti selainnäkymää avattaessa.
* Korjattu virhe, jonka vuoksi RTF-jäsennin ei lisännyt joissakin harvinaisissa tapauksissa välilyöntiä sanojen väliin.
* Korjattu kappaleet, jotka jakautuivat useiksi lyhyiksi riveiksi joissakin PDF-asiakirjoissa.
* PDF-asiakirjoissa on nyt perustason linkki- ja otsikkonavigointi.
* RTF:n sarkaimet ja rivinvaihdot piirretään nyt täsmälleen niin kuin ne näkyvät asiakirjassa.
* Palattu käyttämään hyväksi havaittua pdfium-kirjastoa PDF-tiedostojen jäsentämiseen, minkä ansiosta niiden näyttäminen toimii jälleen huomattavasti luotettavammin.

## Versio 0.8.1
* Lisätty Ctrl+Vaihto+T viimeksi suljetun asiakirjan uudelleenavaamista varten.
* Kaikki asiakirjat -valintaikkuna tukee nyt kerralla useiden avattavien asiakirjojen valintaa.
* Korjattu muutamia RTF-jäsentimen virheitä.
* Korjattu muita kuin ASCII-merkkejä (kuten bosnian š, č, ć ja ž) sisältävät tiedostopolut, jotka vioittuivat, kun tiedosto avattiin toisen Paperback-kopion kautta.
* Korjattu PDF-tekstin lukemisjärjestys sekä virheellinen sanaväli isolla kirjaimella alkavien sanojen ympärillä.
* Korjattu suurikokoisten tiedostojen avaamisen hitaus.
* Korjattu vahvistusvalintaikkunoiden Kyllä- ja Ei-painikkeiden lokalisointi.

## Versio 0.8.0
* Lisätty japanin, yksinkertaistetun kiinan ja vietnamin käännökset.
* Lisätty automaattinen päivittäjä, joka korvaa nyt nykyisen asennetun Paperback-version sen sijaan, että vain lataisi uuden version.
* Lisätty valinnainen äänipalaute kirjanmerkin tai muistiinpanon kohdalle siirtymisestä. Kiitos Andre Louis'lle merkkiäänistä.
* Lisätty RTF-asiakirjojen tuki.
* Lisätty tuki DAISY XML -asiakirjoille.
* Lisätty tuki Flat Open Document Text -tiedostoille.
* Lisätty tuki Flat Open Document -esityksille.
* Lisätty tuki erottimiin siirtymiselle S- ja Vaihto+S-näppäimillä.
* Kaikki yli 300 merkin pituiset siirtymät lisätään nyt automaattisesti navigointihistoriaan.
* Korjattu Paperbackin ikkunan palautus ilmaisinalueelta.
* Korjattu Markdown-asiakirjojen näyttäminen selainnäkymässä raakatekstinä muotoillun HTML:n sijaan.
* Korjattu Markdown-taulukoiden virheellinen muotoilu.
* Paperback varoittaa nyt yritettäessä avata pelkkiä kuvia sisältäviä PDF-tiedostoja.
* Versiotiedot upotetaan nyt oikein Paperbackin sovellustiedostoon.
* Asetusvalintaikkuna jaettu välilehtiin käytön ja navigoinnin helpottamiseksi.
* Siirrytty käyttämään Hayro-kirjastoa PDF-tiedostojen jäsentämiseen, mikä parantaa luotettavuutta, nopeutta ja vähentää DLL-tiedostojen määrää.
* Koko sovellus on uudelleenkirjoitettu Rust-ohjelmointikielellä. Uusi koodipohja on turvallisempi, lataa asiakirjat nopeammin ja sitä on helpompi ylläpitää ja laajentaa.
* Sisältöä näyttävän elementin pikavalikossa on nyt lukusovellukselle ominaisia komentoja eikä yleisiä toimintoja, kuten Leikkaa tai Liitä.

## Versio 0.7.0
* Lisätty taulukoiden tuki HTML- ja XHTML-pohjaisille asiakirjoille. Liiku taulukoiden välillä T:llä ja Vaihto+T:llä ja avaa taulukko selainnäkymässä painamalla Enter.
* Lisätty alkeellinen verkkorenderöinti. Avaa asiakirjan nykyinen luku verkkopohjaisessa renderöijässä painamalla Ctrl+Vaihto+V. Tästä on hyötyä esimerkiksi monimutkaisessa muotoilussa tai koodiesimerkeissä.
* Lisätty venäjänkielinen käännös. Kiitos Ruslan Gulmagomedoville.
* Lisätty ”Tyhjennä kaikki” -painike Kaikki asiakirjat -valintaikkunaan.
* Päivitysten tarkistaja näyttää nyt julkaisutiedot, kun uusi versio on saatavilla.
* Korjattu ikkunan palautus ilmaisinalueelta.
* Kyllä/Ei-painikkeiden käännökset korjattu vahvistusvalintaikkunoissa.
* Korjattu asetusten lataus, kun ohjelmaa ajetaan järjestelmänvalvojana.
* Kommenttien käsittely korjattu XML- ja HTML-asiakirjoissa.
* Korjattu sisällysluettelon jäsennys EPUB 2 -kirjoissa.
* Korjattu siirtyminen sisällysluettelon seuraavaan samalla kirjaimella alkavaan kohteeseen.
* Korjattu Etsi-valintaikkuna, jota ei aina piilotettu oikein Seuraava/Edellinen-painikkeita käytettäessä.
* Korjattu virhe, jonka vuoksi EPUB-kirjojen sisällysluettelot siirsivät toisinaan väärään kohtaan.
* Korjattu useita välilyöntien käsittelyyn liittyviä ongelmia XML-, HTML- ja pre-tageissa.
* Korjattu virhe, jonka vuoksi linkkien välillä siirtyminen oli yhden kohdan verran pielessä.
* Korjattu joissakin kirjoissa esiintynyt rivien loppuun jäävä ylimääräinen välilyönti.
* Korjattu useita jäsentimen ongelmia.
* Kirjanmerkkeihin liittyvät valikkokohdat sekä elementtilista poistetaan nyt käytöstä asianmukaisesti, kun yhtään asiakirjaa ei ole avoinna.
* Parannettu luetteloiden käsittelyä useissa asiakirjamuodoissa.
* Kääntäjien työnkulkua parannettu.
* Useita sisäisiä uudelleenjärjestelyjä, joissa suurin osa sovelluslogiikasta siirrettiin C++:sta Rustiin suorituskyvyn ja ylläpidettävyyden vuoksi.

## Versio 0.6.1
* Lisätty tuki salasanalla suojatuille PDF-tiedostoille.
* Lisätty hyvin yksinkertainen toiminto edelliseen ja seuraavaan sijaintiin siirtymistä varten. Kun painat Enteriä sisäisen linkin kohdalla ja kohdistin siirtyy, kyseinen sijainti tallennetaan, ja siihen voi palata komennolla Alt+vasen/oikea nuolinäppäin.
* Elementtilista lisätty. Tällä hetkellä se näyttää vain kaikkien asiakirjan otsikoiden puunäkymän tai linkkiluettelon, mutta sitä on tarkoitus laajentaa tulevaisuudessa.
* Lisätty asetus, jolla Paperback käynnistyy oletusarvoisesti suurennettuna.
* Korjattu joidenkin EPUB-asiakirjojen virheellisesti toimineet linkit.
* Korjattu suhteellisia polkuja sisältävien EPUB-kirjojen sisällysluetteloiden jäsennys.
* Korjattu virhe, jonka vuoksi nimeä tai tekijää ei näytetty joissakin EPUB-asiakirjoissa.
* Korjattu virhe, jonka vuoksi joidenkin EPUB-asiakirjojen lukujen nimet eivät näkyneet oikein sisällysluetteloikkunassa.
* Korjattu virhe, jonka vuoksi sisällysluetteloikkunan OK- tai Peruuta-painikkeita ei voinut painaa välilyöntinäppäimellä.
* Otsikoiden käsittelyä parannettu Word-asiakirjoissa.
* Paperback antaa nyt äänipalautteen yritettäessä avata Äskettäin avatut asiakirjat -valintaikkunaa, kun luettelo on tyhjä.

## Versio 0.6.0
* Asetukset-valintaikkunaan lisätty uusi asetus, jolla Siirry-valikko voidaan näyttää huomattavasti tiiviimmässä muodossa. Se on oletusarvoisesti käytössä.
* Lisätty asetus, jolla rakenteisten elementtien perusteella tapahtuva navigointi palaa asiakirjan lopussa takaisin alkuun.
* Työkalut-valikkoon lisätty vaihtoehto, jolla voidaan avata nykyisen asiakirjan sisältävä kansio.
* Lisätty melko yksinkertainen mutta erittäin tehokas päivitysjärjestelmä.
* Lisätty perustason uniajastin, jonka voi avata Ctrl+Vaihto+S-näppäinkomennolla.
* Lisätty FB2-e-kirjojen jäsennystuki.
* Lisätty OpenDocument-esitysten jäsennystuki.
* Lisätty OpenDocument-tekstitiedostojen jäsennystuki.
* Kirjanmerkit voivat nyt kohdistua koko riville tai pelkästään valittuun tekstiin. Jos tekstiä ei ole valittuna kirjanmerkkiä luotaessa, toiminnallisuus on sama kuin ennen versiota 0.6, ja koko rivi merkitään. Mikäli tekstiä on valittuna, kirjanmerkki kohdistuu vain kyseiseen tekstiin.
* Kirjanmerkeissä voi nyt olla valinnaisia muistiinpanoja. Siirry muistiinpanoja sisältävien kirjanmerkkien välillä N:llä ja Vaihto+N:llä, tai avaa kirjanmerkkien valintaikkuna, jossa kaikki kirjanmerkit, vain muistiinpanot tai vain ilman muistiinpanoja olevat kirjanmerkit voidaan valita tietyillä pikanäppäimillä.
* Kirjanmerkeissä ei enää ole ärsyttävää ”bookmark x” -etuliitettä kirjanmerkkien valintaikkunassa.
* XML:ltä näyttävää HTML-koodia sisältävät EPUB-kirjat käsitellään nyt oikein.
* Suurten Markdown-asiakirjojen lataaminen korjattu.
* Välilyöntinäppäimen painaminen sisällysluettelon puurakenteessa ei enää paina OK-painiketta.
* Välilyöntien käsittely korjattu pre-tagien alussa sekä HTML- että XHTML-asiakirjoissa.
* Korjattu virhe, jonka vuoksi kohdistus ei siirtynyt takaisin tekstikenttään Paperbackin ikkunaan palattaessa.
* ”Siirry prosenttiin” -valintaikkunan tekstikenttä päivittää nyt oikein liukusäätimen arvon.
* Mukautettujen HTML ID -tunnisteiden renderöinti korjattu Markdown-asiakirjoissa.
* Markdown-koodilohkojen sisällä oleva HTML renderöidään nyt oikein.
* Kun kirja ladataan komentoriviparametrilla jo käynnissä olevaan Paperback-kopioon, virheilmoitusta ei enää näytetä, vaikka dokumentin lataus kestäisi yli 5 sekuntia.
* Asetukset ladataan ja tallennetaan nyt asianmukaisesti, kun Paperback on käynnissä järjestelmänvalvojana.
* Kirjanmerkki voidaan nyt poistaa suoraan kirjanmerkkien valintaikkunasta.
* Asiakirjan kirjanmerkkien ja lukukohdan tuonti ja vienti on nyt mahdollista. Luotu tiedosto nimetään asiakirjan tiedostonimen perusteella ja sen tunniste on .paperback. Mikäli tällainen tiedosto löytyy ladattaessa asiakirjan kansiosta, se ladataan automaattisesti. Muussa tapauksessa voit tuoda sen manuaalisesti Työkalut-valikon toiminnolla.
* Asiakirjojen sisäiset linkit ovat nyt täysin tuettuja. Siirry niiden välillä eteen- ja taaksepäin K- ja Vaihto+K-näppäimillä ja avaa linkki tai siirry sen kohdalle Enterillä.
* Tehty useita sisäisiä uudelleenjärjestelyjä, jotka nopeuttavat ohjelmaa ja pienentävät binääriä.
* Markdown-sisältö esikäsitellään nyt CommonMark-yhteensopivaksi ennen renderöintiä.
* Luetteloiden ja niiden kohteiden välillä navigointia tuetaan nyt täysin. Voit siirtyä luetteloiden välillä L- ja Vaihto+L-näppäimillä ja luettelokohteiden välillä I- ja Vaihto+I-näppäimillä.
* Tavallisen Delete-näppäimen lisäksi myös numeronäppäimistön Deleteä voi  nyt käyttää asiakirjojen poistamiseen välilehtipalkista.
* Paperback voidaan nyt haluttaessa pienentää ilmaisinalueelle. Tämä asetus on oletusarvoisesti poissa käytöstä, mutta kun se otetaan käyttöön, Paperbackin järjestelmävalikon pienennystoiminto siirtää sovelluksen ilmaisinalueelle, josta se voidaan palauttaa napsauttamalla Paperbackin kuvaketta.
* Paperback on nyt käännettävissä eri kielille. Sen tukemien kielten luettelo on toistaiseksi melko pieni, mutta se kasvaa jatkuvasti.
* Paperbackilla on nyt virallinen verkkosivusto osoitteessa [paperback.dev](https://paperback.dev).
* PPTX-asiakirjoissa olevat diat näytetään nyt yksinkertaisessa sisällysluettelossa.
* Asiakirjan tiedot -valintaikkunassa näytetään nyt avoimen asiakirjan koko polku.
* Asennusohjelma sisältää nyt vaihtoehdon, jolla readme-tiedosto voidaan avata selaimessa asennuksen jälkeen.
* Äskettäin avattujen asiakirjojen luetteloa on laajennettu huomattavasti. Sen sijaan, että se näyttäisi vain 10 viimeksi avattua asiakirjaa, näytettävä määrä on nyt mahdollista määrittää itse, ja muut aiemmin avatut asiakirjat ovat käytettävissä erillisen valintaikkunan kautta.
* Useita pieniä parannuksia jäsentimiin kautta linjan, kuten tyhjän rivin lisääminen diojen väliin PPTX-esityksissä, rivinvaihtojen käsittelyn korjaaminen Word-asiakirjojen kappaleissa ja luettelokohtamerkkien lisääminen.

## Versio 0.5.0
* Lisätty Microsoft Word -asiakirjojen tuki.
* Lisätty PowerPoint-esityksien tuki.
* Korjattu virhe, jonka vuoksi tietyt valikkokohteet eivät poistuneet käytöstä, kun yhtään asiakirjaa ei ollut avoinna.
* Korjattu ”siirry prosenttiin” -liukusäätimen suunta.
* Korjattu EPUB-kirjojen sisällysluettelot, joissa oli URL-koodattuja tiedostopolkuja ja/tai fragmenttitunnuksia.
* Korjattu ongelma, jonka vuoksi XHTML-otsikoissa olevat välilyönnit poistettiin oudosti.
* Korjattu HTML-asiakirjojen sisäkkäisten pre-tagien sisällä olevien välilyöntien käsittely.
* HTML- ja Markdown-asiakirjat tukevat nyt sisällysluetteloa. Kun HTML- tai Markdown-asiakirja ladataan, Paperback muodostaa sisällysluettelon asiakirjan otsikkorakenteesta ja näyttää sen Ctrl+T-näppäinkomennolla avattavassa valintaikkunassa.
* HTML-asiakirjoissa käytetään nyt title-tagin mukaista otsikkoa, mikäli sellainen on määritetty. Muutoin käytetään edelleen tiedoston nimeä ilman tunnistetta.
* Puhumiseen käytetään UniversalSpeech-kirjaston sijaan aktiivista aluetta. Tämä tarkoittaa, ettei ohjelman mukana enää toimiteta ruudunlukijoiden DLL-tiedostoja, ja nyt tuetaan useampia ruudunlukijoita, kuten Microsoft Narratoria.
* ZIP-kirjastoja on vaihdettu, jotta voidaan avata laajempi valikoima EPUB-kirjoja.
* Valintaikkuna, joka kysyy asiakirjan avaamista pelkkänä tekstinä, on uudistettu kokonaan ja se mahdollistaa nyt asiakirjan avaamisen pelkkänä tekstinä, HTML:nä tai Markdownina.
* ”Siirry prosenttiin” -valintaikkuna sisältää nyt tekstikentän, johon voit syöttää prosenttiluvun manuaalisesti.
* HTML-jäsennin tunnistaa nyt dd-, dt- ja dl-elementit luetteloelementeiksi.
* EPUB-kirjojen sisällysluettelot säilytetään jälleen täsmälleen sellaisina kuin ne ovat.
* Unicode-merkistöön sisältyvä ei-sitova välilyönti käsitellään nyt tyhjiä rivejä poistettaessa.
* Sovellus kysyy tuntemattoman tiedoston avaustapaa vain ensimmäisellä kerralla, ei enää joka avauksella.

## Versio 0.4.1
* Lisätty asennusohjelmaan valinnainen Käynnistä-valikon kuvakkeen luonti.
* Sisällysluettelon pitäisi nyt olla joissakin tapauksissa siistimpi. Esimerkiksi jos ala- ja ylätason kohde sisältävät saman tekstin samassa kohdassa, nyt näytetään vain ylätason kohde.
* Korjattu tiettyjen CHM-asiakirjojen sisällysluettelot.
* Korjattu absoluuttisia tiedostopolkuja sisältävien EPUB 3 -kirjojen sisällysluettelot.
* CHM-asiakirjojen nimien pitäisi nyt näkyä sellaisina, kuin ne on metatiedoissa määritetty.

## Versio 0.4.0
* Lisätty CHM-tiedostojen tuki.
* Lisätty kirjanmerkkien tuki. Voit lisätä niitä asiakirjoihin rajattomasti. Siirry niiden välillä eteen- ja taaksepäin B- ja Vaihto+B-näppäimillä, lisää kirjanmerkki näppäinkomennolla Ctrl+Vaihto+B ja avaa tiettyyn kirjanmerkkiin siirtävä valintaikkuna näppäinkomennolla Ctrl+B.
* Massamuistiversion ZIP-paketin lisäksi on nyt saatavilla asennusohjelma. Se asentaa Paperbackin Program Files -hakemistoon ja määrittää tiedostoliitokset automaattisesti.
* BOM-merkkejä sisältävät tekstitiedostot dekoodataan nyt oikein, eikä BOM enää näy tekstin alussa.
* Tilariville lisätty paljon uutta tietoa. Se näyttää nyt nykyisen rivin, merkin ja luetun osuuden prosentteina.
* HTML-kommentteja tai script- ja style-tagien sisältöä ei enää näytetä tekstitulosteessa.
* Jos komentorivillä annetaan suhteellinen polku, Paperback tulkitsee sen oikein.
* Prosenttisiirtymää käsitellään nyt omassa liukusäätimeen perustuvassa valintaikkunassaan, joka voidaan avata näppäinkomennolla Ctrl+Vaihto+G.
* Asiakirjoille, joilla ei ole nimeä tai tekijää, asetetaan nyt aina niiden oletusarvot.
* Sijainnin tallennuslogiikka on nyt paljon älykkäämpi ja kirjoittaa levylle vain silloin, kun se on ehdottoman välttämätöntä.
* Asiakirja, joka oli aktiivisena Paperbackin sulkemishetkellä, avataan nyt uudelleen sovelluksen käynnistyessä.
* Siirry riville- ja Siirry sivulle -valintaikkunoihin syötetty tieto puhdistetaan nyt tarkemmin.
* Korjattu EPUB 3 -kirjojen sisällysluettelonavigointi, kun manifestissa on suhteellisia polkuja.

## Versio 0.3.0
* URL-koodattuja manifesteja sisältävien EPUB-kirjojen sisällysluettelot on korjattu.
* Otsikkonavigointi korjattu monitavuisia Unicode-merkkejä sisältävissä HTML-asiakirjoissa.
* Korjattu wxWidgetsin regressiosta johtuva korkea suorittimen käyttöaste asiakirjoissa, joilla on pitkät nimet.
* UTF-8-koodattujen tekstitiedostojen lataus korjattu.
* Korjattu EPUB-kirjojen sisäkkäiset sisällysluettelokohdat, jotka siirtävät kohdistimen väärään kohtaan.
* Korjattu joissakin tilanteissa ilmenevä kaatuminen sovellusta lopetettaessa.
* Lisätty asetus, jolla automaattinen rivitys otetaan käyttöön tai poistetaan käytöstä.
* Paperbackin kehitystä varten lahjoittaminen on nyt mahdollista joko ohje-valikon uudella Lahjoita-vaihtoehdolla tai GitHub-koodivaraston pääsivun alalaidassa olevan ”Sponsor this project” -linkin kautta.
* Markdown-asiakirjoilla on nyt aina nimi, ja Paperbackin pitäisi nyt pystyä lataamaan käytännössä mikä tahansa Markdown-tiedosto.
* PDF-asiakirjoilla on nyt aina nimi, vaikka metatiedot puuttuisivat.
* Otettu käyttöön Chromiumin käyttämä PDF-kirjasto, joka parantaa merkittävästi PDF-tiedostojen jäsennyksen luotettavuutta koko sovelluksessa.
* Samanaikaisesti voi nyt olla käynnissä vain yksi Paperback-kopio. Jos käynnistät paperback.exe:n tiedostonimellä ohjelman jo ollessa käynnissä, kyseinen asiakirja avataan jo käynnissä olevaan kopioon.
* Voit nyt sulkea välilehtisäätimessä näkyvän asiakirjan painamalla sen kohdalla Delete-näppäintä.

## Versio 0.2.1
* ”Siirry sivulle” -valintaikkunan sivunumerokentän selitteessä näytetään nyt sivujen kokonaismäärä.
* Asiakirjan sisällöstä voidaan nyt siirtyä Sarkain-näppäimellä avoimien asiakirjojen luetteloon.
* Korjattu virhe, jonka vuoksi otsikkonavigointinäppäimet saattoivat toisinaan avata äskettäin avattuja asiakirjoja, jos niitä oli tarpeeksi.
* Paperback poistaa nyt tarpeettomat pehmeät tavuviivat tekstitulosteesta.
* Korjattu otsikkonavigointi, joka siirsi toisinaan väärän merkin kohdalle.

## Versio 0.2.0
* Lisätty tuki markdown-asiakirjoille.
* Lisätty tuki PDF-asiakirjoille. Siihen sisältyy myös mahdollisuus sivujen välillä siirtymiseen.
* Lisätty otsikkonavigoinnin pikanäppäimet HTML-sisällölle, kuten EPUB-kirjoille ja Markdown-asiakirjoille. Nämä pikanäppäimet on suunniteltu toimimaan samalla tavalla kuin ruudunlukijoissa.
* Korjattu EPUB-tiedostojen lataus, kun manifesteissa on URL-koodattuja tiedostonimiä.
* Upotettua XHTML:ää sisältävien EPUB 3 -kirjojen avaaminen on korjattu.
* Jos asiakirjassa ei ole sisällysluetteloa tai lukuja, vastaavia valikkokohteita ei enää vain poisteta käytöstä, vaan sen sijaan puhutaan asianmukainen ilmoitus.
* Lisätty äskettäin avattujen asiakirjojen valikko. Siihen tallennetaan tällä hetkellä 10 viimeksi avattua asiakirjaa, ja Enter-näppäimen painaminen jonkin kohteen kohdalla avaa kyseisen asiakirjan luettavaksi.
* Etsi-valintaikkuna on kirjoitettu kokonaan uudelleen, joten sitä on nyt paljon helpompi käyttää. Siihen on lisätty myös viimeisimmän 25 haun historia sekä sääntölausekkeiden tuki.
* Aiemmin avatut asiakirjat muistetaan nyt myös sovelluksen uudelleenkäynnistyksen jälkeen. Tämä toiminto voidaan määrittää Työkalut-valikon uudesta Asetukset-kohdasta.
* Lisätty näppäinkomento Vaihto+F1, joka avaa readme-tiedoston Paperbackissa.

## Versio 0.1.0
* Ensimmäinen julkaisu.
