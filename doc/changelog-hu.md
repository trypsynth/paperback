<!-- machine-translated from doc/changelog.md (source-hash: 1484ef05ce777b06; sections: c43d03e2,e4f1f136,8a420561,436e75b4,329278e6,f0374440,62e84dea,6bbe9088,19cc14d9,7ad955dc,3543aacf,4b749787,36d411fa,99db8b67,ce69b2d9,f9fbbaaa,80b572d9,2ddd81eb,4045d9a6,b99edfe2,e2f39871,0a55e308,d89c8565); please review and edit as needed -->

# Változásnapló

## 1.4-es verzió

### Hozzáadva

#### Több verziós könyvek
* Az az EPUB, amely a szövegének egynél több verzióját tartalmazza, például egy regényt és annak fordítását, vagy egy Bibliát több változatban, az adott nyelvnek megfelelő verzióban nyílik meg. A `F8` és a `Shift+F8` a következő, illetve az előző verzióra ugrik, és ugyanazon a szövegrészen marad, a `Ctrl+F8` (macOS-en `Cmd+F8`) pedig felsorolja az összeset. A Paperback megjegyzi a kiválasztott verziót, a könyvjelzők és a jegyzetek pedig minden verzióba átkerülnek.
* iOS-en és Androidon ezek a könyvek a telefon nyelvén nyílnak meg.

#### Android
* Új megjelenés a Paperback saját színeivel, meleg Papírszerű oldal nézettel és talpas betűtípus választásával a könyvek szövegéhez.
* A lapok alatti Felolvasás és Olvasás kapcsoló váltja fel a menü módválasztó elemeit. A felolvasási mód a fejezetet és egy nagyobb szövegrészt mutatja, a könyvön végighaladó csúszkával.
* A szöveges mód megjeleníti a könyv képeit, a leírásukkal mint képaláírással.
* Ha nincs megnyitva könyv, a Paperback elmondja, mit tud, és felkínálja a Könyv megnyitása és a Mintakönyv kipróbálása lehetőséget.

#### Matematika
* A Matematikai képletek megjelenítése beállítás a Beállítások Dokumentumok lapján, valamint az iOS-es és az Androidos Beállításokban a képleteket AsciiMath, egyszerű szöveg, Nemeth-braille vagy Unified English Braille formában jeleníti meg. A felolvasás mindig szavakkal mondja ki őket.
* iOS-en és Androidon a képletre koppintva, vagy a Képlet megjelenítése művelettel a képlet külön nézetben nyílik meg.

#### Olvasás és kijelölés
* Az `F6` minden lenyomásra többet jelöl ki: a szót, a mondatot, a sort, a bekezdést, az oldalt, majd az egész dokumentumot. A `Shift+F6` egy lépést visszalép, a `Ctrl+F6` pedig felolvassa a kijelölést. macOS-en és Linuxon nincs sor lépés.
* Az Eszközök > Kijelölés exportálása csak a kijelölt szöveget menti egyszerű szövegként, HTML-ként vagy Markdownként.
* A Sorhossz korlátozása a Beállítások Megjelenés lapján a sorokat a megadott karakterszám körül tartja. A képernyőolvasók is a rövidebb sorokat olvassák fel.
* A Papírszín használata a háttérszín beállításában meleg tónusú oldalt ad, amely illik a szöveg színéhez.
* A Képek és ábrák elrejtése a Beállítások Dokumentumok lapján, valamint iOS-en és Androidon a Beállításokban eltávolítja a képeket és a leírásaikat a szövegből.
* Az Üres sorok eltávolítása a TXT- és RTF-dokumentumokból ugyanitt minden üres sort kivesz. Kapcsolja ki azoknál a könyveknél, amelyek a bekezdéseket csak üres sorral jelölik, például a Project Gutenberg könyveinél.
* Windowson és macOS-en, ha kikapcsolja a „Hivatkozások jelölése a szövegben” beállítást a Beállítások Dokumentumok lapján, a képernyőolvasók olvasás közben nem mondják ki, hogy „hivatkozás”. A hivatkozásokra továbbra is el lehet lépni, és követhetők.

#### Felolvasás
* Windowson a SAPI 4 szintetizátorok, például a Microsoft Sam, a Mary és a Mike, a TruVoice, valamint az IBM ViaVoice felolvasnak. Telepítés után a SAPI 4 önálló motorként jelenik meg a Beállítások Hang lapján. Ha egy régi szintetizátor összeomlik, a könyv nyitva marad, és az olvasás folytatódik.
* Windowson a 32 bites SAPI 5 beszédhangok a többivel együtt, a SAPI 5 alatt szerepelnek a listában. Az egyes beszédhangok neve jelzi, hogy 32 bites vagy 64 bites, és egy jelölőnégyzettel elrejthetők azok a 32 bites beszédhangok, amelyeknek van 64 bites változatuk is.

#### Braille
* Az angol braille könyvek abban a kódban nyílnak meg, amelyben íródtak, EBAE vagy UEB kódban. Ha a Paperback rosszul ismer fel egyet, válassza ki a kódját a Nézet > Braille-kód menüpontban.
* A braille könyvekben a félkövér, a dőlt és az aláhúzott szöveg megjelenik, és megmarad a HTML- és Markdown-exportálás során.

#### Scribe for Documents
* Az állapotsor megjeleníti, hogy egy PDF-fájl mekkora részét konvertálta a program.
* A Mentés másként a Saját dokumentumok területén a konvertált dokumentumot EPUB-könyvként, Word-dokumentumként, PDF-fájlként, weboldalként, braille-fájlként, DAISY hangoskönyvként, MP3 hangfájlként vagy MOBI-könyvként menti.

#### Új formátumok
* Kurzweil 1000-könyvek (`.kes`) a könyvjelzőikkel, hivatkozásaikkal és jegyzeteikkel. A könyv az első megnyitáskor ott nyílik meg, ahol a Kurzweil 1000 abbahagyta.
* Önálló FLAC-, Ogg-, Opus-, WAV-, AIFF- és M4A-hangfájlok, az Opus-, Ogg- és FLAC-fájlokban lévő fejezetekkel.
* A Duxbury és a MicroBraille braille-fájljai (`.brl`).
* Word- és OpenDocument-sablonok, `.prc` könyvek és a Calibre `.htmlz` fájljai.

#### iOS
* A tartalomjegyzék megmutatja, hogy az egyes fejezetek a könyv hányadánál kezdődnek.
* A Felolvasás nézet a csúszka alatt mutatja, hogy hol tart a fejezetben.

#### Általános
* Olyan oldalelrendezés, amely minden sort külön kezel a PDF saját sorrendjében, hasábok keresése nélkül, így a több sorba törő cellákat tartalmazó táblázatban minden cella egyben marad. A Beállítások Dokumentumok lapján és a Nézet > Oldalelrendezés menüben található, a sorokat különválasztó régi beállítás pedig átkerül ide. A `pb --layout drawn-lines` ugyanezt teszi.
* Az Újranyitás kódolással a Nézet menüben, iOS-en és Androidon pedig a További lehetőségek között egy olyan szöveges, HTML-, Markdown- vagy reStructuredText-dokumentum karakterkódolását állítja be, amelyben a betűk hibásan jelennek meg. A `pb --encoding` ugyanezt teszi, a `pb --list-encodings` pedig kilistázza a kódolásokat.

#### pb
* A `--lines` és a `--percent` a dokumentumnak csak egy részét konvertálja, ahogy a `--pages` is.
* A `--language` azt választja ki, hogy a könyv melyik változatát konvertálja, ha a könyv több nyelvű változatot tartalmaz.

### Módosítva
* A dokumentumok a háttérben nyílnak meg, így a Paperback nem fagy le egy nagy dokumentum megnyitásakor. Ha egy dokumentum lassan nyílik meg, megjelenik egy ablak Mégse gombbal. Indításkor először az utoljára olvasott dokumentum nyílik meg.
* Egy beállítás módosítása vagy a lemezen megváltozó fájl már nem fagyasztja le a Paperbacket, miközben újra betölti a dokumentumokat.
* macOS-en a Beállítások natív beállítási ablak. Minden módosítás azonnal érvénybe lép, és az ablakot olvasás közben is nyitva hagyhatja.
* A párbeszédpanelek gombjai azt írják, amit csinálnak, például Ugrás, Megnyitás, Mentés vagy Indítás az OK helyett. macOS-en a Tartalomjegyzéken nincsenek gombok, és azokról a párbeszédpanelekről, amelyeknek csak Bezárás gombjuk volt, az is eltűnt: a `Return` az adott elemre ugrik, az `Escape` pedig bezár.
* Windowson a menük minden billentyűparancsot úgy mutatnak, ahogy az a billentyűzetkiosztáson szerepel.
* Az a billentyűparancs, amelyhez megnyitott dokumentum kell, jelzi, ha nincs ilyen, ahelyett, hogy nem csinálna semmit.
* A címsorok fölött nagyobb a térköz, az olvasási nézetben pedig szélesebbek a margók.
* A háttér nélküli vonalrajzok Windowson, macOS-en és iOS-en világosan jelennek meg a sötét oldalon.
* A TXT- vagy RTF-fájlokban egymás után szereplő több üres sor egyként jelenik meg.
* A képletek olvasása gyorsabb, és több szimbólumot ismer fel.
* A régebbi kódolású szövegfájlok, például a Windows-1250 vagy a Windows-1251 kódolásúak, gyakrabban felismerhetők, ha a Paperback vagy a rendszer nyelvén vannak.

### Javítva

#### Általános
* A könyvjelzők, jegyzetek és az olvasási pozíció ugyanazokon a szavakon maradnak, ha a dokumentum szövege megváltozik, például a fájl szerkesztésekor, vagy ha egy beállítás módosítja az olvasás módját.
* Az a sérült dokumentum, amely korábban a Paperback bezárását okozta, most már csak nem nyílik meg.
* A Paperback már nem marad futva, miután az ablaka frissítés miatt bezárult, miközben egy párbeszédpanel nyitva volt.
* A sok képet tartalmazó hosszú PDF-ek sokkal gyorsabban megnyílnak.

#### Dokumentumok
* Az xHE-AAC formátumú Audible-könyvek és néhány más Audible M4B-fájl lejátszható, nem marad néma.
* A Markdown feladatlistái megadják, hogy az egyes elemek be vannak-e jelölve.
* A Markdown-exportálás valódi listákat ír, a beágyazásukkal és a számozásukkal együtt.
* Egyes PDF-fájlokban, például a Ghostscript `ps2pdf` eszközével készítetteknél a rövid szavak már nem folynak össze.
* A Windows súgóhivatkozásai, amelyek egy témakör közepére mutatnak, működnek.
* A hasábok szerint olvasott PDF-oldalakon a felső index, például a 2 az O(n²) kifejezésben, a saját sorában marad, és nem külön sorként olvasódik fel, az utolsó szövegsor mellé állított oldalszámot pedig a program kiveszi, így az nem a mondat közepén hangzik el.

#### macOS
* A VoiceOver használata esetén a Paperback már nem válik válaszképtelenné a sok hivatkozást tartalmazó könyvekben.
* A Tartalomjegyzék és az Elemek címei már nem szerkeszthetők véletlenül.

#### iOS és Android
* A tartalomjegyzék azonnal megjeleníti a könyv fejezeteit, ha azok mind egyetlen bejegyzés alatt vannak.
* iOS: a hangoskönyvek jobban szólnak, normál és gyorsított sebességnél is.
* iOS: azok a beszédhangok, amelyek neve korábban egyformának tűnt, például a Classic Voices, most a teljes nevükkel jelennek meg.

## 1.3-as verzió

### Hozzáadva

#### iOS
* A fülek alatti Felolvasás és Olvasás kapcsoló váltja fel a menü módokra vonatkozó elemeit. A Felolvasás mód a fejezetet és egy nagyobb szövegrészt mutatja, egy a könyvben haladó csúszkával, az olvasósáv vezérlői pedig gombokra hasonlítanak.
* Az Olvasás mód megjeleníti a könyv képeit, a leírásukkal mint képaláírással.
* A Paperback saját színei, egy meleg Papírszerű oldal és egy talpas betűtípus a könyvek szövegéhez. iPaden a sorok kényelmes szélességűek maradnak.
* Ha nincs megnyitva könyv, a Paperback elmondja, mire való, felkínálja a Könyv megnyitása lehetőséget, valamint a Mintakönyv kipróbálása lehetőséget, amely megnyitja az angol nyelvű, illusztrált *Alice Csodaországban* című könyvet.

#### Szkennelés
* A Szkennelés mentése másként a szkennelést JPEG-képként vagy PDF-fájlként is menti. Ezek csak a képeket őrzik meg, a felismert szöveget nem.
* Windowson a Dokumentum szkennelése működik dokumentumkamerákkal is, például a Freedom Scientific PEARL készülékével. A Következő oldal szkennelése minden egyes megnyomása egy képet készít, és a kép felismerés előtt világosabb lesz.

#### Új formátumok
* A BES-ből és az azt író szerkesztőkből származó japán braille-fájlok (`.bes`, `.bet`), kanára visszafordítva, az átíró által megjelölt címsorokkal.

#### Általános
* Windowson és macOS-en a képek a szövegben jelennek meg, az őket tartalmazó bekezdés alatt.
* macOS-en a VoiceOver a dokumentumban lévő hivatkozásoknál kimondja, hogy „hivatkozás”, és felsorolja őket a Hivatkozások rotorában. A hivatkozásra kattintva követhető, ahogy az `Enter` billentyűvel is.
* Az Amazonról vásárolt Kindle-könyveknél, valamint az Adobe, az Apple vagy a Readium LCP által zárolt EPUB-könyveknél a program jelzi, hogy a könyvet DRM védi, ahelyett, hogy úgy tenne, mintha a könyv sérült lenne.

### Módosítások
* Az olvasónézet új alapértelmezett megjelenést kapott: sortörés, nagyobb betűméret, félkövér címsorok, margók és térköz a bekezdések között.
* Ha a frissítésre a Nem lehetőséget választja, a Paperback 12 órát vár, mielőtt újra rákérdez, ahelyett hogy minden indításkor megtenné. A Beállítások Általános lapján 1 órát, 1 napot vagy a következő indítást választhatja. A Frissítések keresése továbbra is mindig keres.
* iOS: A További lehetőségek csoportosítva van, a Legutóbbi dokumentumok a Könyv megnyitása alatt található, az Összes bezárása a lapoknál van, a Szavak száma pedig eltűnt a menüből. A Dokumentuminformáció továbbra is megjeleníti a szavak számát.
* iOS: A Beállításokban a beszédsebesség és a hangmagasság, valamint az olvasósáv sebessége VoiceOver számára egy-egy állítható vezérlő, a haladást jelző csúszka pedig csak a százalékos értéket mondja.
* Linux: a telepítés ugyanazokat a kérdéseket teszi fel, mint a Windows-telepítő, a Paperback minden olvasott formátumnál megjelenik a Megnyitás ezzel menüben, a fájlkezelők pedig már felismerik a braille-, Info-, OS/2- és Kindle-fájlokat.

### Javítva
* A kínai és japán könyvekben minden karakter és kana egy szónak számít, így a szavak száma és az olvasási idő már nem jön ki jóval kevesebbnek a valósnál.
* A Macen készített, hangoskönyv-részeket tartalmazó zip-fájl már nem sorolja fel a Mac rejtett fájljait hangsávként, és sokkal gyorsabban megnyílik.
* iOS: az iOS 27.2-n a hosszú bekezdéseket a program a végéig felolvassa, és nem ugrik a következő bekezdésre.
* iOS: a zárolt képernyőn látszik, hogy a hangoskönyvben hol tart, és mennyi a teljes hossza.
* iOS: az indításkor újra megnyitott könyvek megnyitottként jelennek meg a Legutóbbi dokumentumok között, minden könyv csak egyszer szerepel, és a Paperback saját mappájában lévő könyv újratelepítés után is megtalálható.
* Linux: a sor- és bekezdésköz működik.

## 1.2-es verzió

### Újdonságok

#### Szkennelés
* A Fájl > Dokumentum szkennelése paranccsal papírt szkennelhet síkágyas vagy lapadagolós szkennerről, egy- vagy kétoldalasan, a rendszer saját szkennelési támogatásával, hálózati szkennerekkel is. A Paperback minden lépést hangosan bejelent, minden oldalt már az érkezésekor szövegfelismeréssel elolvas, a fejjel lefelé álló vagy 90 fokkal elfordult oldalakat a helyes állásba forgatja, és a szkennelést olyan dokumentumként nyitja meg, amelyet olvashat, kereshet benne és exportálhat.
* Az Újraszkennelés lecseréli a rosszul sikerült oldalt, a kétoldalas szkennelésből kihagyhatók a lapok üres oldalai, a Szkennelés mentése másként pedig a szöveggel együtt oda menti a szkennelést, ahová szeretné. Az összeomlás miatt megszakadt szkennelés az utolsó teljes oldaláig helyreáll.

#### Felolvasás
* Bármely dokumentum felolvasása, Windowson a OneCore és a SAPI 5 beszédhangjaival, macOS-en a rendszer saját beszédhangjaival. A `Ctrl+Space` elindítja és leállítja a felolvasást, a léptetőbillentyűk bekezdéseket ugranak át, a sebesség és a hangerő billentyűi pedig ugyanúgy működnek, mint a hangoskönyveknél.
* A beszédhang, a beszédsebesség, a hangmagasság és a bekezdések közötti szünet a Beállítások Hang lapján választható ki, egy mintagombbal kipróbálható, és egy könyvnek saját beszédhang is adható.
* A felolvasás a kurzornál kezdődik, újraindul, bárhová viszi a kurzort, és a kurzor minden kimondott szóra továbblép.
* A kiejtési szótár (a Beállítások Hang lapján) megváltoztatja, hogyan hangzanak el a szavak: minden szabály egy szót vagy egy mintát cserél le, illeszkedhet csak teljes szavakra, vagy lehet reguláris kifejezés, és ki- és bekapcsolható.

#### Braille
* A Braille Ready fájlok (`.brf`) és a PEF-könyvek síkírásra visszafordítva nyílnak meg, a Beállításokban kiválasztott braille-kóddal.
* Az eBraille-könyvek (`.ebrl`) síkírásban nyílnak meg, ha ez megvan bennük, egyébként a bennük megnevezett braille-kóddal visszafordítva.
* Az NLS BARD braille-könyvek a zipből vagy annak `.bopf` fájljából egyetlen könyvként nyílnak meg, az összes kötetükkel, a csomagjukban megnevezett braille-kóddal.
* A braille-könyvek braille-kijelzőn való olvasásához a Beállítások Dokumentumok lapján egy beállítás braille-írásban tartja őket, Unicode-braille-ként, így a képernyőolvasó az átíró braille-szövegét mutatja, ahelyett hogy a síkírást fordítaná vissza braille-re. A `pb --keep-braille` ugyanezt teszi.
* A program felismeri a más ország braille-ASCII-jával írt braille-fájlokat, például a norvég, a dán, a francia, a spanyol, a szlovák, a cseh és a magyar fájlokat.

#### Scribe for Documents
* Dokumentumok konvertálása a Pneuma Solutions Scribe for Documents szolgáltatásával, Windowson és macOS-en, a Szolgáltatások > Scribe > Dokumentum konvertálása paranccsal; az olvasást már az oldalak érkezése közben elkezdheti. A megnyitott dokumentum konvertálása a dokumentum saját lapján jelenik meg.
* Bejelentkezés a Scribe-ba a Beállítások Scribe lapján, ahol azt is láthatja, hány oldala maradt, és beállíthatja a fiók konvertálási alapértelmezéseit.
* A Szolgáltatások > Scribe > Saját dokumentumok paranccsal újra megnyithatja a korábbi konvertálásokat, vagy áthelyezheti őket a kukába.

#### Új formátumok
* XPS- és OpenXPS-dokumentumok.
* RAR-archívumok és RAR-képregények (`.cbr`).
* GNU Info-kézikönyvek, gzippel tömörítve vagy részekre bontva is, a menüikkel, kereszthivatkozásaikkal és tárgymutatójukkal.
* OS/2-súgófájlok és -könyvek (`.inf`, `.hlp`), a képeikkel és hivatkozásaikkal.
* PalmDOC-könyvek.
* `.shtml` oldalak, valamint a nem tömörített EPUB-könyvek, az `.opf` fájljukkal megnyitva.
* Az MP3- vagy M4B-részeket tartalmazó zip egyetlen hangoskönyvként nyílik meg.
* Qt-súgófájlok (`.qch`), vagyis a Qt Assistant és a Qt Creator által olvasott dokumentáció, például a Qt és a CMake saját súgója.
* QRead-könyvek (`.qrd`), vagyis azok a másolatok, amelyeket a QRead minden megnyitott könyvről mentett; első alkalommal ott nyílnak meg, ahol a QReadben abbahagyta.

#### Hangoskönyvek
* Az Ugrás az időpontra (`Ctrl+J`) egy adott időpontra ugrik, például `1:23:45` vagy `+5:00`.
* Az `=` azt is bejelenti, hol tart a könyvben és milyen hosszú, a `Shift+=` pedig ugyanezt a fejezetre; ez a Hang menüben is megvan, Fejezeten belüli haladás bejelentése néven.
* Az Ugrás adott százalékra attól a ponttól játssza le a könyvet, nem annak a fejezetnek az elejétől, amelybe a pont esik.
* A fejhallgató lejátszás, szünet és ugrás gombja vezérli a könyvet, és ha megváltozik az alapértelmezett kimeneti eszköz, a lejátszás átvált rá.

#### Általános
* Probléma jelentése a Súgó menüben: elküldi a hiba leírását, és ha a Paperback váratlanul leállt, a következő indításkor felajánlja.
* Szöveges könyvben a `Shift+=` bejelenti, hol tart a fejezetben, és hány szó van még hátra.
* Az EPUB- és HTML-könyvekben az üres leírású képek is megjelennek, ha elég nagyok ahhoz, hogy tartalomnak számítsanak, például a beszkennelt levelek és ábrák.
* A hivatkozásokban és táblázatcellákban lévő képletekre is lehet navigálni.
* A HTML-exportálás megőrzi az idézetblokkokat, az ábrákat, a definíciós listákat, a széljegyzeteket, a sortöréseket, a felső és az alsó indexeket.
* Windowson a képernyőolvasók olvasás közben „hivatkozás”-t mondanak a dokumentum hivatkozásainál, és a hivatkozásra kattintva a program követi, ahogy az `Enter` billentyűre is.
* Oldalelrendezés-beállítás a rossz sorrendben olvasott PDF-ekhez, a Beállítások Dokumentumok lapján, egyetlen dokumentumhoz pedig a Nézet > Oldalelrendezés menüben: a hasábok szerinti olvasás a szöveg helyzetéből állapítja meg a hasábokat, a dokumentum saját sorrendje helyett, és minden sort külön is hagyhat. Ez váltja fel azt a beállítást, amely a sorokat külön hagyta. A `pb --layout` ugyanezt teszi.

#### iOS és Android
* Az Ugrás képernyőn Időpont mód is van a hangoskönyvekhez, iPad-billentyűzeten `Cmd+J`, és a lejátszási képernyő mutatja, hol tart és milyen hosszú a könyv.
* Minden könyv megjegyzi a saját navigációs egységét.
* Az Összes bezárása a További lehetőségek menüben az összes megnyitott dokumentumot bezárja.
* Könyvjelzők és jegyzetek az olvasó felső sávjának egy gombjával: tartsa lenyomva, vagy használja a képernyőolvasó műveleteit, ha jegyzetet szeretne hozzáadni, vagy meg szeretné nyitni a Könyvjelzők listát. Ezek ugyanazok a könyvjelzők, mint az asztali verzióban, így a `.paperback` fájlokkal együtt utaznak, és billentyűzettel az asztali verzió könyvjelző-billentyűi is működnek.
* A felolvasósáv alatti haladásjelzőre koppintva a fejezet adatai jelennek meg: a fejezet neve, a százalék és a hátralévő szavak, hangoskönyvben pedig az időadatok.
* A rossz sorrendben olvasott PDF-ekhez az oldalelrendezés-beállítás a Beállításokban van, egyetlen PDF- vagy XPS-dokumentumhoz pedig a További lehetőségek menüben.
* Androidon is van kiejtési szótár a Beállításokban, és a szabályokat mostantól mindkét alkalmazás pontosan úgy alkalmazza, mint az asztali verzió. Az iOS-alkalmazás az első megnyitáskor átveszi a korábban mentett szabályokat, így azok nem vesznek el.

#### pb
* A pb a legtöbb szöveges formátumon kétszer-négyszer gyorsabb, és egyszerre annyi dokumentumot konvertál, ahány processzor van, vagy amennyit a `--jobs` megad.
* A `--braille-table` megadja a braille-könyv kódját, a `--list-braille-tables` felsorolja a kódokat, a `--version` pedig kiírja, melyik pb-verzióról van szó.

### Módosítások
* A Beállítások hat lapra oszlik, a beállítások minden fajtájának egy lap jut.
* A PDF-ek, a nagy CHM-referenciák és a MOBI-könyvek gyorsabban nyílnak meg.
* A Windows-telepítő kevesebbet kérdez: a Paperback minden általa olvasott formátumnál megjelenik a Társítás menüben, a telepítő pedig csak azt ajánlja fel, hogy az EPUB-könyvek és a PDF-ek alapértelmezett alkalmazása legyen. A Start menü parancsikonja mostantól alapértelmezés szerint be van kapcsolva.
* A Windows-telepítő a Windows megjelenítési nyelvén nyílik meg, ha a Paperback le van fordítva erre a nyelvre, ha pedig nincs, megkérdezi, melyik nyelvet használja.

### Javítások

#### Általános
* Az írásjeles billentyűparancsok minden billentyűzetkiosztáson működnek: a program a billentyű amerikai billentyűzeten elfoglalt helye alapján ismeri fel őket.
* A Paperback már nem fagy le, ha egy `Shift`-es írásjeles billentyűparancs megnyitja a Beállításokat, ha a parancssorból olyan fájlt nyitnak meg, amelyet nem tud olvasni, vagy ha szövegfelismerési eredmény, egy másik példányból küldött fájl vagy az elalvási időzítő jelzése érkezik, miközben egy párbeszédpanel nyitva van.
* A nagyon mélyen egymásba ágyazott HTML- és XML-dokumentumok már nem okoznak összeomlást.
* A be nem tölthető konfigurációt a program nem írja felül, hanem `.bad` fájlként megtartja, és a mentés már nem hagyhatja félig megírva.
* A Fájl > Kilépés menti az ablak méretét és a megnyitott lapot, és eltávolítja a tálcaikont.
* A rendszertálcára rejtett Paperback már nem terhel folyamatosan egy processzormagot, és a bezárt párbeszédpanelek már nem maradnak a memóriában.
* Ha a Paperback futása közben több fájlt nyit meg, mindegyik megnyílik.
* A program bejelenti a dokumentum címét, amikor a dokumentum úgy nyílik meg, hogy előtte nem zárult be párbeszédpanel.
* A tartalomjegyzék-bejegyzés fejezetszámát a program a címével együtt jelenti be.
* macOS-en és Linuxon az egyszerre be nem tölthető hosszú dokumentum már nem fut előre a végéig, és nem azt menti olvasási pozícióként.
* macOS-en a lejátszás átvált az új alapértelmezett kimeneti eszközre, például a fejhallgató kihúzásakor, ahelyett hogy a Paperback újraindításáig elnémulna.
* macOS-en a VoiceOver a Beállítások csoportjainak vezérlőit a csoporton belül olvassa fel, a számmezőket (például az Olvasási sebességet) a címkéjükkel nevezi meg, és a legördülő listák nevét már nem mondja kétszer.

#### Dokumentumok
* Az elrendezéshez táblázatot használó oldalak szövegként olvashatók, így bennük is működik a Keresés, az `Enter` és a címsorok.
* Az újrakezdett számozású Word-listák számozása mindig ugyanaz, az újrakezdési értéktől indul.
* Az OpenDocument-táblázatok fejlécsorokon és sorcsoportokon belüli sorai már nem vesznek el.
* A DTBook-könyvek egymásba ágyazott listái megtartják a szintjüket.
* A sérült MOBI-fájlok már nem okoznak összeomlást.
* Az olyan man-oldal, amely egy nem telepített oldalra irányít át, megmondja, melyik az az oldal.
* A közép-európai vagy más nemzeti kódlapú szövegfájlok és a DOS-os szövegfájlok a helyes karakterekkel nyílnak meg, a szavak belsejében megjelenő jelek helyett.
* Az a tartalomjegyzék-bejegyzés, amelynek a horgonya a címsorának belsejébe esik (például egy iniciálé után), a sor elejére visz, és a címsor úgy hangzik el, ahogy a sorban le van írva.
* A Markdown-exportálás már nem ír üres félkövér vagy dőlt jelölést.

#### iOS és Android
* iOS: iOS 27.3-on a felolvasás már nem áll meg az első bekezdés után.
* iOS: a letöltött könyv bezárás után bezárva marad.
* Android: a hivatkozások, a képek és a táblázatok már nem kerülnek rossz helyre, ha a sorban emoji van előttük.
* Ha egy megnyitott dokumentumot eltávolít a Legutóbbi dokumentumok közül, a dokumentum bezárul, ahogy Windowson is.
* iOS: a VoiceOver már nem kínálja fel kétszer az Eltávolítás műveletet a Legutóbbi dokumentumokban, a Beállításokban pedig a Szövegméret és a Szünet a bekezdések között egy-egy állítható vezérlő.

#### Linux
* A linuxos változat újra fut Ubuntu 24.04-en és az ugyanilyen glibc-vel rendelkező más rendszereken.
* A futó példánynak küldött fájl azonnal megnyílik.

## 1.1-es verzió

### Újdonságok

#### Általános
* Magyar fordítás és kézikönyv.
* Dokumentum megnyitása webcímről, minden platformon. Az `F5` újra letölti.
* Az `F5` újratölti a dokumentumot.
* A `Ctrl+1`–`Ctrl+9` billentyűparancs az első kilenc megnyitott dokumentumra ugrik.
* A `Ctrl+Tab` és a `Ctrl+Shift+Tab` macOS-en és Linuxon is vált a dokumentumok között.
* A Megnyitás párbeszédpanel és az Összes dokumentum ablak minden kiválasztott dokumentumot megnyit, mindegyiket külön lapon.
* Kép mentése a helyi menüből.
* Könyvjelzők és jegyzetek exportálása szövegként vagy HTML-ként.
* Beállítás a naplózási szinthez, és ahhoz, hogy a Keresés kijelölje-e a találatot.
* Az ablak billentyűparancsa bármelyik billentyű lehet; a Billentyűparancsok testreszabása ablak új Rendszerszintű lapján állítható be.
* Másoláskor a Paperback bejelenti, mennyit másolt, és a szöveg a Paperback bezárása után is a vágólapon marad.
* Minden menüpontnak saját gyorsbillentyűje van, minden nyelven.
* A nem olvasható ZIP-fájl a benne lévő dokumentumok listájaként nyílik meg.

#### Új formátumok
* Word for Windows 1 és 2, Word for DOS, Word for Mac 4 és 5, valamint a Word 6 és a Word 95 Unicode-os kiadásai.
* PowerPoint 95.
* Tömörített FictionBook (`.fb2.zip`).
* Azok a DAISY 3-könyvek, amelyek csak egy ZIP-be csomagolt DTBookból vagy csak hangból állnak.

#### Szövegfelismerés
* Szövegfelismerés Linuxon, a Tesseract segítségével.
* Az Aktuális oldal szövegfelismerése (`Ctrl+Shift+R`) újra felismeri az aktuális oldalt, akkor is, ha már van rajta szöveg.
* Egy képen az `Enter` felolvassa a kép szövegét.
* A felismert szöveg követi az oldal elrendezését, és a Paperback megjegyzi, így a szkennelt dokumentum a szövegével együtt nyílik meg.
* A kötegelt szövegfelismerés a már szöveget tartalmazó oldalakat is újra feldolgozhatja, egyszerre több oldalt ismer fel, és leáll, ha bezárja a dokumentumot.

#### Hangoskönyvek
* Mindenhol akár négyszeres sebesség, amely újraindítás után is megmarad.
* Hangerő-szabályozás.

#### PDF-dokumentumok
* Új PDF-motor: gyorsabb, minden processzormagot kihasznál, és nincs szüksége a pdfium könyvtárra.
* Címsorok a címkézetlen oldalakon is, és jobb címek.
* Beállítás az ismétlődő élőfejek és élőlábak megtartására.

#### Egyéb dokumentumok
* Word: számozott és felsorolásos listák, lábjegyzetek, végjegyzetek, megjegyzések, a képek helyettesítő szövege, navigáció a listák között, és a Word saját oldalbeosztása.
* OpenDocument: lábjegyzetek és megjegyzések a szöveg után.
* Cím és szerző a dokumentum metaadataiból a Word-, PowerPoint-, OpenDocument-, RTF-, Markdown- és reStructuredText-dokumentumokban.
* Képregények: cím, író, oldaltípusok és könyvjelzők a ComicInfo.xml fájlból.
* FB2: címsorok, tartalomjegyzék és különálló verssorok.
* A MOBI-, KF8- és tömörített DAISY-könyvek képei menthetők, és szövegfelismeréssel olvashatók.
* Dollárjelek közé írt matematikai képletek a Markdownban.
* Sphinx-direktívák a reStructuredTextben.
* A leírás nélküli képek [Kép] formában jelennek meg.

#### iOS és Android
* A nyelv kiválasztható a Beállításokban.
* A Dokumentuminformáció mutatja, hol tart, valamint a hangoskönyv fájljainak számát és lejátszási idejét.
* A Paperback megjegyzi a szövegmódot.
* A keresés után is folytatható a folyamatos felolvasás.
* iOS: a szövegmód újraépítve a VoiceOverhez. Az Összes felolvasása az egész könyvön végigmegy, a rotor mindenhová elér, a listák és a táblázatok valódi listák és táblázatok, a háromujjas legyintés lapoz, a háromujjas koppintás pedig bejelenti az oldalt és a százalékot.
* iOS: könyvenként saját beszédhang, beszédsebesség és hangmagasság (A könyv felolvasási beállításai).
* iOS: jelszóval védett dokumentumok.
* iOS: a tömörített DAISY-könyvek és az MP3-hangoskönyvek megosztással is megnyithatók a Paperbackben.
* iOS: az elalvási időzítő a hangoskönyveket is leállítja.
* iOS: szlovák és ukrán nyelv.
* Android: a beszédsebesség és a hangmagasság módosítása már az éppen felolvasott bekezdésre is érvényes, és a rendszer alapértelmezett beszédmotorjával is működik.
* Android: x86_64-es eszközökön is fut.

#### macOS
* Univerzális alkalmazás, amely az Intel- és az Apple-chipes Macen is natívan fut.
* A pb az alkalmazás része.

#### pb
* Konvertálás oldalanként, teljes mappából, fájllistából (`--files-from`) vagy webcímről.

### Módosítások
* A menüsor átrendezve, most nyolc menüből áll.
* Az állapotsoron az „Olvasás” helyett a „Haladás” szó áll.
* A menüparancsok bejelentik, mit tettek, és a menü bezárása már nem nyomja el a bejelentést.
* A frissítés szabályosan bezárja a Paperbacket, majd újra előtérbe hozza.
* A hatalmas szövegfájlok a korábbi memóriaigény töredékével nyílnak meg, és megszűnt a 4 GB-os korlát.
* Gyorsabb a MOBI-, Word- és HTML-konvertálás, az Összes keresése és a keresés az Összes dokumentum ablakban.
* A Windowsra készült programfájl 3 MB-tal kisebb.

### Javítások

#### Általános
* Az írásjeles billentyűparancsok azokon a billentyűzetkiosztásokon is működnek, amelyeken ezekhez Shift kell; a Billentyűparancsok testreszabása megjelöli azokat, amelyeket az Ön kiosztásán nem lehet begépelni.
* A `Win+D` után a fókusz visszatér a dokumentumra.
* Összeomlás egy új dokumentum könyvjelzőinek megnyitásakor, az Összes keresésében és néhány sérült MOBI-fájlnál.
* A reguláris kifejezéses keresés a teljes találatot jelöli ki.
* A hangoskönyvek állapotsora már nem váltogat a hang és a szöveg szerinti haladás között.
* A szavak száma a szövegfelismeréssel beolvasott szöveget is tartalmazza.
* A szkennelt oldalak már nem jelentik be a saját képüket.
* A telepítő PATH-beállítása.
* Linuxon a frissítés megtalálja a letöltött fájlt, és az AppImage AppImage-ként frissül.
* A Word- és OpenDocument-fájlokban a megjegyzések sora le van fordítva.

#### Dokumentumok
* A bináris adatként megnyíló Windows Write-fájlok.
* PDF: oldaltöréseknél ismétlődő szöveg a címkézett PDF-ekben, elsőként felolvasott második hasáb, elveszett szóközök és sorvégi elválasztójelek, Type 3 betűtípusú szöveg, valamint a tartalomjegyzékek pontozott vezetővonalai.
* RTF: csak CR karakteres sorvégek, kötőjellel felsorolt listák, az első bekezdés előtti szöveg, ékezetes és CJK-szöveg, egy kettőzött fordított perjel után elveszett szöveg, valamint `.doc` néven mentett RTF.
* Sérült tárolójú Word- és PowerPoint-fájlok, amelyeket a Word még meg tud nyitni.
* Word: szöveg a követett változásokban, a mezőkben és a táblázatcellákban.
* PowerPoint: hivatkozások, szöveg nélküli diák és emojik.
* `<` és `&` a Word-, PowerPoint- és OpenDocument-táblázatok celláiban.
* A LibreOffice mostani verziójával mentett, jelszóval védett OpenDocument-fájlok.
* A CHM-fájlok a saját kódlapjukkal, a HTML- és DAISY-fájlok a bennük megadott kódolással.
* Azok a tömörített DAISY-könyvek, amelyek hivatkozásaiban eltér a kis- és nagybetű, valamint azok a DAISY 2.02-könyvek, amelyekből csak a szakaszok első mondatrésze hangzott el.
* A `.so`-val más oldalra átirányító man-oldalak.
* A Markdown-fájlok elején álló metaadatblokk (front matter) már nem jelenik meg szövegként.

#### macOS
* A sor elejére ugró navigáció, az elemek aktiválása billentyűzetről és a másolás bejelentése.
* A VoiceOver helyi menü parancsa a Paperback saját helyi menüjét nyitja meg.
* Billentyűparancs használatakor a VoiceOver már nem olvassa fel a menüpont nevét, így nem szól bele a parancs bejelentésébe.

#### iOS és Android
* iOS: nagy könyvek helyreállítása közben a rendszer már nem állítja le az indítást.
* iOS: az alkalmazás azon a lapon nyílik meg újra, amelyen olvasott, egy lap bezárása után már nem kezdi felolvasni az előző könyvet, és a Legutóbbi dokumentumok megtartja a sorrendjét.
* iOS: a hangoskönyveket már nem bontja ki újra minden indításkor.
* iOS: a kiejtési szótár reguláris kifejezéses szabályai elfogadják a `\1` hivatkozást.
* Android: felolvasás jelszóval védett dokumentumokból.
* Android: az Előző a dokumentum elején már nem olvassa fel újra az első bekezdést, és a szövegmód már nem ugrik görgetés közben.
* Android: kisebb akkumulátorhasználat olvasás és szüneteltetés közben.

## 1.0-s verzió

Az 1.0 az első kiadás mind az öt platformon: Windowson, macOS-en, Linuxon, iOS-en és Androidon; az iOS- és az Android-alkalmazás az App Store-ban, illetve a Google Playen érhető el.

### Újdonságok

#### Általános
* Linux-támogatás AppImage- vagy tar.gz-csomagként, asztali integrációval, így a dokumentumok a fájlkezelőből is megnyithatók.
* Az `Alt+F9` billentyűparanccsal megjelölheti a kijelölés elejét, az `Alt+F10` billentyűparanccsal mindent kimásolhat onnan addig, ahová eljutott, az `Alt+Shift+F9` billentyűparanccsal pedig visszaugorhat a jelöléshez; így hosszú szövegrészt is másolhat anélkül, hogy a Shift és a nyílbillentyűk segítségével végig kellene jelölnie. Mindhárom a Szerkesztés menüben található.
* Az `=` billentyűparancs most már az oldalt is bejelenti a százalék mellett, például „15%, 30. oldal”; az oldalszám nélküli dokumentumoknál a korábbiak szerint működik.
* A névjegy most már megjeleníti a Paperback licencét és az összes fordítót.
* Ukrán fordítás.

#### Új formátumok
* Képregényarchívumok (`.cbz`).
* M4B-hangoskönyvek, fejezetekre bontva.
* Unix-kézikönyvoldalak, `man` és BSD `mdoc` formátumban is, gzippel tömörítve vagy anélkül.
* MP3-hangoskönyvek, fejezetekre bontva, ha a fájl tartalmaz fejezeteket.
* reStructuredText-dokumentumok.
* Windows Write-fájlok (`.wri`).
* WinHelp-fájlok (`.hlp`).
* Word 6- és Word 95-dokumentumok.

#### Szövegfelismerés
* A szkennelt PDF-oldalak most már felismerhetők a Windows és a macOS beépített szövegfelismerésével. Egy szkennelt oldal felismeréséhez nyomja meg rajta az `Enter` billentyűt, egy oldaltartományhoz pedig használja a Kötegelt szövegfelismerés funkciót (`Ctrl+Shift+O`).

#### Navigáció
* Az EPUB- és HTML-dokumentumokban lévő MathML-képleteket a Paperback a MathCAT segítségével AsciiMath formában jeleníti meg. A képletek között az `M` és a `Shift+M` billentyűvel navigálhat, majd az `Enter` vagy a `Space` billentyűvel megnyithatja az eredeti MathML-t a Képletnézetben.
* Összes keresése gomb a Keresés párbeszédpanelen, amely minden találatot tartalmazó sort listáz, így közvetlenül a kívánt sorra ugorhat.
* Táblázatok, Listák és Oldalak nézet az elemlistában (`F7`).
* Az Ugrás sorra, az Ugrás oldalra és az Ugrás adott százalékra most már a `+n` és a `-n` értéket is elfogadja, amellyel az aktuális helyhez képest léphet.
* A saját címsorok nélküli EPUB-, MOBI- és CHM-könyvekben most már a tartalomjegyzékük alapján működik a címsoronkénti navigáció.
* A KF8 (AZW3) könyvek most már támogatják a szakaszonkénti navigációt.
* Azoknál az EPUB-oldalaknál, amelyek csak egy képből állnak, most már megjelenik egy sor a képhez, így rájuk léphet ahelyett, hogy átugorná őket.

#### Hangoskönyvek
* A lejátszási sebesség szabályozása a fél sebességtől a háromszorosig. Használja a `Ctrl+Shift+.` és a `Ctrl+Shift+,` billentyűparancsot vagy a Hang menüt.
* A csak hangot tartalmazó könyvekben a könyvjelzők és a jegyzetek most már pontosan azt az időpontot jegyzik meg, amelynél létrehozta őket.
* A következő és az előző pozíció (`Alt+Left` és `Alt+Right`) most már a hangoskönyvekben is működik.
* A hangoskönyvekben való haladást a program most már a felvétel alapján méri, így az Ugrás adott százalékra és az állapotsor azt mutatja, valójában hol tart.

#### Legutóbbi dokumentumok
* Lista kiürítése elem a Legutóbbi dokumentumok almenüben.

#### PDF-dokumentumok
* Beállítás, amellyel a PDF-ek minden sora különálló marad, és nem egyesülnek bekezdésekké.
* A PDF-ekben lévő képeket és ábrákat a program most már bejelenti.
* Azok a PDF-ek, amelyek tartalmaznak olvasási struktúrát, de egyetlen képüket sem címkézik, most már bejelentik ezeket a képeket, ahelyett hogy teljesen kihagynák őket a könyvből.

#### Webes nézet
* Most már bármely dokumentum megnyitható a webes nézetben, nem csak az EPUB, a HTML és a Markdown.

#### Olvashatóság
* A címsorok most már a szintjüknek megfelelő méretben jelennek meg, a képek és a táblázatok pedig elkülönülnek a környező szövegtől.

#### pb
* A `pb --list-formats` kilistázza az összes formátumot, amelyet a pb be tud olvasni.
* A pb most már megmondja, melyik fájlt nem tudta beolvasni, és miért.

### Javítások

#### Általános
* Az indításkor újra megnyitott könyv most már azonnal olvasható, és nem marad néma addig, amíg be nem zárják és újra meg nem nyitják.
* A hiányzó fájlú dokumentum most már eltávolítható az Összes dokumentum listából, és nem marad benne, akárhányszor erősíti is meg az eltávolítást.
* Megszűnt egy összeomlás, amely a Paperback bezárásakor történt.
* A Paperback bezárásakor az ablak most már azonnal eltűnik, és nem marad a képernyőn, amíg a mentés tart.
* A kevés formázást tartalmazó nagy könyvek most már nagyjából feleannyi idő alatt nyílnak meg.
* A menüből választott üzeneteket, például az „Ehhez a dokumentumhoz nem tartozik hang” üzenetet, a képernyőolvasó most már nem szakítja félbe, mielőtt meghallaná őket.
* Egy dokumentum megnyitása után a Legutóbb bezárt dokumentum megnyitása parancs most már nem marad engedélyezve, ha nincs mit újra megnyitni.
* A Paperback most már nem próbálja újra meg újra megnyitni a legutóbbi dokumentumok listájában szereplő, időközben eltűnt dokumentumokat, és korlátozza, hány legutóbbi dokumentumot tárol.
* A régi INI-beállításfájl most már törlődik, miután a beállítások átkerültek az új formátumba.
* A betűtípus- és a színválasztó párbeszédpanel címe, valamint a vietnami változatban az Exportálás másként menü most már le van fordítva.
* Frissítés után az újraindított ablak most már előtérbe kerül, és nem marad az összes többi ablak mögött az Alt+Tab listában.
* A sortörés most már nagy dokumentumoknál is azonnal érvénybe lép, és nem tölti újra az egész dokumentumot.

#### Navigáció
* Az `Alt+Left` most már oda viszi vissza, ahonnan ugrott, és nem egy régebbi pozícióra.
* A könyvjelzőhangok most már csak akkor szólalnak meg, amikor áthalad egy könyvjelzőn, és nem akkor, amikor arra a sorra lép, amelyben a könyvjelző van.
* A tartalomjegyzék, az elemlista és az Ugrás párbeszédpanelek bezárása után most már közvetlenül arra a sorra kerül, ahová érkezett, és nem kell végighallgatnia, ahogy a képernyőolvasó újra felolvassa az ablakot.
* Az Ugrás sorra, az Ugrás oldalra és az Ugrás adott százalékra most már elutasítja a dokumentumon kívül eső számokat, és nem ugrik szó nélkül máshová.
* Az NVDA most már nem vágja el a bejelentést, ha egy dokumentumnak nincsenek oldalai.
* Ha a tartalomjegyzékben mozgás nélkül nyomja meg az OK gombot, most már a már kijelölt bejegyzésre ugrik.
* A tartalomjegyzék, az elemlista és a könyvjelzők listája most már nem akad és nem fagy le a több ezer bejegyzést tartalmazó könyveknél.
* A felfelé és a lefelé nyíl most már dokumentumonként jegyzi meg az oszlopot, és nem viszi át, amikor lapot vált.

#### Hangoskönyvek
* A hanglejátszás macOS-en most már a `Control+Space` billentyűparancsot használja, mivel a `Command+Space` a Spotlighthoz tartozik.

#### PDF-dokumentumok
* Az Apple Pagesből exportált PDF-ek most már nem egyszerű szövegként jelennek meg, hanem megmaradnak bennük a címsorok és a listák, amelyekkel írták őket.
* A PDF-bekezdések és -címsorok most már nem törnek szét minden sornál, és a szavak belsejébe sem kerülnek szóközök.
* A számozott PDF-címsorok most már nem olvadnak össze egyetlen címsorrá.
* Azok a PDF-ek, amelyeknek a struktúrafája nem vezet szöveghez, most már nem nyílnak meg üresen.
* A nem proporcionális betűtípussal szedett sorokat, például a kódot, a program most már nem vonja össze bekezdésekké.
* A címkézetlen PDF-ekben az élőfejeket és élőlábakat a program most már nem olvassa fel minden oldalon.
* Azok a PDF-ek, amelyek az élőfejeiket és élőlábaikat közönséges szövegként címkézik, most már nem ismétlik meg minden oldalon a címet és az oldalszámot két bekezdés között.
* A PDF-ek most már a valódi címüket mutatják, nem a fájlnevüket.

#### MOBI/AZW3-könyvek
* A nagy MOBI-könyveknél most már nem fogy el a memória, és 20 MB után sem vágódnak le.
* A MOBI- és AZW3-könyvek most már sokkal gyorsabban nyílnak meg.
* A MOBI-könyvek most már nem veszítik el a fejezetlistájukat.
* A MOBI-könyvekben most már nem torzul el a szöveg ott, ahol az egyik rekordból a következőbe lép át.

#### Webes nézet
* A webes nézet most már nem tölti be egyszerre egy hatalmas könyv egészét.
* A webes nézet most már egészben mutatja a dokumentumokat, ha a fő nézet is egészben mutatja őket, nem csak egy szeletüket.

#### Egyéb formátumok
* A windows-1251 kódolású FictionBook (.fb2) könyvek – vagyis a legtöbb – most már megnyílnak, ahelyett hogy egyáltalán nem lehetne beolvasni őket.
* Azok a FictionBook-könyvek, amelyek nem deklarált névteret vagy HTML-entitást használnak, most már megnyílnak, és a program nem utasítja el őket sérültként.
* A régi kódolású könyvek most már sokkal gyorsabban nyílnak meg.
* Egyes kínai szövegfájlok most már nem nyílnak meg olvashatatlan karakterekkel.
* A jelszóval védett OpenDocument-fájlok most már kérik a jelszavukat, és a program nem jelzi őket sérültként.
* A jelszóval védett régi PowerPoint-fájlok most már megnyílnak, és a régi PowerPoint-diák most már nem veszítik el a szövegüket.
* Az `.rtf` kiterjesztéssel mentett egyszerű szöveges fájlok most már szövegként nyílnak meg, és nem jelenik meg hibaüzenet.
* Az RTF-vezérlőszavak most már nem jelennek meg szövegként.

### iOS és Android

Az iOS- és az Android-alkalmazás minden formátumot megnyit, amelyet az asztali változat, és a következőket kínálja:

* Felolvasás választható beszédhanggal, sebességgel és hangmagassággal, beszédsebesség-szabályzóval közvetlenül az olvasósávon, valamint választható szünettel a bekezdések között.
* DAISY-, M4B- és MP3-hangoskönyvek lejátszása, amely a háttérben és a zárolási képernyőn is folytatódik.
* Navigáció címsoronként, oldalanként, hivatkozásonként, táblázatonként, listánként és még sok más módon az olvasósávról, valamint tartalomjegyzék és keresés.
* Elalvási időzítő, szavak száma és dokumentumexportálás, iOS-en pedig kiejtési szótár is. iOS-en az exportálás a megosztási menün keresztül történik, így egy könyv más alkalmazásba vagy a Fájlokba is küldhető, más formátumban vagy pontosan úgy, ahogy van.
* Szövegméret, térköz és nagy kontrasztú szöveg beállítása.
* Az asztali változattal egyező billentyűparancsok.

## 0.9.2-es verzió
* A hangoskönyveknél a képernyőolvasó most már nem olvas fel egy sor szóközt, amikor a szövegmezőre kerül a fókusz.
* A hangoskönyvek most már megnevezik a fájlt, amikor szakaszonként lépked bennük.
* A hangoskönyvek most már a valódi hosszukat jelentik, és nem állítják, hogy minden bennük lévő fájl 24 órás.
* A webes nézet Escape billentyűvel való bezárása most már nem dob fel hibakeresési üzenetet, ha előtte követett benne egy hivatkozást.
* Ha Az összes kijelölése után másol, most már a teljes dokumentum a vágólapra kerül, nem csak az éppen betöltött része.
* A keresés most már közvetlenül a megtalált sorra ugrik, és nem kell végighallgatnia, ahogy a képernyőolvasó újra felolvassa az ablakot, miközben a fókusz visszatér a könyvre.
* Azok az EPUB-ok, amelyekben egy kóbor ZIP64-blokk található, most már megnyílnak, és nem jelenik meg az „Invalid local file header” hiba.
* A hosszú dokumentumok most már nem ugranak vissza az elejükre, miközben a képernyőolvasó folyamatosan olvassa őket.
* A webes nézetben a hivatkozások most már arra a szakaszra visznek, amelyre mutatnak, és nem jelenik meg a „File not found” hiba.
* Az automatikus „Dokumentum újratöltve.” bejelentés most már nem szakítja félbe a képernyőolvasót mondat közben, hanem megvárja, amíg befejezi, amit mondott.
* A Beállítások párbeszédpanel Általános lapján a Tab billentyű most már a képernyőn látható sorrendben halad végig a beállításokon, és a frissítési csatorna közvetlenül a frissítések keresésére vonatkozó beállítás után következik.
* A Windows most már mindig „Paperback” néven jeleníti meg a programot a Társítás menüben, nem a program teljes szlogenjével.
* A Szavak száma és a Dokumentuminformáció most már megmutatja, hány fájlból áll egy hangoskönyv, és összesen milyen hosszú.

## 0.9.1-es verzió
* A könyvjelző- és jegyzethangok most már macOS-en is megszólalnak.
* A DAISY-könyvek most már macOS-en is lejátsszák a hangjukat, és nem csak csendben megnyílnak és követik az idővonalukat.
* Az RTF-dokumentumokból most már nem tűnnek el a tipográfiai idézőjelek, a gondolatjelek és a hasonló karakterek, amelyek eltűnésükkel összefuttatták a környező szavakat.
* Az RTF-képek nyers adatai most már nem szivárognak át olvashatatlan szövegként a dokumentumba.
* A Legutóbbi dokumentumok almenü most már nem őrzi az elavult bejegyzéseket addig, amíg valami más újra fel nem építi.
* A gyorsbillentyűk visszakerültek minden fordításba, így az orosz menük is újra elérhetők a billentyűzetről.
* A nagy CHM-dokumentumok most már akár hétszer gyorsabban nyílnak meg.
* A megnyitott dokumentumokat a program most már regisztrálja a Windowsban, így megjelennek a tálca gyorslistájában és a Start menü legutóbbi elemei között.
* Az Options új neve Settings (magyarul mindkettő Beállítások), így egyezik a mobilalkalmazásokkal, macOS-en pedig a platform szokásaival.
* A Paperback most már megjegyzi az ablak helyét, méretét és teljes méretű állapotát két futtatás között.
* A többes számú alakok most már lefordíthatók, így a dolgokat megszámláló üzenetek helyesen hangzanak azokon a nyelveken is, amelyekben egynél több alak szükséges.
* Ha egy DAISY-könyv ncc.html fájlját választja ki, most már a teljes hangoskönyv nyílik meg, nem csak a szövege.
* A Billentyűparancsok testreszabása párbeszédpanel műveletnevei most már lefordíthatók.
* Az ablak címsorában most már a dokumentum címe áll elöl, így a megnyitott könyvek a tálcán és az Alt+Tab listában is megkülönböztethetők.
* A frissítési párbeszédpanel most már le van fordítva.

## 0.9.0-s verzió

### Újdonságok

#### Általános
* Egy pb nevű parancssori eszköz, amellyel a Paperback által támogatott bármely formátum gyorsan HTML-, Markdown- vagy egyszerű szöveges formátumba alakítható.
* Beállítás a más programok által a lemezen módosított dokumentumok újratöltéséhez.
* Forrás megtekintése parancs, amellyel a dokumentum forrása új lapon nyitható meg; ez például Markdown szerkesztésekor hasznos.
* A dokumentum szövege most már részletekben töltődik be, így a több tízmillió szavas könyvek is mindössze néhány másodperc alatt betölthetők. Ha ezzel kapcsolatban bármilyen furcsaságot tapasztal, kérjük, jelezze.

#### Platformtámogatás
* ARM64-es Windows-támogatás!
* Natív macOS-támogatás!
* Teljes képernyős mód.

#### Összes dokumentum párbeszédpanel
* Fájl keresése gomb, amellyel megkeresheti azokat a hiányzó könyveket, amelyeknek csak az elérési útja változott meg.
* Állapotszűrő és állapotsor, így a dokumentumokat állapot szerint szűrheti, és láthatja, hány dokumentum látható és hány van kijelölve.
* A `Ctrl+Shift+A` billentyűparancs az összes dokumentum kijelölésének megszüntetéséhez.

#### Beállítások és olvashatóság
* Olvashatóság lap a következő beállításokkal:
    * Sortörés (az Általános lapról áthelyezve);
    * Táblázatok megjelenítése a szövegben (új ebben a kiadásban, lásd lent);
    * Betűtípus;
    * Háttérszín;
    * Sorköz;
    * Bekezdésköz;
    * Betűköz;
    * Szöveg igazítása.
* Sortörés menüelem és hozzá tartozó billentyűparancs.
* Beállítás annak megadására, hogyan jelenjenek meg a táblázatok; emellett a táblázatok megjelenítése egységes lett minden dokumentumtípusban.

#### Navigáció
* Tárolónkénti navigáció.
* Beállítás, amellyel a kurzor a sorok közötti navigáláskor automatikusan a sor elejére kerül, a képernyőolvasók böngészési módjához hasonlóan.
* Az egyenlőségjel billentyűparancs, amely bejelenti, hány százaléknál tart a dokumentumban.

#### Könyvjelzők
* Ideiglenes könyvjelzők: dokumentumonként egy lehet, és megmaradnak. A perjellel állíthat be egyet, a fordított perjellel ugorhat rá.

#### Szavak száma
* Becsült olvasási idő a Szavak száma párbeszédpanelen, valamint az olvasási sebesség beállításának lehetősége, hogy ez az adat valóban hasznos legyen.
* Ha a Szavak száma párbeszédpanel megnyitásakor van kijelölés, most már az is megjelenik, hány szót jelölt ki.

#### Billentyűparancsok
* Az alkalmazás minden billentyűparancsa testreszabható egy egyszerű párbeszédpanelen.
* Beállítható billentyűparancs a Paperback visszaállításához a rendszertálcáról.

#### Nyelvek
* Holland, finn és lengyel.

#### Exportálás
* Az exportálás menüelem kibővült: az egyszerű szöveg mellett most már HTML-ként és Markdownként is exportálhat.

#### Frissítő
* Mégse gomb a frissítés folyamatát mutató párbeszédpanelen.
* A frissítő most már ellenőrzi, hogy a letöltött fájlt nem módosították-e illetéktelenül.

#### Webes nézet
* A webes nézet most már az aktuális olvasási pozíciónál nyílik meg.

#### DAISY-könyvek
* A DAISY 2.0 formátumú könyvek támogatása.
* A DAISY 2.02 formátumú hanganyagok lejátszásának támogatása.

#### Hangoskönyvek
* Hangoskönyvek lejátszása; jelenleg a DAISY-hanganyagok (a hangot és szöveget is tartalmazó DAISY-könyveket is beleértve) és a hangfájlokat tartalmazó ZIP-archívumok támogatottak.
* Billentyűparancsok és menüelemek az audionarráció lejátszásához és szüneteltetéséhez, előre- és visszatekeréséhez, valamint a léptetési időegység módosításához.
* Beállítások a kurzor hanglejátszással való szinkronizálásához, a léptetési időegység megadásához, valamint annak kiválasztásához, hogy a fejezet végén túltekerve a lejátszás a következő fejezettel folytatódjon-e.

#### CHM-dokumentumok
* A listák, a listaelemek, az ábrák és a képek támogatása.

#### PowerPoint
* A PowerPoint-dokumentumok most már támogatják a táblázatokat.

### Javítások

#### Általános
* A régi CJK-kódolású (például GBK, Big5 és Shift_JIS kódolású) dokumentumok most már helyesen jelennek meg, nem pedig értelmetlen karakterhalmazként (mojibake).
* A „Legutóbb bezárt dokumentum megnyitása” most már nem próbálja újra megnyitni a mellékelt kézikönyvet.
* A Paperback újraindítása után most már helyesen kap fókuszt a kijelölt lap.
* Javult a Windows hálózati meghajtóin lévő fájlok kezelése: a fájl mappában való megjelenítése most már helyesen kijelöli a fájlt a hálózati tárhelyen, és az elérési utakban sincsenek többé furcsa karakterek.
* A program most már nem tölti be kényszerítve a .paperback fájlokat a dokumentumok visszaállításakor; ehelyett megerősítést kér, ha talál egyet.
* A tartalmazó mappa megnyitása most már kijelöli az adott fájlt a Fájlkezelőben.
* A kézikönyv megnyitása most már figyelembe veszi a kiválasztott nyelvet.
* A Paperback felülete most már helyesen méreteződik a nagy DPI-értékű kijelzőkön.
* A menü most már helyesen frissül, és a fókusz a szövegmezőre kerül, amikor a súgót a Paperbackben nyitja meg.
* Windowson a folyamatok közötti kommunikáció (IPC) sokkal biztonságosabb módszerre váltott.
* Lapváltáskor a program most már felolvassa az aktív dokumentum címét.
* Kisebb a memóriahasználat nagy dokumentumoknál, mert a belső, karakterenkénti indextáblák mérete a felére csökkent.

#### Összes dokumentum párbeszédpanel
* Az Escape billentyű most már bezárja a Dokumentuminformáció és az Összes dokumentum párbeszédpanelt.
* Az ablak címsora most már frissül, ha az Összes dokumentum párbeszédpanelről zár be egy dokumentumot.
* A Readme.html most már nem kerül fel az összes dokumentum listájára, ha a Shift+F1 billentyűparanccsal nyitja meg.
* Ha a legutóbbi dokumentumok párbeszédpanelén eltávolít egy dokumentumot, most már a hozzá tartozó lap is bezárul.
* A keresési szűrő most már megmarad egy dokumentum eltávolítása után.

#### Navigáció
* Az oldalankénti navigáció most már bizonyos helyzetekben sem jelent be hibás sorszöveget.
* Az Ugrás sorra, az Ugrás oldalra és az Ugrás adott százalékra most már nagy dokumentumokban sem teszi rossz helyre a kurzort.
* A Keresés és a Következő keresése most már nagy dokumentumokban is figyelembe veszi a betöltött dokumentumablakot.

#### Könyvjelzők
* A könyvjelző- és jegyzethangok most már kizárólag akkor szólalnak meg, ha olyan szóra navigál, amelyhez könyvjelző vagy jegyzet tartozik.

#### Olvashatóság
* A sortörés bekapcsolása most már nem dobja vissza a dokumentum elejére.

#### Webes nézet
* A webes nézet párbeszédpanele most már átméretezhető, és nem nagyon kicsi méretben jelenik meg.
* A képek most már helyesen jelennek meg a beágyazott webes nézetben.

#### Frissítő
* A frissítő most már helyesen jeleníti meg a kiadási megjegyzésekben a Markdown kódcímkéinek tartalmát.

#### DAISY-könyvek
* A DAISY-könyvek most már nem jelenítenek meg hibás adatokat az állapotsorban.
* A hamis kódolási deklarációt tartalmazó DAISY-könyvek most már betölthetők.

#### RTF-dokumentumok
* A nem latin betűs karaktereket tartalmazó RTF-dokumentumok most már helyesen dolgozhatók fel.
* Az RTF `\pict` csoportjai: a beágyazott képadatok most már nem szivárognak át a dokumentum szövegébe.

#### Mobi/AZW3-könyvek
* A Mobi-könyvekben a filepos horgonyok most már nem vágják ketté a HTML-címkéket, és nem kerül szemét a könyv szövegébe.
* A régi Mobi-könyvekben lévő hivatkozások most már működnek.
* Jelentősen javult az AZW3-könyvek feldolgozása.

#### Word-dokumentumok
* A területi beállításoktól függő stílusnevekkel készült Word-dokumentumok címsorai most már helyesen jelennek meg.

#### HTML/XHTML-dokumentumok
* A dl, dt és dd elemek most már sortörést eredményeznek az XHTML-dokumentumokban.

#### PDF-dokumentumok
* A hibásan címkézett PDF-eknél a Paperback most már egyszerű szöveg kinyerésére vált.
* A címükben vagy a könyvjelzőikben vezérlőkaraktereket tartalmazó PDF-dokumentumok most már nem okozzák a Paperback összeomlását megnyitáskor.

## 0.8.5-ös verzió
* Az EPUB-könyvek oldalainak támogatása.
* A titkosított Microsoft Office-dokumentumok támogatása. Jelenleg a régi Word, az új Word és az új PowerPoint formátum támogatott, a régi PowerPoint támogatása a jövőben várható.
* A régi Microsoft Word-dokumentumok támogatása!
* A régi PowerPoint-bemutatók támogatása!
* A MOBI- és AZW3-könyvek támogatása!
* A címkézett PDF-fájlok támogatása!
* Új billentyűparancs: ctrl+q az alkalmazásból való kilépéshez.
* A Bookshare-ről letöltött, ZIP-be tömörített könyvek támogatása (DAISY és Word formátumban is)!
* A beágyazott képek helyettesítő szövege most már helyesen jelenik meg.
* A CHM-dokumentumok most már helyesen támogatják a belső hivatkozásokkal való navigációt.
* Az ugrás oldalra most már nem téved egy oldalt.
* Az Escape billentyű most már bezárja a Megnyitás másként párbeszédpanelt (ez akkor jelenik meg, ha a Paperback nem ismeri fel a fájl formátumát).
* Az olvasó helyi menüje most már megjelenik jobb kattintásra és a helyimenü-billentyűre is.
* Ha a parancssorból nyit meg dokumentumokat, most már nem a rossz dokumentum kap fókuszt.
* A csak képeket tartalmazó PDF-eket a program ismét felismeri, és figyelmeztet rájuk.
* A képek és az ábrák között most már a g/shift+g, illetve az f/shift+f billentyűvel navigálhat.
* A Paperback most már követi az alkalmazások sötét módjára vonatkozó beállítást.
* A DAISY XML támogatása megszűnt, mivel már nincs rá szükség.
* A tartalomjegyzék fanézetében ismét a Win32 natív, első betű szerinti navigációja működik.
* A betöltési hibát jelző párbeszédpanel most már részletesebb hibaüzeneteket jelenít meg.
* A webes nézet most már sokkal gyorsabban és gördülékenyebben nyílik meg.

## 0.8.2-es verzió
* Az RTF-dokumentumok oldalainak támogatása!
* Megszűnt az a hiba, amely miatt a külső hivatkozásokat tartalmazó EPUB-ok webes nézetének megnyitásakor ezek a hivatkozások automatikusan aktiválódtak.
* Megszűnt az a hiba, amely miatt az RTF-elemző ritkán nem tett szóközt a szavak közé.
* Egyes PDF-dokumentumokban a bekezdések most már nem esnek szét több rövid sorra.
* A PDF-dokumentumok most már alapszintű hivatkozás- és címsornavigációt támogatnak!
* Az RTF-tabulátorok és -soremelések most már pontosan úgy jelennek meg, ahogy a dokumentumban.
* A PDF-ek feldolgozása visszakerült a jól bevált pdfium könyvtárra, így a PDF-ek megjelenítése ismét sokkal megbízhatóbb.

## 0.8.1-es verzió
* Új billentyűparancs: Ctrl+Shift+T a legutóbb bezárt dokumentum ismételt megnyitásához.
* Az Összes dokumentum párbeszédpanelen most már több dokumentum is kijelölhető és egyszerre megnyitható.
* Néhány hiba javítása az RTF-elemzőben.
* A nem ASCII karaktereket (például a bosnyák š, č, ć, ž betűket) tartalmazó elérési utak most már nem sérülnek meg, ha a fájlt egy második Paperback-példányon keresztül nyitja meg.
* A PDF-szöveg most már nem rossz sorrendben olvasódik fel, és a nagybetűs szavak körüli térközök is helyesek.
* Megszűnt a nagy fájlok lassú betöltése.
* A megerősítést kérő párbeszédpanelekben az Igen és a Nem gomb most már le van fordítva.

## 0.8.0-s verzió
* Japán, egyszerűsített kínai és vietnami fordítás!
* Automatikus frissítő, amely most már lecseréli a telepített Paperback-verziót, és nem csak letölti az újat!
* Választható hangjelzés könyvjelzőhöz vagy jegyzethez érve – a hangok Andre Louis munkái, köszönjük!
* Az RTF-dokumentumok támogatása!
* A DAISY XML dokumentumok támogatása.
* A Flat OpenDocument-szövegfájlok támogatása!
* A Flat OpenDocument-bemutatók támogatása!
* Az elválasztók támogatása az s és a shift+s billentyűvel.
* Minden 300 karakternél nagyobb elmozdulás most már automatikusan bekerül a navigációs előzményekbe.
* Megszűnt a Paperback ablakának rendszertálcáról való visszaállításával kapcsolatos hiba.
* A Markdown-dokumentumok a webes nézetben most már nem nyers szövegként, hanem HTML-ként jelennek meg.
* A Markdown-fájlokban a táblázatok most már helyesen jelennek meg.
* A csak képeket tartalmazó PDF-ek most már figyelmeztetnek, ha megpróbál betölteni egyet.
* A verzióinformációk most már megfelelően be vannak ágyazva a Paperback programfájljába.
* A Beállítások párbeszédpanel a könnyebb használat és navigáció érdekében lapokra tagolódik.
* A PDF-ek feldolgozása a Hayro könyvtárra váltott, ami nagyobb megbízhatóságot, gyorsaságot és kevesebb DLL-t jelent.
* Az egész alkalmazás újra lett írva Rustban. Az új kódbázis biztonságosabb, gyorsabban tölti be a dokumentumokat, és könnyebb karbantartani és bővíteni.
* A szövegmező helyi menüje most már az olvasóra jellemző műveleteket tartalmazza az olyan általános elemek helyett, mint a kivágás és a beillesztés.

## 0.7.0-s verzió
* A HTML- és XHTML-alapú dokumentumok táblázatainak támogatása! A táblázatok között a T és a Shift+T billentyűvel navigálhat, az Enter billentyűvel pedig webes nézetben tekinthet meg egyet.
* Alapszintű webes megjelenítés! A Ctrl+Shift+V billentyűparanccsal a dokumentum aktuális szakaszát webalapú megjelenítőben nyithatja meg; ez az összetett formázású tartalmakhoz vagy a kódmintákhoz hasznos.
* Orosz fordítás – köszönjük, Ruslan Gulmagomedov!
* Összes eltávolítása gomb az Összes dokumentum párbeszédpanelen.
* Ha új verzió érhető el, a frissítéskereső most már megjeleníti a kiadási megjegyzéseket.
* Megszűnt az ablak rendszertálcáról való visszaállításával kapcsolatos hiba.
* A megerősítést kérő párbeszédpanelek Igen és Nem gombjának fordítása most már helyes.
* A beállítások most már rendszergazdaként futtatva is betöltődnek.
* Javult a megjegyzések kezelése az XML- és HTML-dokumentumokban.
* Javult a tartalomjegyzék feldolgozása az EPUB 2-könyvekben.
* A tartalomjegyzékben most már működik a következő, azonos betűvel kezdődő elemre ugrás.
* A keresési párbeszédpanel most már megfelelően eltűnik, ha az előző/következő gombot használja.
* Az EPUB-tartalomjegyzékek most már nem visznek alkalmanként rossz elemre.
* Megszűnt több, a szóközök kezelésével kapcsolatos hiba az XML- és HTML-dokumentumokban, valamint a pre címkékben.
* Megszűnt egy eggyel való elcsúszási (off-by-one) hiba a hivatkozásonkénti navigációban.
* Egyes könyvek sorainak végéről most már eltűnnek a fölösleges szóközök.
* Különféle elemzőhibák javítása.
* A könyvjelzőkkel kapcsolatos menüelemek és az elemlista most már megfelelően le vannak tiltva, ha nincs megnyitott dokumentum.
* Javult a listák kezelése több dokumentumformátumban.
* Javult a fordítási munkafolyamat a közreműködők számára.
* Számos belső átalakítás: az alkalmazás üzleti logikájának nagy része C++-ból Rustba került a jobb teljesítmény és karbantarthatóság érdekében.

## 0.6.1-es verzió
* A jelszóval védett PDF-ek támogatása!
* Nagyon egyszerű ugrás az előző/következő pozícióra. Ha egy belső hivatkozáson megnyomja az Enter billentyűt, és ez elmozdítja a kurzort, a program megjegyzi a pozíciót, és az alt+balra/jobbra nyíllal odaléphet.
* Elemlista! Jelenleg csak a dokumentum összes címsorának fáját vagy a hivatkozások listáját mutatja, de a jövőben bővül.
* Beállítás, amellyel a Paperback alapértelmezés szerint teljes méretű ablakban indul.
* Egyes EPUB-dokumentumokban most már helyesen működnek a hivatkozások.
* A relatív elérési utakat tartalmazó EPUB-tartalomjegyzékek most már helyesen dolgozhatók fel.
* Egyes EPUB-dokumentumok most már megjelenítik a címüket és a szerzőjüket.
* Egyes EPUB-fejezetek címe most már helyesen jelenik meg a tartalomjegyzékben.
* A tartalomjegyzék párbeszédpanel OK és Mégse gombja most már a szóköz billentyűvel is aktiválható.
* Javult a címsorok kezelése a Word-dokumentumokban.
* Ha a legutóbbi dokumentumok listája üres, a párbeszédpanel megnyitásakor most már hangos visszajelzést kap.

## 0.6.0-s verzió
* Új beállítás a Beállítások párbeszédpanelen, amely sokkal tömörebb formában jeleníti meg az Ugrás menüt; alapértelmezés szerint be van jelölve.
* Beállítás, amellyel a szerkezeti elemek közötti navigáció körkörössé tehető.
* Új elem az Eszközök menüben, amellyel megnyitható az éppen fókuszban lévő dokumentumot tartalmazó mappa.
* Egészen egyszerű, de nagyon hatékony frissítési rendszer.
* Alapszintű elalvási időzítő, amely a Ctrl+Shift+S billentyűparanccsal érhető el.
* Az FB2 formátumú e-könyvek feldolgozásának támogatása!
* Az OpenDocument-bemutatók feldolgozásának támogatása!
* Az OpenDocument-szövegfájlok feldolgozásának támogatása!
* A könyvjelzők most már egy teljes sort vagy csak egy megadott szövegrészt is megjelölhetnek. Ha a könyvjelző elhelyezésekor nincs kijelölés, a működés a 0.6 előttivel egyezik, és a teljes sort jelöli meg. Ha viszont kijelöl egy szövegrészt, csak az kerül a könyvjelzőbe.
* A könyvjelzőkhöz most már szöveges jegyzetek is csatolhatók! A jegyzetet tartalmazó könyvjelzők között az N és a Shift+N billentyűvel navigálhat, vagy külön billentyűparancsokkal megnyithatja a könyvjelzők párbeszédpanelt úgy, hogy az összes könyvjelző, csak a jegyzetek vagy csak a jegyzet nélküli könyvjelzők jelenjenek meg.
* A könyvjelzők párbeszédpanelen a könyvjelzők előtt most már nem áll a zavaró „könyvjelző x” előtag.
* Az XML-nek álcázott HTML-tartalmat tartalmazó EPUB-könyveket a program most már helyesen kezeli.
* A nagy Markdown-dokumentumok most már betölthetők.
* A tartalomjegyzék fanézetében a szóköz most már nem aktiválja az OK gombot.
* Javult a pre címkék elején lévő szóközök kezelése a HTML- és XHTML-dokumentumokban.
* A szövegmező most már mindig visszakapja a fókuszt, amikor visszatér a Paperback ablakába.
* Az ugrás adott százalékra párbeszédpanel szövegmezője most már frissíti a csúszka értékét.
* A Markdown-dokumentumokban az egyéni HTML-azonosítók most már helyesen jelennek meg.
* A Markdown kódblokkjaiban lévő HTML most már helyesen jelenik meg.
* Ha egy már futó Paperback-példány mellett parancssori paraméterrel tölt be egy könyvet, most már akkor sem kap hibaüzenetet, ha a dokumentum betöltése 5 másodpercnél tovább tart.
* Ha a Paperbacket rendszergazdaként futtatja, a beállítások most már helyesen töltődnek be és mentődnek.
* Most már közvetlenül a könyvjelzők párbeszédpanelről is törölhet könyvjelzőt.
* Most már exportálhatja és importálhatja egy adott dokumentum könyvjelzőit és olvasási pozícióját. A létrehozott fájl neve a dokumentum fájlnevével egyezik, .paperback kiterjesztéssel. Ha betöltéskor ilyen fájl található a dokumentummal azonos mappában, a program automatikusan betölti. Ellenkező esetben az Eszközök menü egyik elemével kézzel importálhatja.
* A dokumentumokon belüli hivatkozások most már teljes körűen támogatottak! A k és a shift+k billentyűvel előre és hátra léphet közöttük, az Enter billentyűvel pedig megnyithat vagy aktiválhat egyet.
* Számos belső átalakítás, amely gyorsabbá tette az alkalmazást, és kisebbé a programfájlt.
* A Markdown-tartalmat a program most már a megjelenítés előtt CommonMark-kompatibilissé alakítja.
* A listák és a listaelemek közötti navigáció most már teljes körűen támogatott! Az L és a Shift+L billentyűvel a listák, az I és a Shift+I billentyűvel a listaelemek között léphet.
* A dokumentumokat most már a numerikus billentyűzet Delete billentyűjével is eltávolíthatja a lapsávról, nem csak a normál Delete billentyűvel.
* A Paperback most már a rendszertálcára is kicsinyíthető! Ez a beállítás alapértelmezés szerint ki van kapcsolva; ha bekapcsolja, a rendszermenü Kis méret parancsa a rendszertálcára helyezi a Paperbacket, ahonnan a megjelenő ikonra kattintva állíthatja vissza.
* A Paperback most már teljesen lefordítható! A támogatott nyelvek listája egyelőre elég rövid, de folyamatosan bővül!
* A Paperbacknek most már hivatalos webhelye van: [paperback.dev](https://paperback.dev)!
* A PPTX-dokumentumok most már egyszerű tartalomjegyzéket jelenítenek meg, amely az összes diát tartalmazza.
* A dokumentuminformációs párbeszédpanel most már a megnyitott dokumentum teljes elérési útját is megmutatja.
* A telepítő most már felajánlja, hogy a telepítés után megnyitja a kézikönyvet a böngészőben.
* A legutóbbi dokumentumok listája jelentősen bővült! Ahelyett, hogy csak az utolsó 10 megnyitott dokumentumot mutatná, most már testreszabható számú dokumentumot jelenít meg, a valaha megnyitott többi dokumentum pedig egy kis párbeszédpanelen érhető el.
* Különféle kisebb fejlesztések az összes elemzőben, többek között üres sor a PPTX-bemutatók diái között, a Word-dokumentumok bekezdésein belüli sortörések helyes kezelése, valamint felsorolásjelek a listaelemek előtt.

## 0.5.0-s verzió
* A Microsoft Word-dokumentumok támogatása!
* A PowerPoint-bemutatók támogatása!
* Bizonyos menüelemek most már le vannak tiltva, ha nincs megnyitott dokumentum.
* Az ugrás adott százalékra csúszka iránya most már helyes.
* Az URL-kódolású elérési utakat vagy töredékazonosítókat tartalmazó EPUB-könyvekben most már helyes a tartalomjegyzék.
* Az XHTML-címsorokból most már nem tűnnek el furcsa módon a szóközök.
* Javult a beágyazott pre címkéken belüli szóközök kezelése a HTML-dokumentumokban.
* A HTML- és Markdown-dokumentumok most már támogatják a tartalomjegyzéket! HTML- vagy Markdown-dokumentum betöltésekor a Paperback a dokumentum címsorainak szerkezetéből saját tartalomjegyzéket állít össze, és ezt mutatja meg a ctrl+t párbeszédpanelen.
* A HTML-dokumentumok címe most már a title címkében megadott cím, ha van ilyen. Ellenkező esetben továbbra is a kiterjesztés nélküli fájlnév.
* A beszéd továbbítása a UniversalSpeech helyett most már élő régión keresztül történik. Így a program mellett már nem kell képernyőolvasó-DLL-eket szállítani, és több képernyőolvasó is támogatott, például a Microsoft Narrátor.
* A program másik ZIP-könyvtárra váltott, így az EPUB-könyvek szélesebb köre nyitható meg.
* Teljesen megújult az a párbeszédpanel, amely megkérdezi, hogy egyszerű szövegként szeretné-e megnyitni a dokumentumot: most már egyszerű szövegként, HTML-ként vagy Markdownként is megnyithatja.
* Az ugrás adott százalékra párbeszédpanelen most már szövegmező is van, amelyben kézzel adhatja meg, melyik százalékra szeretne ugrani.
* A HTML-elemző most már listaelemként ismeri fel a dd, dt és dl elemeket.
* Az EPUB-könyvek tartalomjegyzéke ismét pontosan megmarad.
* Az üres sorok eltávolításakor a program most már a Unicode nem törő szóközt is figyelembe veszi.
* Most már nem kell minden betöltéskor megadnia, hogyan szeretne megnyitni egy fel nem ismert fájlt, csak az első alkalommal.

## 0.4.1-es verzió
* A telepítő most már felajánlja, hogy ikont helyezzen el a Start menüben.
* A tartalomjegyzék néhány esetben átláthatóbb lett: ha például egy szülő- és egy gyermekelem ugyanazon a helyen ugyanazzal a szöveggel szerepel, most már csak a szülőelem jelenik meg.
* Egyes CHM-dokumentumokban most már helyes a tartalomjegyzék.
* Az abszolút elérési utakat tartalmazó EPUB 3-könyvekben most már helyes a tartalomjegyzék.
* A CHM-dokumentumok most már a metaadatfájlban megadott címüket jelenítik meg.

## 0.4.0-s verzió
* A CHM-fájlok támogatása!
* Könyvjelzők! Tetszőleges számú dokumentumban tetszőleges számú könyvjelzőt helyezhet el. A b és a shift+b billentyűvel előre és hátra ugorhat közöttük, a control+shift+b billentyűparanccsal beállíthat egyet, a control+b billentyűparanccsal pedig megnyithat egy párbeszédpanelt, amelyben egy adott könyvjelzőre ugorhat.
* A hordozható ZIP-fájl mellett most már telepítő is van! A telepítő a Program Files mappába telepíti a Paperbacket, és automatikusan beállítja a fájltársításokat.
* A BOM-ot tartalmazó szövegfájlok most már helyesen dekódolódnak, és a BOM sem jelenik meg a szöveg elején.
* Sokkal több információ az állapotsorban: most már az aktuális sort, karaktert és olvasási százalékot is mutatja.
* A HTML-megjegyzések, valamint a script és style címkék tartalma most már nem jelenik meg a szövegben.
* Ha a parancssorban relatív elérési utat ad meg a Paperbacknek, most már helyesen oldja fel.
* A százalékos mozgást most már egy saját, csúszkás párbeszédpanel kezeli, amely a control+shift+g billentyűparanccsal érhető el.
* Az ismeretlen című vagy szerzőjű dokumentumoknak most már mindig van alapértelmezett címük és szerzőjük.
* A pozíciómentés logikája most már sokkal okosabb, és csak akkor ír a lemezre, ha feltétlenül szükséges.
* A Paperback bezárásakor fókuszban lévő dokumentumot a program most már az újraindítás után is megjegyzi.
* Az ugrás sorra és az ugrás oldalra párbeszédpanel most már szigorúbban ellenőrzi a beírt értékeket.
* A jegyzékükben relatív elérési utakat tartalmazó EPUB 3-könyvekben most már helyesen működik a tartalomjegyzékkel való navigáció.

## 0.3.0-s verzió
* Az URL-kódolású jegyzéket tartalmazó EPUB-könyvekben most már helyes a tartalomjegyzék.
* A többbájtos Unicode-karaktereket tartalmazó HTML-dokumentumokban most már helyesen működik a címsoronkénti navigáció.
* Megszűnt a hosszú című dokumentumoknál a wxWidgets egy regressziója miatt jelentkező magas processzorhasználat.
* Az UTF-8 kódolású szövegfájlok most már helyesen töltődnek be.
* Az EPUB-könyvekben a beágyazott tartalomjegyzék-elemek most már nem rossz helyre teszik a kurzort.
* Megszűnt egy összeomlás, amely bizonyos esetekben az alkalmazásból való kilépéskor történt.
* Jelölőnégyzet a Beállítások párbeszédpanelen a sortörés be- és kikapcsolásához!
* Most már adományozhat a Paperback fejlesztésére: a Súgó menü új Adományozás elemével vagy a GitHub-tárház főoldalának alján található „Sponsor this project” hivatkozással.
* A Markdown-dokumentumoknak most már mindig van címük, és a Paperback gyakorlatilag bármilyen Markdown-fájlt be tud tölteni.
* A PDF-dokumentumoknak most már akkor is mindig van címük, ha hiányoznak a metaadatok.
* A Paperback a Chromiumban használt PDF-könyvtárra váltott, így a PDF-ek feldolgozása mindenhol sokkal megbízhatóbb.
* A Paperbackből most már egyszerre csak egy példány futhat. Ha a paperback.exe fájlt egy fájlnévvel futtatja, miközben a program már fut, a dokumentum a már futó példányban nyílik meg.
* A lapsávon most már a Delete billentyűvel bezárhat egy dokumentumot.

## 0.2.1-es verzió
* Az ugrás oldalra párbeszédpanel oldalcímkéje most már az oldalak teljes számát is mutatja.
* A Tab billentyűvel most már a dokumentum tartalmából a megnyitott dokumentumok listájára léphet.
* A címsoronkénti navigáció billentyűi most már nem nyitnak meg legutóbbi dokumentumokat, ha elég sok van belőlük.
* A Paperback most már eltávolítja a fölösleges feltételes elválasztójeleket a szövegből.
* A címsoronkénti navigáció most már nem teszi néha rossz karakterre a kurzort.

## 0.2.0-s verzió
* A Markdown-dokumentumok támogatása!
* A PDF-dokumentumok támogatása, az oldalak közötti navigációval együtt!
* Billentyűparancsok a HTML-tartalmak címsorai közötti navigáláshoz, az EPUB-könyveket és a Markdown-dokumentumokat is beleértve. Ezek a billentyűparancsok a képernyőolvasókéhoz hasonlóan működnek.
* Az URL-kódolású fájlneveket tartalmazó jegyzékű EPUB-ok most már betölthetők.
* A beágyazott XHTML-t tartalmazó EPUB 3-könyvek most már betölthetők.
* Ha a dokumentum nem támogatja a tartalomjegyzéket vagy a szakaszokat, a program most már egy kimondott üzenettel jelzi ezt, ahelyett hogy letiltaná a menüelemeket.
* Legutóbbi dokumentumok menü! Jelenleg az utolsó 10 megnyitott dokumentumot tárolja, és bármelyiket megnyithatja olvasásra az Enter billentyűvel.
* Teljesen újraírt Keresés párbeszédpanel: sokkal egyszerűbben használható, megjegyzi az utolsó 25 keresést, és támogatja a reguláris kifejezéseket!
* A korábban megnyitott dokumentumokat a program most már az újraindítások között is megjegyzi. Ez az Eszközök menü új Beállítások elemével módosítható.
* Új billentyűparancs: shift+f1 a kézikönyv közvetlenül a Paperbackben való megnyitásához.

## 0.1.0-s verzió
* Első kiadás.
