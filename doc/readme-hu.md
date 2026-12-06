<!-- machine-translated from doc/readme.md (source-hash: 74d44d032d9f4d40; sections: 64167837,db723a70,df2f4c18,8f689600,1387e8b7,bc0095e6,6d7bca65,6b2a4712,9cb7f76f,14372c8c,d3762a01,e9860ee8,d248efd4); please review and edit as needed -->

# A Paperback alkalmazás – 1.1-es verzió

## Bevezetés

A Paperback egy könnyű, gyors és akadálymentes olvasó e-könyvekhez, dokumentumokhoz és hangoskönyvekhez, mindenkinek, a szokásos olvasóktól a nagy terheléssel dolgozó felhasználókig. Képernyőolvasóhoz való hozzáférésre, nagy sebességre és bloatware-mentes élményre lett tervezve.

## Rendszerkövetelmények

A Paperback a Windows 10/11, az ARM macOS összes modern verziójában, Linuxon, iOS 17 és újabb verziókon, valamint Android 7 és újabb verziókon fut. Az iOS és Android alkalmazások az App Store-ban és a Google Play-ban érhetők el.

## Funkciók

* Teljesen önálló, nem szükséges szoftvert telepíteni a számítógépre az olvasás megkezdéséhez.
* Rendkívül gyors, még régi hardveren is.
* Egyszerű, lapokra osztott felület, amely lehetővé teszi, hogy tetszőleges számú dokumentumot nyisson meg egymás mellett.
* Minden megnyitott dokumentumban megjegyzi az olvasási pozícióját.
* Lehetőség van arra, hogy megjegyezze, mely dokumentumok voltak nyitva a program bezárásakor, és azokat helyreállítja a következő indításnál.
* Navigációs funkciót tartalmaz, amely hasonló a képernyőolvasók webböngészési módjához, így gyorsan és könnyen navigálhat a dokumentumok között.
* Robusztus keresési dialógust tartalmaz, olyan funkciókkal, mint az előzmények és a reguláris kifejezések támogatása.
* Teljesen hordozható módban futtatható, vagy telepíthető fájltársításokkal automatikusan beállítva.
* Rendkívül sok gyakori fájlformátumot támogat.
* Hangoskönyveket játszik le, állítható sebességgel és olyan könyvjelzőkkel, amelyek megjegyzik az időpontot.
* Beszkennelt PDF-oldalakat olvas fel a Windowsban és macOS-ben beépített szövegfelismeréssel, vagy a Linuxon a Tesseracttel.
* Papírdokumentumokat pásztázzon be egy lapos vagy dokumentumtáp-szkennerből, minden lépést felolvas, és szövegfelismeréssel olvassa fel azokat.
* Könyvjelzők és jegyzeteket, így megjelölheti helyét és később visszatérhet hozzá.
* Minden billentyűparancs módosítható.
* Közvetlenül http és https hivatkozásokból nyit meg dokumentumokat, és újra letölti azokat, ha újra megnyitja őket, vagy az `F5` gombot lenyomja, megtartva az olvasási pozícióját és könyvjelzőit. A korábban megnyitott dokumentumok helyreállításakor a 2 MB vagy kisebb hivatkozásokból származó dokumentumokat ismét letölti.
* A `pb` parancssor-eszközzel jár, amely bármely támogatott dokumentumot HTML-ként, Markdownként vagy egyszerű szövegként konvertál. Tetszőleges számú dokumentumot fogad, önmagában bővíti a `*.pdf` és hasonlókat, így ugyanaz a parancssor működik Windowson, és egy dokumentumonként egy fájlt írhat egy mappába, több dokumentumot egyszerre konvertálhat (`--jobs` beállítja, hányat). A `--files-from` opcióval dokumentumok listáját olvashatja be egy fájlból vagy a szabványos bemenetről, és dokumentumokat közvetlenül http és https hivatkozásokból konvertálhat.
* A Scribe for Documents szolgáltatás segítségével konvertál dokumentumokat (a Pneuma Solutions kisegítő lehetőségeket nyújtó szolgáltatása) Windowson és macOS-en, és az érkezéskor olvassa fel az eredményt.

## Képernyőolvasó-kompatibilitas

A Paperback jól működik az összes fontos képernyőolvasóval. Azonban két ismert probléma van a JAWS-felhasználók számára.

### JAWS és braille-kijelzők

Ha a JAWS-t braille-kijelzővel használja, előfordulhat, hogy a hosszú bekezdések csonkítva jelennek meg, ha a kijelző navigációs billentyűivel előretekerít. Az aktuális bekezdés felolvasása parancs szintén érintett. Ez egy hiba a JAWS RICHEDIT50W szövegvezérlőjének kezelésében, nem a Paperback hibája, és egy olyan probléma, amelynek javítása sokáig tartott, figyelembe véve a Vispero nyílt forráskódú szoftverekkel kapcsolatos problémákra adott válaszainak lelkesedését.

A munkakerülő megoldás, amelyet végül a JAWS-vitafórum felszínre hozott a hónapos várakozás után, a `paperback.jcf` szerkesztése és a „Braille-leképezés és léptetés" beállítása „Ha van, mindig a DOM használatával." értékre. Azt is érdemes engedélyezni a „Szöveg léptetése bekezdésenként" beállítást, ellenkező esetben a kijelző az aktív bekezdésen marad az helyett, hogy előrehaladna. Ha mindkét beállítás aktív, az előretekerés megfelelően működik.

### JAWS és a Paperback üzenetei

A Paperback olyan üzeneteket jelenít meg, mint a „Nincsenek oldalak." vagy a „Ennek a dokumentumnak nincs hanganyaga." hozzáférhetőségi értesítésként, ami lehetővé teszi a képernyőolvasónak, hogy felolvassa őket az éppen zajló beszéd felett. A JAWS csak akkor jeleníti meg ezeket, ha az alkalmazáshoz az „Elérhető értesítési események engedélyezése" be van kapcsolva, és egyes gépeken nincs.

Ha a JAWS nem mond semmit, amikor egy olyan billentyűt nyom meg, amely valamit jelent, akkor a Beállítások megnyitásához a Paperback előtt nyomja meg az `Insert+6` billentyűparancsot, keressen rá az „értesítés" szóra, és jelölje be az „Elérhető értesítési események engedélyezése" beállítást. Ezzel a beállítás a `paperback.jcf` fájlba kerül, így csak a Paperbackre vonatkozik.

## Jelenleg támogatott fájltípusok

A Paperback a következő formátumokat és kiterjesztéseket támogatja:

* BARD braille-könyvek a Nemzeti Könyvtár Szolgáltatástól, az összes kötet egyetlen könyvként olvasva, a csomagjukban megnevezett braille-kóddal visszafordítva (az `.zip` BARD-letöltések vagy a kibontott `.bopf`)
* Braille Ready Files és Portable Embosser Format könyvek, az Ön által választott braille-táblázattal nyomatalanra fordítva (`.brf`, `.pef`)
* Képregény-archívumok (`.cbz`, `.cbr`)
* CHM súgófájlok (`.chm`)
* DAISY-könyvek (`.opf`, `.zip`)
* eBraille-könyvek, nyomatalanként olvasva, ha tartalmazzák, különben a braille-kóddal visszafordítva, amelyet megneveznek (`.ebrl` vagy a nem tömörített `.opf`)
* EPUB-könyvek (`.epub` vagy a nem tömörített `.opf`)
* FB2 e-könyvek (`.fb2`)
* GNU Info-kézikönyvek (`.info`, tömörítve vagy sem, és osztott kézikönyvek a részeik bármelyikéből megnyitva)
* HTML-dokumentumok (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Manuáloldalak, mind a `man`, mind a BSD `mdoc` (`.1` – `.9`, `.man`, `.roff` és az ezek tömörített formái)
* Markdown-dokumentumok (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Microsoft Word-dokumentumok (`.docx`, `.docm`, `.doc`)
* M4B-hangoskönyvek (`.m4b`)
* MOBI/Kindle-könyvek (`.mobi`, `.azw`, `.azw3`)
* MP3-hangoskönyvek (`.mp3`)
* OpenDocument-bemutatók (`.odp`, `.fodp`)
* OpenDocument-szövegfájlok (`.odt`, `.fodt`)
* OS/2-súgófájlok és -könyvek a képeikkel (`.inf`, `.hlp`)
* PDF-dokumentumok (`.pdf`)
* Qt-súgófájlok, amelyeket a Qt Assistant és a Qt Creator olvas, például a Qt és a CMake sajátjai (`.qch`)
* QRead-könyvek, az olvasott minden könyv QRead által mentett másolatai (`.qrd`)
* PowerPoint-bemutatók (`.pptx`, `.pptm`, `.ppt`)
* RAR-archívumok, amelyek így nyílnak meg, mint a zip, kiválasztási listával, ha több könyvet tartalmaznak (`.rar`)
* reStructuredText-dokumentumok (`.rst`, `.rest`)
* RTF-dokumentumok (`.rtf`)
* Windows Write dokumentumok (`.wri`)
* WinHelp-fájlok (`.hlp`)
* XPS és OpenXPS dokumentumok (`.xps`, `.oxps`)
* Egyszerű szöveg- és naplófájlok (`.txt`, `.log`)

## Dokumentumok szkenneléséből

Fájl > Dokumentum beolvasása: a parancs a szkennerrel beolvassa a papírt, és megnyitja olyan dokumentumként, amelyet olvashat, kereshet benne és exportálhat. A Paperback az operációs rendszer saját beolvasási támogatását használja: Windows Image Acquisition Windowson, Image Capture macOS-en és SANE Linuxon. Azok a hálózati szkennerek, amelyek működnek az operációs rendszer saját beolvasó alkalmazásával, itt is működnek, további illesztőprogramok nélkül. Szkennerablak soha nem jelenik meg: a Paperback ehelyett minden lépést bejelent.

### Szkenner kiválasztása

Először a Paperback szkennereket keres, ami néhány másodpercet vehet igénybe, és felsorolja azokat. Ezt követően az utoljára használt szkennerrel dolgozik, így a szkennelés egy menüelem és egy Enter billentyű lenyomás. Más szkenner használatához válassza az Egyéb szkennerek keresése lehetőséget a Dokumentum szkenneléséből párbeszédablakban.

A Dokumentum szkenneléséből párbeszédablakban válassza ki:

* Forrás: Síkágyas szkenner (az üveg), Dokumentumadagoló, egy oldal, vagy Dokumentumadagoló, mindkét oldal. Csak az Ön szkennerében elérhető forrásokat listázza.
* Szín: Szürkeárnyalatos (alapértelmezett) vagy Szín. A felismerés szürkeárnyalatos és színes oldalakat is képes olvasni, és a szürkeárnyalatos oldalak harmadakkora méretűek.
* Felbontás: alapértelmezésben 300 DPI, amely mellett a felismerés működik a legjobban. Nem minden szkenner kínál minden felbontást; ha az Önt nem, a Paperback ezt jelzi.
* Üres oldalak kihagyása, dokumentumadagoló esetén. Alapértelmezésben ki van kapcsolva, ha nem kapcsolja be. Lásd alább.

A Paperback ezeket a beállításokat minden szkennerhez külön-külön megjegyzi.

### Szkennelés a síkágyas szkennerből

Helyezze az oldalt lefelé fordítva az üvegre, és válassza a Beolvasás lehetőséget. A Paperback beolvassa az oldalt, szövegfelismeréssel elolvassa, megnyitja a dokumentumot, és bejelenti az oldal számát és a talált szavak számát, például „1. oldal: 245 szó.” A szóközök nélkül írt nyelveknél, például a kínainál, a japánnál vagy a thainál ehelyett a karaktereket számolja. Ezután helyezze a következő oldalt az üvegre, és a beolvasáshoz nyomja meg az Enter billentyűt, a befejezéshez pedig az Escape billentyűt. A befejezéskor a dokumentumba kerül, az első oldalra.

### Szkennelés a dokumentumadagolóból

Helyezze be az oldalakat, és válassza a Beolvasás lehetőséget. A Paperback mindet beolvassa, bejelenti az első oldalt, amint a szövegét felismeri, majd pár másodpercenként közli, eddig hány oldala van, hogy a beszéd ne maradjon le az adagoló mögött. Minden oldal megmarad; az, amelyiken nincs semmi, üresnek tűnőként van jelölve, mivel lehet, hogy fordítva volt betöltve. Amikor az adagoló kiürül, közli, hány oldalt olvasott be, majd mindazt, amit az egyes oldalakról észrevett (elforgatott, üres, nem megfelelően igazított). Ha további oldalakat szeretne ugyanabba a dokumentumba beolvasni, töltse be őket, és nyomja meg az Enter billentyűt; a befejezéshez nyomja meg az Escape billentyűt. Ha az Escape billentyűt megnyomja, miközben az adagoló még olvas be, a Paperback megkérdezi, mielőtt leállítaná.

Dokumentumadagoló, mindkét oldal: az adagoló minden lap elő- és hátoldalát beszkenneli, és mindkettőt megőrzi.

Ha bejelöli az Üres oldalak kihagyása jelölőnégyzetet, a Paperback kihagyja az üres oldalakat, illetve lapoldalakat, így az egyik oldalán nyomtatott köteg csak a nyomtatott oldalakat adja, kétoldalas beolvasásnál pedig akkor is, ha bármelyik oldalával felfelé töltötte be. Az oldal üresnek számít, ha nincs rajta tinta, vagy az egyetlen nyoma a vékony papír másik oldaláról átütő tinta. Az az oldal, amelyen van tinta, de a szövegfelismerés nem tudja elolvasni, például fénykép, kézírás, számtáblázat vagy olyan nyelv, amelyre a szövegfelismerés nincs beállítva, megmarad, és megjegyzés jelzi, hogy nem található szöveg. A beállítás alapértelmezés szerint ki van kapcsolva, mert a csak halvány aláírást tartalmazó oldal is üresnek tűnhet. Bekapcsolt állapotban a Paperback a végén összegzést ad, például „5 lap, 7 oldal, 3 üres oldal kihagyva.” Ha több egymást követő oldalon van tinta, de nincs olvasható szöveg, a Paperback megemlíti, hogy a szövegfelismerés nyelve talán nem egyezik a dokumentum nyelvével.

A dokumentum az első oldal felolvasása után nyílhat meg, és a későbbi oldalak a szövegolvasásuk során jelennek meg benne, így megtekintheti, mi van, miközben a többi szkennelésre kerül. Míg a Szkennelés ablak nyitva van, a dokumentum körülbelül másodpercenként frissül; az ablak bezárása után a továbbra is olvasott oldalak hozzáadódnak, miután elkészültek, így az olvasási pozícióban lévő szöveg nem változik az olvasás közben, és a Paperback ezután közli a végső oldalszámot. Addig nem lehet menteni vagy bezárni a szkenneléstből készült képet, és a kilépés előbb megkérdez, mivel az utolsó oldalak elveszne.

Ha egy oldal nem menthető, például mert a lemez megtelt, a Paperback megállítja a szkenneléstből készült képet, és ezt közli; az azt megelőző oldalak biztonságban vannak.

### Ha egy oldal figyelmet igényel

A Paperback egyszerű szavakkal közli, ha egy oldallal valami nem stimmel:

* Az fejjel lefelé vagy oldalvást fordított oldal automatikusan a helyes helyzetbe kerül, és a Paperback röviden ezt is jelzi, például „3. oldal fejjel lefelé volt; javítva." Nem kell semmit tennie.
* Az üres oldal általában olyan, amelyet fordítva helyeztek be. Síkágyas szkenneren a Paperback megáll, és megkérdezi: fordítsa meg az oldalt, és válassza az Újraolvasás lehetőséget, vagy válassza a Kihagyás lehetőséget, hogy kimaradjon. Dokumentumadagolóból az üres oldal megmarad, és üresnek tűnőként jelenti be, kivéve, ha az Üres oldalak kihagyása be van kapcsolva; ekkor kimarad, de megszámolja.
* Nagyon kevés szöveg, vagy az a szöveg, amely a vizsgálat szélére érinti, azt jelezheti, hogy az oldal nincs megfelelően igazítva. A Paperback ezt közli, de nem áll meg: a síkágyas szkenner esetén az Újraszkennelés gomb megjelenik a Következő oldal szkenneléséből mellett. Igazítsa ki az oldalt, és válassza az Újraszkennelést az ismételt beolvasáshoz a helyén, vagy csak nyomja meg az Enter billentyűt a következő oldalhoz való lépéshez. A dokumentumadagolóból azt közli, hogy melyik oldalról volt szó.

### Beszkennelt dokumentum mentése

Az új szkennelés egy folyamatban lévő munka, amelyet a Paperback mentéséig a `scans` mappában tárol a Paperback beállítási mappájában. Az megtartásához válassza a Fájl > Beszkennelt dokumentum mentése másként lehetőséget, és adja meg, hova szeretne menteni. Képregény-archívumként (`.cbz`) menti el az oldaltartalmakat, amelyeket a Paperback és más képregény-olvasók megnyitnak. A Paperback által felismert szöveg az archívumon belül, minden oldal mellett tárolódik, így az újranyitáskor, még egy másik számítógépen sem fut le ismét az optikai szövegfelismerés; más képregény-olvasók egyszerűen figyelmen kívül hagyják. Mentés után a mentett másolat nyitva van a Paperbackben.

Ha bezár egy olyan szkennelést, amelyet nem mentett el, a Paperback megkérdezi, hogy előbb szeretné-e menteni. Ha a Ne mentse lehetőséget választja, a szkennelés törlésre kerül.

A Paperback soha nem töröl olyan szkennelést, amelyet nem választott ki törlésre. Az a szkennelés, amely még nyitva van az alkalmazás bezárásakor, a következő alkalommal visszatér, ha a Paperback be van állítva a dokumentumok újranyitására. Ellenkező esetben, vagy ha nem nyílt meg újra, a Paperback az induláskor közli, hogy hány nem mentett szkennelés maradt az előző alkalomból, és lehetőséget kínál a megnyitásra: válassza a Megnyitás, Törlés (amely megerősítést kér), vagy Később megnyitás lehetőséget, hogy a következő alkalommal újra megkérdezzék. Ha a Paperback váratlanul bezárult egy oldal hozzáadása közben, a szkennelés az induláskor javításra kerül: minden kész oldal megmarad, és a Paperback ezt közli.

Csak a szöveg mentéséhez válassza a Fájl > Exportálás egyszerű szövegként vagy Exportálás Markdownként lehetőséget. Az oldal újbóli felismeréséhez válassza az Aktuális oldal szövegfelismerése lehetőséget (`Ctrl+Shift+R`).

Linux alatt a szkenneléshez SANE szükséges: telepítse a `sane-utils` és a hálózati szkennerekhez a `sane-airscan` csomagot a csomagkezelővel. Ha a SANE nincs telepítve, a Paperback ezt jelzi.

## Billentyűparancsok

A Paperback billentyűzetközpontú használatra tervezett. Az alábbiakban az aktuális billentyűparancsok találhatók.

Az alábbi billentyűparancsok Windows rendszerre vonatkoznak. macOS esetén az egyenértékű parancs zárójelben szerepel — főleg azért, mert a Ctrl+G, Ctrl+W és Alt+Balra/Jobbra már foglalt az adott platform egyéb rendszer- vagy alkalmazáskonvenciójában.

A szóköz-szimbólum parancssort az angol billentyűzet billentyűi után nevezik el. Más elrendezésnél nyomja meg az ugyanolyan helyen található billentyűt, függetlenül annak feliratától: magyar billentyűzeten az `é` billentyű `;` funkcióval működik, az `á` billentyű pedig `'` funkcióval, így a `Ctrl+'` a Ctrl billentyűt és az `á` billentyűt jelenti. A menükben továbbra is az angol nevek jelennek meg. macOS-en a menükben az Ön elrendezésének megfelelő billentyűk láthatók.

### Fájl menü

* `Ctrl+O`: Dokumentum megnyitása.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Dokumentum megnyitása webcímről.
* A Dokumentum szkenneléséből és a Beszkennelt dokumentum mentése másként parancsoknak nincs saját billentyűparancsuk; a Billentyűparancsok testreszabásában adhat hozzájuk egyet.
* `Ctrl+F4` (macOS: `Cmd+W`): Az aktuális dokumentum bezárása.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Az összes nyitott dokumentum bezárása.
* `Ctrl+Shift+T`: Az utoljára bezárt dokumentum újramegnyitása.
* `Ctrl+R`: Az Összes dokumentum párbeszédablak megjelenítése (Legutóbbi dokumentumok közül).
* `Ctrl+Shift+C`: A tárolómappa megnyitása.
* `Ctrl+Shift+E`: Dokumentumadatok exportálása (`.paperback`).
* `Ctrl+Alt+E`: Könyvjelzők és jegyzetek exportálása olvasható szöveg- vagy HTML-fájlként.
* `Ctrl+Shift+I`: Dokumentumadatok importálása (`.paperback`).
* `Ctrl+E`: Az aktuális dokumentum exportálása egyszerű szövegként.
* `Ctrl+Q`: Kilépés (csak Windows; macOS-en ez az alkalmazás menüjében van).

### Szerkesztés menü

* `Ctrl+F`: A Keresés párbeszédpanel megjelenítése.
* `F3` (macOS: `Cmd+G`): Következő keresése.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Előző keresése.
* `Alt+F9` (macOS: `Cmd+F9`): A kijelölés elején helyezzen el egy jelet, hogy innen bárhova jutva összesen másolható legyen minden.
* `Alt+F10` (macOS: `Cmd+F10`): Másolás a kijelölés elejétől az aktuális helyig.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Ugrás vissza a kijelölés megjelölt elejére, a jel meghagyásával.

### Nézet menü

* `F5`: Az aktuális dokumentum újraolvasása lemezről, vagy újra letöltése, ha webcímről lett megnyitva. Működik attól függetlenül, hogy a „Módosult dokumentumok automatikus újratöltése" beállítás be van-e kapcsolva a Beállítások között.
* `Ctrl+Alt+W`: Sortörés be- és kikapcsolása.
* `F11` (macOS: `Control+Cmd+F`, azaz Control+Command+F): Teljes képernyő be- és kikapcsolása.
* `Ctrl+Shift+V`: Aktuális tartalom megnyitása Webes nézetben.
* `Ctrl+U`: A dokumentum forrásának megtekintése egy új lapon.

### Ugrás menü

* `Ctrl+T`: A tartalomjegyzék megjelenítése.
* `F7`: Az elemlista megjelenítése.
* `Ctrl+G` (macOS: `Cmd+L`): Ugrás sorra.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Ugrás adott százalékra.
* `Ctrl+P`: Ugrás oldalra (ha az aktuális dokumentum támogatja).
* `=`: Az aktuális olvasási százalék és oldal bejelentése, például „15%, 30. oldal". Az oldal kihagyásra kerül azoknál a dokumentumoknál, amelyeknek nincs oldalszáma. Hangoskönyvek esetén az előrehaladottság és az összes időtartam után szerepel, például „15%, 1:02:03 / 10:30:00".
* `Alt+Left` (macOS: `Cmd+[`): Vissza a navigációs előzményekben.
* `Alt+Right` (macOS: `Cmd+]`): Előre a navigációs előzményekben.
* `[`: Előző szakasz.
* `]`: Következő szakasz.
* `Shift+H`: Előző címsor.
* `H`: Következő címsor.
* `Shift+1` – `Shift+6`: Előző 1–6. szintű címsor.
* `1` – `6`: Következő 1–6. szintű címsor.
* `Shift+P`: Előző oldal.
* `P`: Következő oldal.
* `Shift+K`: Előző hivatkozás.
* `K`: Következő hivatkozás.
* `Shift+G`: Előző kép.
* `G`: Következő kép.
* `Shift+F`: Előző ábra.
* `F`: Következő ábra.
* `Shift+T`: Előző táblázat.
* `T`: Következő táblázat.
* `Shift+M`: Előző képlet.
* `M`: Következő képlet.
* `Shift+S`: Előző elválasztó.
* `S`: Következő elválasztó.
* `Shift+L`: Előző lista.
* `L`: Következő lista.
* `Shift+I`: Előző listaelem.
* `I`: Következő listaelem.
* `Shift+,`: Az aktuális tároló (lista vagy táblázat) elejére ugrás.
* `,`: Az aktuális tároló (lista vagy táblázat) vége utáni pozícióra ugrás.

### Könyvjelzők menü

* `Ctrl+Shift+B`: Könyvjelző be- és kikapcsolása az aktuális kijelölésnél vagy kurzornál.
* `Ctrl+Shift+N`: Könyvjelzőjegyzet hozzáadása vagy szerkesztése az aktuális kijelölésnél vagy kurzornál.
* `Shift+B`: Előző könyvjelző.
* `B`: Következő könyvjelző.
* `Shift+N`: Előző jegyzet.
* `N`: Következő jegyzet.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, azaz a fizikai Control billentyű, nem a Cmd): Jegyzet szövegének megtekintése az aktuális pozícióban.
* `Ctrl+B`: Ugrás az összes könyvjelzőhöz és jegyzethez.
* `Ctrl+Alt+B`: Ugrás csak a könyvjelzőkhöz.
* `Ctrl+Alt+M`: Ugrás csak a jegyzetekhez.
* `/`: Ideiglenes könyvjelző beállítása.
* `\`: Ugrás az ideiglenes könyvjelzőhöz.

### Hang menü

* `Ctrl+Space` (macOS: `Control+Space`, azaz a fizikai Control billentyű, mivel a Cmd+Space a Spotlight-ot nyitja meg): Az audionarráció lejátszása vagy szüneteltetése.
* `Ctrl+J`: Ugrás egy időpontra a felvételben. Adja meg `1:23:45`, `23:45` vagy `45` másodperc formátumban, vagy írjon elé `+` vagy `-` jelet, hogy az aktuális pozíciótól lépjen, például `+5:00`. A párbeszédablak megmutatja, hogy hol tart, és mennyi a könyv teljes hossza.
* `Shift+=`: Az aktuális fejezetben való haladás és a hátralevő rész időtartamának bejelentése, például „3. fejezet, 4:10/12:00, 7:50 maradt". Olyan könyvnél, amely nem tartalmaz audionarrációt, a fejezet százalékos aránya és a benne maradt szavak száma, például „3. fejezet, 42%, 1850 szó maradt".
* `'`: Az audionarráció előretekerése.
* `;`: Az audionarráció visszatekerése.
* `Shift+'`: A léptetési időegység növelése.
* `Shift+;`: A léptetési időegység csökkentése.
* `Ctrl+Shift+.`: Az audionarráció lejátszási sebességének gyorsítása.
* `Ctrl+Shift+,`: Az audionarráció lejátszási sebességének lassítása.
* `Ctrl+'`: Az audionarráció lejátszási hangerejének növelése.
* `Ctrl+;`: Az audionarráció lejátszási hangerejének csökkentése.

### Eszközök menü

* `Ctrl+W` (macOS: `Control+W`, azaz a fizikai Control billentyű, nem a Cmd): A szavak számának megjelenítése az aktuális dokumentumra vonatkozóan.
* `Ctrl+I`: Dokumentuminformáció megjelenítése.
* `Ctrl+Shift+O`: Beszkennelt PDF-oldalak egy tartományának felismerése szövegfelismeréssel.
* `Ctrl+Shift+R`: Az a PDF- vagy képregényoldal szövegfelismerése, amelyen a kurzor van, az ott lévő szöveg helyettesítésével.
* `Ctrl+Shift+S`: Elalvási időzítő be- és kikapcsolása.
* `Ctrl+,`: A Beállítások megnyitása (macOS: az alkalmazás menüjében).

### Súgó menü

* `Ctrl+F1`: Az alkalmazásról szóló párbeszédpanel megjelenítése.
* `F1`: Súgó megtekintése az alapértelmezett böngészőben.
* `Shift+F1`: Súgó megtekintése a Paperbackben.
* `Ctrl+Shift+U`: Frissítések keresése.
* `Ctrl+D`: Az adományozási oldal megnyitása az alapértelmezett böngészőben.

### Dokumentumnézethez kapcsolódó billentyűparancsok

* `Delete` / `Numpad Delete` a lapvezérlőn: a kijelölt dokumentumlap bezárása.
* `Ctrl+1` és `Ctrl+9` között (macOS: `Cmd+1` és `Cmd+9` között) a dokumentum szövegében vagy a lapvezérlőn: az első kilenc nyitott dokumentumra lépés azok megnyitásának sorrendjében.
* `Ctrl+Tab` és `Ctrl+Shift+Tab`: a következő vagy az előző nyitott dokumentumra lépés, a végeken körülötthaladva.
* `Enter` vagy `Space` a dokumentum szövegében: hivatkozás követése vagy táblázat vagy képlet nézet megnyitása a kurzornál.
* `Enter` egy beolvasott PDF-oldalon: az oldal szövegfelismerése.
* `Enter` olyan képen, amely nem hivatkozás: a képben felismert szöveg megjelenítése egy olyan nézetben, amelyet az `Escape` bezár. A kép önmaga nem módosul, és a dokumentum szövege nem változik.
* `Shift+F10` vagy a helyimenü-billentyű a dokumentum szövegében: a helyi menü megnyitása. Egy PDF-ben, EPUB-ban, HTML-ben, Markdownban, CHM-ben, FB2-ben vagy képregényben lévő képen azt is felajánlja, hogy a kép fájlba menthető, Windowson és macOS-en pedig azt, hogy a benne lévő szöveg felismerhető, így olvasható el egy olyan kép, amely hivatkozás is.

## A Scribe dokumentumokhoz

A Scribe dokumentumokhoz a Pneuma Solutions online szolgáltatása, amely dokumentumokat teszik hozzáférhetővé: beolvassa a beolvasott oldalakat és leírja a képeket. Windows és macOS rendszeren a Paperback képes dokumentumot küldeni neki és beolvasni a visszaérkezett tartalmat. Szüksége van Scribe-fiókra, és az átalakítás a dokumentum minden oldaláért egy Scribe-oldalt használ fel.

* **Bejelentkezés folyamatban:** a Beállítások Scribe lapján a Bejelentkezés megnyitja a böngészőjét. Jelentkezzen be ott, majd térjen vissza a Paperbackhez. A lap ezután megjeleníti a fiókját és hátralévő oldalainak számát, valamint a Fiók kezelése megnyitja a fiókját a Scribe webhelyén. A Paperback a bejelentkezést a Windows Credential Managerben, macOS rendszeren pedig az Keychain alkalmazásban tárja, és a Kijelentkezés kitörli azt.
* **Átalakítási alapértelmezések:** a Scribe lap az új átalakítások fiók alapértelmezéseit is beállítja: a nyelv és dialektus, a beszédhang, annak neme és beszédtempója, valamint a braille-tábla és a soronkénti cellák. A Scribe webhely és alkalmazások megosztják ezeket az alapértelmezéseket. Az OK kiválasztásakor kerülnek mentésre.
* **Szolgáltatások > Scribe > Dokumentum konvertálása** az aktuálisan megnyitott dokumentumot vagy egy másikat konvertál. Az indítás előtt a Paperback közli, hány oldalt fog használni és hány marad. Ha nincs elég, a Scribe az első oldalak ingyenes előnézetét konvertálja. Az átalakítás kitöltődik, ahogyan a Scribe elküldi az oldalakat, így kezdhet olvasni, még mielőtt befejeződne. Az aktuálisan megnyitott dokumentum átalakítása az adott dokumentum lapján jelenik meg.
* **Szolgáltatások > Scribe > Az én dokumentumaim** a Scribe-fiók dokumentumait jeleníti meg, hogy újra megnyithassa valamelyiket vagy a Lomtárba helyezhesse. A Scribe 7 nap után véglegesen törli a Lomtárba helyezett dokumentumot.

A Paperback nem tart másolatot az átalakításról: az a Scribe-fiókban marad.

## iOS és Android

Az iOS és Android alkalmazások ugyanazt az olvasómotort használják, mint az asztalon futó verzió, ezért ugyanezeket a formátumokat nyitják meg és ugyanúgy jegyezik meg az olvasási pozíciót. VoiceOver iOS rendszeren és TalkBack Android rendszeren való használathoz készültek.

### Dokumentumok megnyitása

* Az Könyv megnyitása gombbal, vagy nyisson meg egy dokumentumot a Fájlok alkalmazásból vagy egy másik alkalmazásból, és válassza a Paperbackot.
* Androidon be lehet kapcsolni a Beállítások között az alkalmazáson belüli fájlböngészőt. Szüksége van a Hozzáférés az összes fájlhoz engedélyre, és a nagyobb fájlokat azonnal megnyitja ahelyett, hogy előbb másolná őket.
* Az Könyv megnyitása gombot hosszan megnyomva importálhat vagy exportálhat egy dokumentum adatait (`.paperback`), ugyanazokat a fájlokat, amelyeket az asztali alkalmazás használ.

### Olvasás és hallgatás

Az alkalmazás két módban is képes dokumentumokat olvasni. Szöveges módban a képernyőolvasó segítségével olvassa a szöveget. Felolvasási módban a Paperback felolvassa a szöveget a Beállításokban kiválasztott beszédhanggal, és működik a háttérben és a lezárásjelző képernyőjéről. A két mód között a További lehetőségek menüből válthat.

Az audiokönyvek, például a DAISY, M4B és MP3 könyvek, a saját felvételüket játsszák le.

Felolvasási módban a képernyő mutatja, milyen messze tart a könyvben. Koppintson rá, és a fejezetét láthatja helyette: annak nevét, milyen messze tart a fejezetben, és hány szó maradt belőle, például „3. fejezet, 42%, 1850 szó maradt". Audiokönyv esetén az időt mutatja, például „3. fejezet, 4:10 / 12:00, 7:50 maradt". Koppintson ismét rá, és visszatér az egész könyvhez.

### Az olvasási sáv

A képernyő alján lévő sáv balról jobbra a következőket tartalmazza:

* A navigációs egység, például bekezdés, címsor, oldal vagy hivatkozás. Felfelé vagy lefelé legyintve megváltoztatható.
* Előző, lejátszás és következő gombok. Az előző és a következő a navigációs egység szerint lép.
* A beszédsebesség. Felfelé vagy lefelé legyintve megváltoztatható, hogy mekkora sebességgel olvassa fel a Paperback.

A lejátszás gombra felfelé vagy lefelé legyintve is lehet a navigációs egység szerint lépni az előző és következő gombok nélkül. Ha csak ezt használja, az Előző és következő gombok elrejtése beállítás eltávolítja őket a képernyőolvasó elől. A Felfelé legyintés előre léptet beállítás határozza meg, hogy melyik irányba lépkedjen a legyintés.

### Könyvjelzők és jegyzetek

A képernyő tetején lévő könyvjelző gomb megjelöli az olvasási helyét. Koppintson rá az aktuális bekezdés megjelöléséhez, és koppintson újra a könyvjelző eltávolításához. A képernyőolvasó azt jelenti, hogy Selected, ha a bekezdésnek már van könyvjelzője. A jegyzetet tartalmazó könyvjelző eltávolítása megerősítést kér.

* A felolvasás módban a könyvjelző a beolvasott bekezdés elejéhez kerül, így visszatérve az a bekezdés az elejétől olvasódik fel újra. A szöveges módban az aktuális bekezdésre kerül.
* Az olyan hangoskönyvben, amelyből nincs szöveges verzió (például MP3-könyv), a könyvjelző az asztali verzióhoz hasonlóan az egzakt időpontot tárolja.
* A könyvjelző gomb hosszú megnyomásával vagy a képernyőolvasó műveleteivel jegyzetet adhat hozzá vagy módosíthat, vagy megnyithatja a könyvjelzők listáját. A jegyzet írása közben a felolvasás szünetel, és akkor folytatódik, amikor bezárja a jegyzetet.
* A felolvasás módban a bekezdés jegyzete alatta jelenik meg. Koppintson a jegyzetre a szerkesztéshez.
* A szöveges módban minden bekezdéshez tartoznak képernyőolvasó műveletek a könyvjelző hozzáadásához vagy eltávolításához, valamint a jegyzet hozzáadásához vagy szerkesztéséhez. Az iOS-en a megjelölt bekezdés a szövege után megjeleníti a Bookmark szót, illetve a jegyzetét, és a Könyvjelzők rotor közöttük mozog.
* A **Könyvjelzők** elem a További lehetőségek menüben felsorolja az összes könyvjelzőt és jegyzetet, és az Összes, Könyvjelzők és Jegyzetek szűrőkkel lehet őket szűrni. Az Önhöz legközelebb eső helyen nyílik meg. Válassza ki az egyiket az ahhoz való ugáráshoz. Az iOS-en csúsztassa a könyvjelzőt, Androidon hosszan nyomja meg, vagy használja a képernyőolvasó műveleteit a jegyzet szerkesztéséhez vagy az eltávolításához.
* Miután egy dokumentumnak vannak könyvjelzői, a Könyvjelző csatlakozik az olvasási sáv navigációs egységeihez, így az előző és a következő parancs közöttük mozog.

A könyvjelzők és jegyzetek ugyanazok, amelyeket az asztali verzió használ, így a dokumentum `.paperback` fájlján keresztül közöttük közlekednek.

### További lehetőségek

A További lehetőségek menü tartalmazza az összes többi funkciót. Egyes elemek alkalmazásonként kicsit másképpen működnek.

* **Váltás felolvasási módra vagy Váltás szöveges módra:** közötti váltás a felolvasás és a szöveges mód között, amelyet fentebb ismertetünk. Szöveges módban a Felolvasás elem elindítja és szünetelteti a felolvasást anélkül, hogy elhagyná a szöveges módot.
* **Tartalomjegyzék:** a könyv fejezeteivel nyílik meg az aktuálisan olvasottnál. Válassza ki azt a fejezetét, amelyre szeretne ugrani. Az alattuk chapters-eket tartalmazó bejegyzéseket a képernyőolvasó műveleteivel lehet kibontani és összecsukni.
* **Könyvjelzők:** a dokumentumban szereplő könyvjelzők és jegyzetek, amelyeket fentebb ismertetünk.
* **Elemek:** a dokumentum címsorainak vagy hivatkozásainak listája. Az iOS-en a Típus választó, Android-on a lapok segítségével lehet közöttük váltani, majd válassza ki azt, amelyre szeretne ugrani.
* **Keresés:** írja be a keresendő kifejezést, vagy válassza ki egy korábbi keresést a Keresési előzményekből, majd döntsön arról, hogy kis- és nagybetűket megkülönbözteti-e, csak teljes szavakat keressen-e, vagy reguláris kifejezést használjon-e. Az Előző keresése és a Következő keresése egy találathoz ugranak és bejelentik, hol landolt, a Keresés pedig nyitva marad, így folytathatja. Felolvasási módban a Keresés a felolvasási sávon navigációs egységként is megjelenik, így innen is léphet át a találatok között. A Beállítások **A keresésből való felolvasás befejezése** a szövegfelolvasás alatt alapértelmezésben be van kapcsolva, és a találatot tartalmazó bekezdés elolvasása után leáll. Kapcsolja ki, ha azt szeretné, hogy az olvasás a találatnál folytatódjon, miközben a felolvasási sáv előző és következő vezérlői továbbra is a keresés szerint navigálnak.
* **Ugrás:** ugrás egy sorra, egy oldalra vagy a dokumentum egy bizonyos százalékára. A Mód választó segítségével határozza meg, melyikre.
* **Legutóbbi dokumentumok:** minden megnyitott dokumentum, mindegyik jelenleg nyitott, lezárt vagy hiányzó fájl megjelöléssel. Mindegyiknek két képernyőolvasó művelete van: az Eltávolítás leveszi a listáról, a Fájl keresése pedig lehetővé teszi egy olyan dokumentum megkeresését, amelynek fájlja áthelyeződött. A Lista kiürítése kiüríti a listát anélkül, hogy bármilyen dokumentumot törölne.
* **Összes bezárása:** bezárja az összes megnyitott dokumentumot.
* **Szavak száma:** a dokumentum szavainak száma.
* **Dokumentuminformáció:** a cím, a szerző, a fájl neve, a dokumentumon belüli haladás, valamint a szó-, sor- és karakterszámlálás. Hangoskönyv esetén azt is megjeleníti, hogy hány fájl van, és amennyiben a Paperback meg tudja azt állapítani, akkor az összesen és átlagosan mennyi ideig tart.
* **Exportálás:** a dokumentum mentése egyszerű szövegként, HTML-ként vagy Markdownként.
* **Elalvási időzítő:** az olvasás leállítása 5, 10, 15, 30, 45 vagy 60 perc után, vagy egy tetszőleges idő után. Nyissa meg újra működés közben, hogy megtudja, mennyi idő maradt hátra, vagy hogy törölje azt.
* **Súgó:** megnyitja ezt a readme-t.
* **Beállítások:**
    * **Szövegfelolvasás:** a beszédhang, beszédsebesség és hangmagasság, egy Minta lejátszása gomb a meghallgatásukhoz, valamint a bekezdések közötti szünet. Az Android azt is lehetővé teszi a beszédmotor kiválasztásáta. Az iOS-en ez az a hely, ahol a beszéd szótár is található: olyan szabályok, amelyek megváltoztatják a szavak kiejtését, minden beszédhangnál vagy csak egynél.
    * **Olvashatóság:** szövegméret, sorköz, bekezdések közötti térköz, igazítás és magas kontraszt szöveg. Az iOS-en világos és sötét megjelenés is van.
    * **Működés:** azt, hogy az alkalmazás indításakor újra megnyissa-e a dokumentumokat, hogy a lejátszás gomb felfelé legyintése milyen irányba halad, valamint azt, hogy az előző és a következő gomb rejtve legyen-e. Az Android-on itt van az alkalmazáson belüli fájlböngésző is.

### Billentyűzetek és fejhallgatók

Billentyűzettel az asztali billentyűparancsok működnek az iOS-en a Paperbacken az `Cmd` használatával a `Ctrl` helyett: könyv megnyitása, legutóbbi dokumentumok, keresés, ugrás, tartalomjegyzék, szavak száma, dokumentuminformáció, exportálás és elalvási időzítő. Ugyanez vonatkozik az egybetűs billentyűkre a navigáláshoz címsor, oldal, hivatkozás és egyéb szerint, illetve a `Space` a lejátszást és szüneteltetést vezérli. A könyvjelző billentyűparancsok az asztalihoz hasonlóak: `B` és `Shift+B` a következő és az előző könyvjelzőre lép, `N` és `Shift+N` a következő és az előző jegyzetre, `Ctrl+Shift+B` könyvjelzőt ad hozzá vagy távolít el, `Ctrl+Shift+N` jegyzetet ad hozzá vagy szerkeszt, `Ctrl+B` megnyitja a Könyvjelzők listáját. Az iOS-en az egybetűs billentyűk csak akkor érik el a Paperbacket, ha a VoiceOver gyorsnavi funkciója ki van kapcsolva.

Androidon a fejhallgató gombja egy nyomásra lejátszást és szüneteltetést vezérel, két nyomásra előreléptet, három nyomásra pedig visszalép.

## Támogatott nyelvek

A Paperback számos nyelvra van lefordítva, és folyamatosan újabb nyelvek kerülnek hozzá. Az alábbiakban a teljes lista található meg.

A közreműködés módjáról a [Translation Guide](translating.md) oldalon tájékozódhat.

* Bosnyák
* Cseh
* Holland
* Finn
* Francia
* Német
* Magyar
* Japán
* Lengyel
* Portugál (Brazil)
* Orosz
* Egyszerűsített kínai
* Szerb
* Spanyol
* Ukrán
* Vietnami

## Közreműködők

### Fejlesztés
* Quin Gillespie: az elsődleges fejlesztő és a projekt alapítója.
* Aryan Choudhary: az elsődleges közreműködő.

### Adományok
A következő személyek adományoztak valamennyi összeget a Paperback fejlesztésére. Ha Ön adományt tesz, a neve nem kerül automatikusan ide, csak azokat adom hozzá, akik nyilvánosságra szeretnék hozni az adományukat.

Megjegyzés: A nyilvános GitHub-szponzorálást automatikusan beillesztem ebbe a listába.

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

## Változások naplója

### 1.2 verzió

#### Hozzáadva

##### Szkennelés
* A Fájl > Dokumentum beolvasása papírt olvas be síkágyas vagy lapadagolós szkennerből, egy vagy mindkét oldalról, a rendszer saját beolvasási támogatásán keresztül, a hálózati szkennereket is beleértve. A Paperback minden lépést hangosan bejelent, minden oldalt szövegfelismeréssel olvas be, ahogy megérkezik, elfordítja a fejjel lefelé vagy oldalra fordítva betöltött oldalakat, és a beolvasást dokumentumként nyitja meg, amelyet olvashat, kereshet és exportálhat.
* Az `Újraszkennelés` helyettesít egy rosszul sikerült oldalt, az üres oldalak elhagyhatók a kétoldalas beolvasásokból, és a `Beszkennelt dokumentum mentése másként` megtartja a beolvasást, a szövegével együtt, ahol szeretné. Egy összeomlás miatt félbeszakadt beolvasás helyreáll az utolsó teljes oldalig.

##### Felolvasás
* Bármely dokumentumot felolvashatathat, a Windows OneCore vagy SAPI 5 hangokkal, macOS-en pedig a rendszer saját hangjával. A `Ctrl+Space` elindítja és leállítja a felolvasást, a léptetési billentyűk bekezdéseket hagynak ki, és a sebesség- és hangerő-billentyűk ugyanúgy működnek, mint a hangoskönyvekhez.
* A hang, a sebesség, a hangmagasság és a bekezdések közötti szünet beállítása a Beállítások Hang fülén történik. Kipróbálhatja őket egy mintavételi gombbal, és egy könyvnek a saját beszédhangot adhat.
* A felolvasás a kurzornál kezdődik, azt követően is újra kezdődik, ahová mozgatja, és a kurzort minden szóhoz mozgatja, ahogy azt felolvassa.
* A Beállítások Hang fülén található beszédszótár megváltoztatja a szavak felolvasásának módját: minden szabály lecserél egy szót vagy egy mintát, csak teljes szavakra vonatkozhat, vagy lehet reguláris kifejezés, és bekapcsolható és kikapcsolható.

##### Braille
* A Braille Ready fájlok (`.brf`) és a PEF-könyvek nyomtatottá fordított formában nyílnak meg a Beállítások között választott braille-kódban.
* Az eBraille-könyvek (`.ebrl`) megjelenítik a nyomtatott verziót, ha van, egyébenként pedig az általuk nevesített braille-kóddal lesznek visszafordítva.
* Az NLS BARD braille-könyvek a zip-fájlból vagy annak `.bopf` kiterjesztésű verziójából egy könyvként nyílnak meg, amely az összes kötetet tartalmazza, a csomagnevükben lévő braille-kódban.
* Ahhoz, hogy braille-könyveket braille-kijelzőn lehessen olvasni, a Beállítások Dokumentumok lapján egy beállítás braille-ben tartja őket, Unicode braille-ként, így a képernyőolvasó a leíró braille-ját mutatja a nyomtatott verzió braille-be való visszafordítása helyett. A `pb --keep-braille` ugyanezt teszi.
* A más országok braille-ASCII kódjában írt braille-fájlok, például a norvég, dán, francia, spanyol, szlovák, cseh vagy magyar, felismerésre kerülnek.

##### Dokumentumok konvertálása Scribe-bal
* A Pneuma Solutions Scribe for Documents eszközzel Windows és macOS rendszeren dokumentumokat konvertálhat az Eszközök > Scribe > Dokumentum konvertálása menüpontból, és kezdhet olvasást, amint az oldalak megérkeznek. A megnyitott dokumentum konvertálása egy új lapon jelenik meg.
* Jelentkezzen be a Scribe alkalmazásba a Beállítások Scribe lapján, ahol megtekintheti a fennmaradó oldalak számát, és beállíthatja a fiók konverziós alapértelmezéseit.
* Az Eszközök > Scribe > Az én dokumentumaim menüponttal visszamegnyithatja a korábbi konverziókat, vagy áthelyezheti azokat a törlöttek közé.

##### Új formátumok
* XPS és OpenXPS dokumentumok.
* RAR archívumok és RAR képregények (`.cbr`).
* GNU Info kézikönyvek, tömörítve vagy felosztva, menükkel, kereszthivatkozásokkal és indexszel.
* OS/2 súgófájlok és könyvek (`.inf`, `.hlp`), képekkel és hivatkozásokkal.
* PalmDOC könyvek.
* `.shtml` oldalak és EPUB könyvek, amelyek nincsenek tömörítve, az `.opf` fájl alapján megnyitva.
* MP3 vagy M4B részekből álló zip-archívum egy hangoskönyvként nyílik meg.
* Qt súgófájlok (`.qch`), amelyeket a Qt Assistant és a Qt Creator használ, például a Qt és a CMake dokumentációja.
* QRead könyvek (`.qrd`), azok a másolatok, amelyeket a QRead mentett az egyes könyvekből, és ahol a QRead az első alkalommal abbahagyta az olvasást.

##### Hangoskönyvek
* Az `Ugrás az időpontra` (`Ctrl+J`) parancs egy időponthoz ugrik, például `1:23:45` vagy `+5:00`.
* Az `=` billentyű azt jelenti, hogy milyen messze tartanak a könyvben és mennyi ideig tart, a `Shift+=` pedig ugyanezt a fejezethez mutatja, illetve megtalálható a Hang menüben az Announce Chapter Time parancsként.
* Az `Ugrás adott százalékra` a megadott ponttól játssza le a hangunkat, nem a fejezetének elejétől, amelyben az időpont található.
* A fejhallgató lejátszás, szünet és kihagyás gombjai vezérlik a könyvet, a lejátszás pedig egy új alapértelmezett kimeneti eszközre költözik, amikor az megváltozik.

##### Általános
* A **Problémajelentés** a Súgó menüben hibajelentést küld, és a Paperback váratlan leállása után a következő indításkor jelenik meg.
* A `Shift+=` szövegkönyvben azt mutatja, hogy a fejezet melyik részénél tart, és hány szó maradt hátra.
* Az EPUB és HTML könyvekben az üres leírással rendelkező képek akkor jelennek meg, ha elég nagyok ahhoz, hogy tartalmat képezzenek, például beszkenelt levelek és ábrák.
* A hivatkozások és táblázatcellák belsejében lévő képletek navigálhatók.
* A HTML-exportálás megőrzi a blokkidézeteket, ábrákat, definíciós listákat, kiegészítéseket, sortöréseket, felső és alsó indexeket.
* Windows rendszeren a képernyőolvasók az olvasás során a dokumentumban lévő hivatkozásoknál kijelentik a „link" szót, és a hivatkozásra kattintás követi azt, ahogy az `Enter` is megteszi.
* A PDF-ek számára, amelyeket nem sorrendben olvasnak, a Beállítások Dokumentumok lapján és az egyes dokumentumokhoz a Nézet > **Oldalelrendezés** menüben: oszlopok alapján az oszlopokat a szöveg helyétől keresik meg, nem pedig a dokumentumot követve, és minden sort egymástól elkülönítve tarthatnak. Ez helyettesíti azt a beállítást, amely a sorokat egymástól elkülönítve tartotta. A `pb --layout` ugyanezt teszi.

##### iOS és Android
* Az Ugrás funkció hangoskönyvek esetén rendelkezik Időpont móddal, iPad-billentyűzettel `Cmd+J` paranccsal, és az lejátszási képernyő mutatja az eddig hallott rész hosszát és a könyv teljes futamidejét.
* Minden könyv megjegyzi a navigációs egységét.
* Az Összes bezárása a További lehetőségek menüben bezárja az összes megnyitott dokumentumot.
* Könyvjelzők és jegyzetek az olvasó felső sávjában lévő gombból érhetők el: tartsa nyomva, vagy használja a képernyőolvasó műveleteit egy jegyzet hozzáadásához vagy a könyvjelzők listájának megnyitásához. Ezek ugyanazok a könyvjelzők, amelyeket az asztali verzió tart nyilván, ezért a `.paperback` fájlokban utaznak, és az asztali verzió könyvjelzőparancsai billentyűzettel működnek.
* A felolvasásos sáv alatti haladás megérintésével átválthat a fejezet adataira: annak neve, százalékaránya és hátralévő szavai, vagy hangoskönyv esetén annak időpontjai.
* A PDF-ek nem sorrendben olvasásakor az oldalelrendezés beállítás a Beállításokban, illetve egy PDF- vagy XPS-dokumentum További lehetőségek menüjében található.
* Az Android rendelkezik beszédszótárral a Beállításokban, és mindkét alkalmazás mostantól ugyanúgy olvassa be a szabályokat, mint az asztali verzió. Az iOS-en mentett szabályok az első megnyitáskor átkerülnek.

##### pb
* A pb kétszer–négyszer gyorsabb a legtöbb szövegformátumon, és olyan számú dokumentumot konvertál egyszerre, ahány processzora van, vagy ahányt a `--jobs` paraméter meghatároz.
* A `--braille-table` paraméter kiválasztja egy braille-könyv kódját, a `--list-braille-tables` felsorolja a kódokat, és a `--version` megmutatja, hogy melyik pb verzió van.

#### Módosítva
* A Beállítások hat lapra van osztva, mindegyik beállítástípushoz egy.
* A PDF-ek, nagyobb CHM-referenciák és MOBI-könyvek gyorsabban nyílnak meg.
* A Windows-telepítő kevesebbet kérdez: a Paperback az Megnyitás lehetőséggel jelenik meg minden olyan formátuméban, amelyet tud olvasni, és a telepítő csak azt ajánlja fel, hogy tegye meg alapértelmezett alkalmazásnak az EPUB-könyvek és PDF-ek számára. A Start menü parancsikonja mostantól alapértelmezetten be van kapcsolva.
* A Windows-telepítő a Windows megjelenítési nyelvén nyílik meg, ha a Paperback lefordítva van rá, és megkérdezi, melyik nyelvezetet használja, ha nem.

#### Rögzített

##### Általános
* A billentyűparancsok a billentyűzet-elrendezéstől függetlenül működnek, az amerikai billentyűzet elrendezésén alapulva.
* A Paperback már nem fagy be, ha egy `Shift` és írásjelből álló billentyűparancs megnyitja a Beállításokat, ha nem értelmezhető fájlt nyit meg a parancssorból, vagy ha az OCR eredménye, egy másik másolatból származó fájl vagy az elalvási időzítő érkezik egy nyitott párbeszédpanel közben.
* Az erősen beágyazott HTML és XML dokumentumok már nem okoznak összeomlást.
* Egy nem betölthető konfiguráció `.bad` fájlként marad meg az felülírás helyett, és a mentés már nem hagyhatja félbeszakítottá.
* A Fájl > Kilépés menüpont menti az ablak méretét és a megnyitott fület, valamint eltávolítja a rendszertálca ikont.
* A tálcán rejtett Paperback már nem terhelti folyamatosan a processzort, és a bezárt párbeszédpanelok már nem maradnak a memóriában.
* Több fájl megnyitása a Paperback futása közben mindegyiket megnyitja.
* A dokumentum címe bejelentésre kerül, amikor megnyílik anélkül, hogy egy párbeszédpanel előbb bezárulna.
* A tartalomjegyzék egy tétele fejezetszáma annak címével együtt bejelentésre kerül.
* macOS és Linux rendszeren egy olyan dokumentum, amely túl hosszú ahhoz, hogy egyszerre betöltse, már nem fut a végéhez, és nem menti azt olvasási pozícióként.
* macOS-en a lejátszás átvált az új alapértelmezett kimeneti eszközre, például a fejhallgató kihúzásakor, ahelyett, hogy a Paperback újraindításáig elnémulna.
* macOS-en a VoiceOver a Beállítások egyes csoportjainak vezérlőit a csoporton belül olvassa fel, a számmezőket, például az Olvasási sebességet, a címkéik szerint nevezi meg, és a legördülő lista nevét már nem olvassa fel kétszer.

##### Dokumentumok
* Olyan oldalak, amelyek az elrendezésükhöz táblázatot használnak, szövegként jelennek meg, így a keresés, az `Enter` és a címsorok működnek bennük.
* A számozásukat újrakezdő szólisták ugyanannyit számon minden alkalommal, az újrakezdési értéktől.
* Az OpenDocument-táblázatok fejlécsorszagaiban és sorszakaszaiban lévő sorok már nem kerülnek eldobásra.
* A DTBook-könyvek beágyazott listái megőrzik a szintjeiket.
* A sérült MOBI-fájlok már nem okoztanak összeomlást.
* Egy man oldal, amely egy nem telepített oldalra irányít, jelzi, mely oldal.
* A közép-európai vagy más nemzeti kódlapú szövegfájlok és DOS-szövegfájlok a megfelelő karakterekkel nyílnak meg, nem szavak közötti szimbólumokkal.
* Egy olyan tartalomjegyzék-bejegyzés, amelynek a horgony a címsorára esik, például egy kezdőbetűnél, a sor elejére érkezik, és a címsora úgy hangzik, ahogy a sor írva van.
* A Markdown-exportálás már nem ír üres félkövér vagy dőlt jelölőket.

##### iOS és Android
* iOS: a felolvasás már nem áll meg az első bekezdés után az iOS 27.3-ban.
* iOS: letöltött könyv bezárása után bezárva marad.
* Android: a hivatkozások, képek és táblázatok már nem kerülnek rossz helyre egy emoji után ugyanabban a sorban.
* Dokumentum eltávolítása a Legutóbbi dokumentumok listáról bezárja azt, ahogyan a Windowson.
* iOS: a VoiceOver már nem ajánlja fel kétszer az Eltávolítást a Legutóbbi dokumentumok listában, és a Szövegméret valamint a Szünet a bekezdések között a Beállításokban külön-külön egy-egy módosítható vezérlő.

##### Linux
* A Linux verzió Ubuntu 24.04-en és más, az ugyanilyen glibc-vel rendelkező rendszereken fut.
* A futó másolatnak küldött fájl azonnal megnyílik.

### 1.1-es verzió

#### Hozzáadva

##### Általános
* Magyar fordítás és felhasználói útmutató.
* Dokumentum megnyitása hivatkozásról, minden platformon. Az `F5` újra letölti.
* Az `F5` újratölti a dokumentumot.
* Az `Ctrl+1`–`Ctrl+9` az első kilenc megnyitott dokumentumra ugrást jelenti.
* A `Ctrl+Tab` és a `Ctrl+Shift+Tab` macOS és Linux rendszeren vált dokumentumok között.
* A Megnyitás párbeszédablak és az Összes dokumentum minden kiválasztott dokumentumot megnyit, mindegyiket saját lapfülön.
* Kép mentése a helyimenüből.
* Könyvjelzők és jegyzetek exportálása szövegként vagy HTML-ként.
* Naplózási szint beállítása, illetve annak megadása, hogy a Keresés kijelöli-e az egyezést.
* Az ablak billentyűparancsa bármilyen billentyű lehet, a Billentyűparancsok Rendszerszintű lapfülén állítható be.
* A Másolás bejelenti a másolt mennyiséget, és a szöveg a vágólapon marad a Paperback bezárása után.
* Minden menüelem rendelkezik a saját hozzáférési billentyűjével minden nyelvben.
* Az olvasható zip-fájl a benne lévő dokumentumok listájaként nyílhat meg.

##### Új formátumok
* Word for Windows 1 és 2, Word for DOS, Word for Mac 4 és 5, valamint a Word 6 és 95 Unicode-verziói.
* PowerPoint 95.
* Tömörített FictionBook (`.fb2.zip`).
* DAISY 3 könyvek, amelyek csak egy DTBook egy zip-fájlban, vagy csak audio tartalmúak.

##### Szövegfelismerés
* Szövegfelismerés Linuxon a Tesseract segítségével.
* Az Aktuális oldal szövegfelismerése (`Ctrl+Shift+R`) újraolvassa az aktuális oldalt, még akkor is, ha már tartalmaz szöveget.
* `Enter` egy képen felolvasja annak szövegét.
* Az felismert szöveg követi az oldal elrendezését, és megjegyzésre kerül, ezért a beszkennelt dokumentum megnyitásakor már rendelkezik szöveggel.
* A Kötegelt szövegfelismerés felülírhatja a szöveget tartalmazó oldalakat, több oldalt egyszerre olvas be, és leáll a dokumentum bezárásakor.

##### Hangoskönyvek
* Legfeljebb 4× gyorsítás mindenhol, megmarad a munkamenetek között.
* Hangerőszabályozás.

##### PDF-dokumentumok
* Új PDF-motor: gyorsabb, minden processzormag használatára képes, és nincs szükség pdfium könyvtárra.
* Címsorok megtalálása címkézetlen oldalakon, valamint jobb címek.
* Beállítás az ismétlődő oldalfejlécek és -lábjegyzetek megtartásához.

##### Egyéb dokumentumok
* Word: számozott és felsorolójeles listák, lábjegyzetek, végjegyzetek, megjegyzések, képek alt szövege, listázási funkció és a Word saját oldalai.
* OpenDocument: lábjegyzetek és megjegyzések a szöveg után.
* Címek és szerzők a dokumentum metaadataiból Word, PowerPoint, OpenDocument, RTF, Markdown és reStructuredText dokumentumokból.
* Képregények: cím, szerző, oldalak típusa és könyvjelzők a ComicInfo.xml fájlból.
* FB2: címsorok, tartalomjegyzék és külön sorokra tördelve a verssorok.
* Képek MOBI, KF8 és tömörített DAISY könyvekből menthetők és szövegfelismeréssel olvashatók.
* Dollárjelzett matematika Markdown dokumentumokban.
* Sphinx direktívák reStructuredText dokumentumokban.
* Leírás nélküli képek [Kép] formátumban jelennek meg.

##### iOS és Android
* A Language sor a Beállítások között.
* A Dokumentuminformáció megjeleníti a haladást, valamint a hangoskönyv fájlszámát és lejátszási idejét.
* A szövegmód megjegyzésre kerül.
* A keresés után folyamatos olvasás.
* iOS: szövegmód újra létrehozva VoiceOverhez. A Mindent felolvas végigmegy az egész könyvön, a rotorok az összes tartalomhoz eljutnak, a listák és táblázatok valódi listák és táblázatok, a háromujjas legyintések lapoznak, a háromujjas érintés pedig az oldalt és a százalékot adja meg.
* iOS: egy beszédhang, sebesség és hangmagasság könyvenként, az A könyv felolvasási beállításai közül.
* iOS: jelszóval védett dokumentumok.
* iOS: tömörített DAISY-könyvek és MP3 hangoskönyvek megosztása a Paperbackbe.
* iOS: az elalvási időzítő leállítja a hangoskönyveket.
* iOS: szlovák és ukrán.
* Android: a sebesség- és hangmagasságváltozások az éppen felolvasott bekezdésre vonatkoznak, és működnek a rendszer alapértelmezett motorjával.
* Android: x86_64 eszközökön fut.

##### macOS
* Univerzális alkalmazás, natív Intel és Apple Silicon processzorral működik.
* A pb a Paperbackben található.

##### pb
* Konvertálás oldalaként, egy teljes mappából, fájllistáról (`--files-from`), vagy webcímről.

#### Módosítások
* A menüsáv nyolc menüre van átszervezve.
* Az állapotsor a „Haladás" szót mutatja a „Olvasás" helyett.
* A menüparancsok bejelentik, mit tettek, ahelyett, hogy elhallgatnák őket a menü bezárásakor.
* A frissítések normálisan bezárják a Paperbacket, és az előtérbe hozzák.
* A hatalmas szövegfájlok a memória töredékével nyílnak meg, és a 4 GB-os korlát már nem létezik.
* A MOBI, Word és HTML konvertálás, a Összes keresése és az Összes dokumentum keresés gyorsabb.
* A Windows végrehajtható fájl 3 MB-kal kisebb.

#### Javított

##### Általános
* Billentyűparancs-rövidítések a Shift-et igénylő központozás billentyűzetekhez; a Billentyűparancsok beállítás hibajelzést ad a típusú billentyűkészletekhez, amelyeket az elrendezés nem tudja beírni.
* Az ablak bezárása után (`Win+D`) a fókusz visszatér a dokumentumra.
* Az összeomlik egy új dokumentumra vonatkozó könyvjelzők, a Keresés mindegyikben, valamint néhány sérült MOBI-fájl megnyitásakor.
* A reguláris kifejezéses keresés a teljes egyezést jelöli ki.
* A hangoskönyv állapotjelző sávja már nem vált az audio és szöveg haladása között.
* A szavak száma az OCR-rel felolvasott szöveget is tartalmazza.
* A beszkennelt oldalak már nem jelentik be saját képüket.
* A telepítő PATH-beállítása.
* A Linux-frissítések megtalálják a letöltéseiket, és az AppImage AppImageként frissül.
* A Word és OpenDocument fájlok megjegyzéssorát lefordítják.

##### Dokumentumok
* Windows Write-fájlok, amelyek bináris fájlként nyíltak meg.
* PDF: ismételt szöveg az oldalváltásoknál címkézett PDF-ekben, második oszlopok olvasása elsőként, elveszett szóközök és sorszöveg-kötőjelek, szöveg Type 3 betűtípusokban és tartalmi pontliderek.
* RTF: csupasz CR sorszakadások, kötőjellel kezdődő listák, szöveg az első bekezdés előtt, ékezetes és CJK szöveg, szöveg elveszett egy megjelölt fordított perjel után, és RTF mentve `.doc`-ként.
* Word és PowerPoint-fájlok sérült tárolóval, amelyeket a Word még megnyit.
* Word szöveg követett változásokban, mezőkben és táblázatcellákon.
* PowerPoint hivatkozások, csak szöveg nélküli diák és emoji.
* `<` és `&` Word-, PowerPoint- és OpenDocument-táblázatcellákon.
* Jelszóval védett OpenDocument-fájlok a jelenlegi LibreOffice-ból.
* CHM-fájlok kódoldalán, valamint HTML és DAISY-fájlok deklarált kódolásán.
* Tömörített DAISY-könyvek, amelyeknek referenciái rossz nagybetű-kisbetűt használnak, valamint DAISY 2.02-könyvek, amelyek csak egy szakasz első mondatát olvassák.
* Man-lapok, amelyek `.so`-val átirányítnak.
* Markdown frontmatter szövegként olvasva.

##### macOS
* Sorkezdetből történő navigáció, billentyűzettel történő aktiválás és másolási bejelentések.
* A VoiceOver helyimenü-parancsa megnyitja a Paperback helyimenüjét.
* A menüparancsok már nem hangzanak el afelett, amit végeznek.

##### iOS és Android
* iOS: az alkalmazás már nem záródik be a nagy könyvek visszaállítása közben.
* iOS: az utolsó olvasott fülre nyit, a fülbezárás már nem olvassa fel az előző könyvet, és a Legutóbbi dokumentumok megtartja a sorrendjét.
* iOS: a hangoskönyvek már nem kerülnek kibontásra minden indításnál.
* iOS: a beszédszótár regex szabályai támogatják a `\1` hivatkozást.
* Android: felolvasás jelszóval védett dokumentumokból.
* Android: az Előző a tetőn már nem olvassa fel újra az első bekezdést, és a szövegmód már nem ugrik a görgetéskor.
* Android: kisebb energiafogyasztás olvasás és szünet közben.

### 1.0 verzió

Az 1.0 az első kiadás mind az öt platformon: Windows, macOS, Linux, iOS és Android, az iOS és Android alkalmazások az App Store-ban és a Google Play-ben.

#### Hozzáadva

##### Általános
* Linux-támogatás AppImage vagy tar.gz formátumban, asztali integrációval, így dokumentumok nyithatók a fájlkezelőből.
* A kijelölés elejét jelölje meg az `Alt+F9` billentyűparanccsal, másolja az aktuális helyig az összeset az `Alt+F10` billentyűparanccsal, és térjen vissza a jelöléhez az `Alt+Shift+F9` billentyűparanccsal, hogy hosszú szövegrészt másolhasson anélkül, hogy végigmenjen rajta a Shift+Nyíl kombinációval. Mindhárom az **Eszközök** > **Kijelölés és másolás** alatt található.
* Az `=` billentyűparancs mostantól az oldalt is bejelenti a százalék mellett, például „15%, 30. oldal", és dokumentumok esetén, amelyeknek nincs sorszáma, marad az eddigi működés.
* Az Erről a programról ablak mostantól megjeleníti a Paperback licencét és minden fordítót.
* Ukrán fordítás.

##### Új formátumok
* Képregény-archívumok (`.cbz`).
* M4B hangoskönyvek, fejezetekre bontva.
* Kézikönyv-oldalak, `man` és BSD `mdoc` formátumban, tömörítve vagy sem.
* MP3 hangoskönyvek, fejezetekre bontva, ha a fájl tartalmaz ilyet.
* reStructuredText-dokumentumok.
* Windows Write (`.wri`) fájlok.
* WinHelp (`.hlp`) fájlok.
* Word 6 és Word 95 dokumentumok.

##### Szövegfelismerés
* A beszkennelt PDF-oldalak már felismerhetők a Windows és macOS beépített szövegfelismerésével. Az `Enter` megnyomásával felismerhet egy beszkennelt oldalt, vagy a Kötegelt szövegfelismerés (`Ctrl+Shift+O`) segítségével több oldal is feldolgozható.

##### Navigáció
* Az EPUB és HTML MathML képletek az AsciiMath-tal jelennek meg a MathCAT segítségével. Képletekben az `M` vagy a `Shift+M` segítségével navigálhat, majd az `Enter` vagy a `Space` lenyomásával megnyithatja az eredeti MathML-t a Képletnézetben.
* Egy Összes keresése gomb a Keresés párbeszédpanelen, amely felsorolja az összes olyan sort, amely tartalmaz egy találatot, így közvetlenül oda tud ugrani.
* Táblázatok, Listák és Oldalak nézet az elemlistában (`F7`).
* Az Ugrás sorra, az Ugrás oldalra és az Ugrás adott százalékra mostantól a `+n` és a `-n` megadásával az aktuális helyhez képest mozog.
* Az EPUB, MOBI és CHM könyvek, amelyeknek nincs saját címsoruk, mostantól a tartalomjegyzékükből kapnak címsor-navigációt.
* A KF8 (AZW3) könyvek mostantól támogatják a szakasz-navigációt.
* Az EPUB oldalak, amelyek csak egy képből állnak, mostantól egy sorral jelennek meg, így rá tudat landolni ahelyett, hogy egyenesen túlrepülne rajta.

##### Hangoskönyvek
* Lejátszási sebesség szabályozása, a fele sebességtől a háromszoros sebességig. Használja a `Ctrl+Shift+.` és `Ctrl+Shift+,` billentyűparancsokat, vagy az **Eszközök** menüt.
* A hangoskönyvek jegyzetei és könyvjelzői megőrzik az időpontot, amelyet beállított.
* Az előző és következő pozíció (`Alt+Left` és `Alt+Right`) mostantól hangoskönyvekben is működik.
* A hangoskönyv haladása mostantól a felvétel alapján mérhető, így az **Ugrás adott százalékra** és az állapotsor megmutatja, valójában meddig jutott el.

##### Legutóbbi dokumentumok
* Egy Lista kiürítése elem a Legutóbbi dokumentumok almenüben.

##### PDF-dokumentumok
* Olyan beállítás, amely a PDF egyes sorait elkülönítve tartja, ahelyett hogy bekezdésekbe csoportosítaná őket.
* A PDF-ekben lévő képeket és ábrákat mostantól bejelentik.
* Az olvasási struktúrát hordozó, de képeit nem címkézó PDF-ek mostantól bejelentik ezeket a képeket, ahelyett hogy teljesen kihagynák őket a könyvből.

##### Webes nézet
* Bármely dokumentum megnyitható a webes nézetben, nem csak az EPUB, HTML és Markdown.

##### Olvashatóság
* A címsorok már a szintjüknek megfelelő méretben jelennek meg, a képek és táblázatok pedig el vannak választva a körülöttük lévő szövegtől.

##### pb
* `pb --list-formats` felsorolja az összes formátumot, amelyet a pb tud olvasni.
* pb mostantól bejelenti, melyik fájlt nem tudta olvasni, és hogy miért.

#### Javítva

##### Általános
* Egy indításkor újra megnyitott könyv mostantól azonnal olvasható, nem marad néma mindaddig, amíg újra be nem zárják és meg nem nyitják.
* Egy olyan dokumentum, amelynek fájlja hiányzik, mostantól eltávolítható az Összes dokumentum listából, nem marad a listában azonban sokszor erősítene meg is.
* Javítva lett egy összeomlás a Paperback bezárásakor.
* A Paperback bezárásakor az ablak mostantól azonnal eltűnik, nem marad a képernyőn, miközben mentés folyik.
* A nagy könyvek, amelyekben kevés formázás van, mostantól körülbelül fele annyi idő alatt nyílnak meg.
* A menüből kiválasztott üzenetek, például „Ennek a dokumentumnak nincs audionarációja", mostantól nem lesznek levágva a képernyőolvasó által, mielőtt meghallotta őket.
* Egy dokumentum megnyitása mostantól nem hagyja bekapcsoltnak a Legutóbb bezárt dokumentum megnyitása lehetőséget, ha nincs mit megnyitni.
* A Paperback mostantól nem próbálkozik újra olyan dokumentumokkal a legutóbbi listáról, amelyek hiányoznak, és korlátozza a tárolt legutóbbi dokumentumok számát.
* A régi INI-beállításfájl mostantól törlésre kerül, miután áthelyezésre került az új formátumba.
* A betűtípus és szín párbeszédpanelek címei, valamint az Exportálás másként menü vietnami nyelven mostantól lefordítva vannak.
* Frissítéskor a reindított ablak mostantól az előtérbe kerül, nem marad az Alt+Tab utolsó ablakai mögött.
* A sortörés mostantól nagy dokumentumoknál azonnal érvénybe lép, ahelyett hogy az egész dokumentumot újra be kellene tölteni.

##### Navigáció
* Az `Alt+Left` mostantól arra a pozícióra megy vissza, ahonnan leugrott, nem egy régebbi pozícióra.
* A könyvjelzőhangok mostantól csak akkor játszódnak le, amikor a könyvjelzőre költözik, nem amikor a sora eléri.
* A tartalomjegyzék, az elemlista és az Ugrás párbeszédpanelek bezárása mostantól közvetlenül arra a sorra visz, ahová érkezik, ahelyett, hogy végig kellene hallgatnia, ahogy a képernyőolvasó újra felolvassa az ablakot.
* Az Ugrás sorra, az Ugrás oldalra és az Ugrás adott százalékra mostantól elutasítja a dokumentumon kívüli számokat, ahelyett, hogy csendben máshová ugrana.
* Az NVDA mostantól nem vágja le a bejelentést, ha a dokumentumnak nincsenek oldalai.
* Az OK megnyomása a tartalomjegyzékben előzetes mozgás nélkül ahhoz a bejegyzéshez megy, amely már ki volt választva.
* A tartalomjegyzék, az elemlista és a könyvjelzőlista mostantól nem lassul le és nem fagy le több ezer bejegyzéses könyveknél.
* A felfelé és a lefelé nyíl mostantól az oszlopukat dokumentumonként megjegyzi, ahelyett, hogy füleket váltva vinné tovább.

##### Hangoskönyvek
* Az audionarráció lejátszása most a macOS-en a `Control+Space` billentyűparancsot használja, mivel a `Command+Space` a Spotlighthoz tartozik.

##### PDF-dokumentumok
* Kijavítva az Apple Pages alkalmazásból exportált PDF-fájlok egyszerű szövegként való beolvasása, amelyeknél az írásban megadott címsorok és listák nem jelenhettek meg.
* Kijavítva az a hiba, hogy a PDF-bekezdések és címsorok minden sornál szétestek, és a szavak szóköz helyein széthasadtak.
* Kijavítva, hogy a PDF-számozott címsorok összefolytak egy címsorrá.
* Kijavítva az a probléma, hogy a szerkezeti fa által nem nyíló szövegű PDF-fájlok üresen nyíltak meg.
* Az egyenlő szélességű betűtípussal (például kód) szedett sorok többé nem egyesülnek bekezdésekké.
* Az oldalfejlécek és -láblécek többé nem kerülnek bejelentésre a címkézetlen PDF-fájlok minden lapján.
* Az oldalfejléceket és -lábléce­ket sima szövegként megjelölő PDF-fájlok többé nem ismételik meg a címet és az oldalszámot két bekezdés között minden lapon.
* A PDF-fájlok mostantól a valódi címüket jelenítik meg, nem a fájl nevét.

##### MOBI/AZW3 e-könyvek
* A nagy MOBI e-könyvek már nem fogynak ki a memóriából, és nem kerülnek levágatásra 20 MB után.
* A MOBI és AZW3 e-könyvek mostantól sokkal gyorsabban nyílnak meg.
* Rögzítve: a MOBI e-könyvek már nem veszítik el a fejezet listájukat.
* Rögzítve: az olyan helyeken, ahol a MOBI e-könyvek egyik rekordból a másikba lépnek, korábban zavaros szöveg jelent meg.

##### Webes nézet
* A webes nézet már nem tölt be egyszerre egy nagy könyv egészét.
* A webes nézet mostantól teljes dokumentumokat jelenít meg, amikor az olvasó azokat teljesen megjeleníti, nem csak egy szeletüket.

##### Egyéb formátumok
* A windows-1251 kódolásban írt FictionBook (.fb2) könyvek, amelyek közül a legtöbb ezt használja, most megnyílnak, ahelyett, hogy olvasási hibaként jellennének meg.
* Az olyan FictionBook könyvek, amelyek olyan névteret vagy HTML-entitást használnak, amelyeket soha nem deklaráltak, most megnyílnak, ahelyett, hogy töröttek lenne elutasítva.
* A régebbi kódolásokkal írt könyvek most sokkal gyorsabban nyílnak meg.
* Javítva néhány kínai szövegfájl, amely összevisszaként nyíltak meg.
* A jelszóval védett OpenDocument-fájlok most megkérdezik a jelszót, ahelyett, hogy töröttek lenne jelezve.
* A jelszóval védett régebbi PowerPoint-fájlok most megnyílnak, és a régebbi PowerPoint-diák már nem veszítik el a szöveget.
* Az `.rtf` kiterjesztéssel mentett egyszerű szövegfájlok most szövegként nyílnak meg, ahelyett, hogy hibával meghiúsulnának.
* Az RTF-vezérlőszavak már nem jelennek meg szövegként.

#### iOS és Android

Az iOS és Android alkalmazások minden formátumot megnyitnak, amelyet az asztali verzió is támogat, és ezenkívül az alábbiak közül:

* Felolvasás a választott beszédhanggal, sebességgel és hangmagassággal; beszédsebesség-vezérlő közvetlenül az olvasási sávon; valamint választható szünet a bekezdések között.
* DAISY, M4B és MP3 hangoskönyvek lejátszása, amely a háttérben és a zárolási képernyőről is folytatódik.
* Navigáció címsorok, oldalak, hivatkozások, táblázatok, listák és egyebek alapján az olvasási sávról, valamint a tartalomjegyzék és a keresés.
* Elalvási időzítő, szavak száma és dokumentumexportálás, valamint szövegfelolvasási szótár iOS-en. iOS-en az exportálás a megosztási panelen keresztül történik, így egy könyv átkerülhet másik alkalmazásba vagy a Fájlokba, másik formátumban vagy pontosan úgy, ahogy van.
* Szövegméret, térköz és nagykontrasztos szöveg beállítások.
* Az asztali verzióval egyező billentyűparancsok.

### 0.9.2 verzió
* A hangoskönyvek már nem okoznak a képernyőolvasónak, hogy szóközök sorozatát olvassa fel, amikor a szövegmezőre fókuszál.
* A hangoskönyvek mostantól a fájl nevét jelzik, amikor szakaszonként lépkedel a köztük.
* A hangoskönyvek mostantól a valódi hosszukat jelzik, ahelyett hogy azt állítanák, hogy benne lévő minden fájl 24 órásnak futamidejű.
* A Webes nézet Escape-pel való bezárása már nem dob fel hibakeresési értesítést, miután követtél egy hivatkozást belül.
* Az Az összes kijelölése után történő másolás most az egész dokumentumot adja meg, ahelyett hogy csak az éppen betöltött részét.
* A keresés mostantól közvetlenül az oldalra megy, amelyet talált, ahelyett hogy a képernyőolvasóval újra végigolvasatná az ablakot, miközben a fókusz visszatér a könyvre.
* Az EPUB-ok, amelyek egy eltévedt ZIP64 blokkot hordoznak, már nem utasítanak vissza „Érvénytelen helyi fájlfejléc" hibával való megnyitáskor.
* A hosszú dokumentumok már nem mennek vissza az elejükre, miközben egy képernyőolvasó folyamatosan olvas bennük.
* A Webes nézet hivatkozásai mostantól az általuk mutatott szakaszra visznek, ahelyett hogy „Fájl nem található" hibával kudarcot vallana.
* Az automatikus „Dokumentum újra lett töltve" bejelentés már nem szakítja meg a képernyőolvasót a mondat közepén, helyette megvárja, hogy befejezze azt, amit mondott.
* A Beállítások párbeszédablak Általános lapja mostantól a képernyőn megjelenő sorrendben tab-ozza végig a beállításokat, az Ellenőrzés frissítésekre beállítás után közvetlenül az adatcsatorna-beállítás.
* A Windows mostantól mindig „Paperback" nevet jeleníti meg a Megnyitás ezzel menüben, ahelyett hogy a program teljes szlogenjét.
* A Szavak száma és Dokumentuminformáció mostantól azt mutatja, hogy egy hangoskönyv hány fájlt tartalmaz, és összesen milyen hosszú.

### 0.9.1-es verzió
* A **Könyvjelzők és jegyzet hangok** mostantól macOS-en is lejátszódnak.
* A DAISY-könyvek mostantól macOS-en lejátszják az audiót, ahelyett hogy megnyílnának és némán követnék az idővonalat.
* Kijavítva, hogy a görbe idézőjelek, gondolatjelek és hasonló karakterek eltűntek az RTF-dokumentumokból, és eltűnésükkel összefolytak a környező szavak.
* Kijavítva, hogy az RTF-képek nyers adatai zavaros szövegként szivárogtak ki a dokumentumba.
* Kijavítva, hogy a **Legutóbbi dokumentumok** almenüje elavult bejegyzéseket tartotta, amíg valami más nem indította el az újraépítést.
* A billentyűparancsok mostantól minden fordításban vissza vannak, így az orosz menüknek is van billentyűzetről való hozzáférése.
* A nagy CHM-dokumentumok mostantól akár hétszer gyorsabban nyílnak meg.
* A megnyitott dokumentumok mostantól regisztrálva vannak a Windows-on, így megjelennek a tálca ugrási listájában és a Start-menü legutóbbi listájában.
* Az **Beállítások** nevet kapta, mely egyezik a mobilalkalmazásokkal és a macOS-en a platformkonvencióval.
* A Paperback mostantól megjegyzi az ablak pozícióját, méretét és maximalizált állapotát a futások között.
* A többes számú formák mostantól lefordítódnak, így a dolgokat számlálást végző üzenetek helyesen olvasódnak az olyan nyelveken, amelyeknek több form kell.
* A DAISY-könyv ncc.html fájljának kiválasztása mostantól a teljes hangoskönyvet nyitja meg, nem csak a szövegét.
* A **Billentyűparancsok testreszabása** párbeszédpanel műveleti nevei mostantól fordíthatók.
* A dokumentum címe mostantól elsőként jelenik meg a címsávban, így a megnyitott könyvek megkülönböztethetők a tálcán és az Alt+Tab-ban.
* A frissítési párbeszédpanel mostantól lefordított.

### 0.9.0 verzió

#### Hozzáadva

##### Általános
* A `pb` nevű parancssoros eszköz, amely a Paperback által támogatott formátumok gyors konvertálásához használható HTML-ként, Markdownként vagy egyszerű szövegként.
* Az a beállítás, hogy az egyéb programok által lemezre módosított dokumentumokat újra lehessen tölteni.
* A Forrás megtekintése lehetőség, amely egy dokumentum forrását új lapon nyitja meg, hasznos például a Markdown szerkesztéséhez.
* A dokumentum szövege mostantól lapozható, így több millió szót tartalmazó könyveket is csak pár másodperc alatt lehet betölteni. Kérjük, jelentsen be minden furcsaságot, amelyet ezzel kapcsolatban talál.

##### Platformtámogatás
* ARM64 Windows-támogatás!
* Natív macOS-támogatás!
* Teljes képernyő be- és kikapcsolása.

##### Összes dokumentum párbeszédpanel
* Egy megkeresési gomb a hiányzó könyvek megkereséséhez, ha az elérési útjuk megváltozott.
* Egy állapotszűrő és állapotsor, amellyel szűrheti a dokumentumok állapota alapján, és láthatja, hány dokumentum jelenik meg és van kijelölve.
* A `Ctrl+Shift+A` billentyűparancs az összes dokumentum kijelölésének feloldásához.

##### Beállítások és olvashatóság
* Az olvashatóság lap a következő beállításokkal:
    * Sortörés (az Általánosból áthelyezve);
    * Táblázatok megjelenítése a szövegben (az ebben a verzióban új, lásd alább);
    * Betűtípus;
    * Háttérszín;
    * Sorköz;
    * Bekezdésköz;
    * Betűköz;
    * Szöveg igazítása.
* A sortörés menüelem és az ehhez tartozó billentyűparancs.
* Be- és kikapcsolható lehetőség a táblázatok megjelenítésének meghatározásához, és a táblázatok egységes megjelenítése a dokumentumok között.

##### Navigáció
* Tárolo alapján történő navigáció támogatása.
* Lehetőség arra, hogy a kurzor automatikusan a sor elejére lépjen a sorok közötti navigáció során, hasonlóan a képernyőolvasók böngészési módjához.
* Az `=` billentyűparancs a dokumentumban az aktuális százalék bejelentésére.

##### Könyvjelzők
* Ideiglenes könyvjelzők: dokumentumonként egy lehet, és megmaradnak. A beállításához használja a perjel billentyűt, az ugráshoz pedig a fordított perjel billentyűt.

##### Szavak száma
* Becsült olvasási idő a szavak száma párbeszédben, valamint az olvasási sebesség beállításának lehetősége, hogy ez a mutató ténylegesen hasznos legyen.
* Ha a szavak száma párbeszéd megnyitásakor aktív kijelölés van, akkor megjelenik, hány szót jelölt ki.

##### Billentyűparancsok
* Lehetőség az alkalmazás minden billentyűparancsának testreszabására egy egyszerű párbeszédablak segítségével.
* Konfigurálható billentyűparancs a Paperback rendszertálcából való visszaállításához.

##### Nyelvek
* Holland, finn és lengyel.

##### Exportálás
* Az exportálás menüpont kibővült, így HTML-be és Markdownba, valamint egyszerű szövegbe lehet exportálni.

##### Frissítés
* A frissítés folyamatban van párbeszédpanel Mégse gombjának funkciója javítva.
* A frissítő mostantól ellenőrzi, hogy a letöltött fájl nem lett-e módosítva.

##### Webes nézet
* A webes nézet most az aktuális olvasási pozícióban nyílik meg.

##### DAISY-könyvek
* DAISY 2.0 könyvek támogatása.
* DAISY 2.02 audiolejátszás támogatása.

##### Hangoskönyvek
* A hangoskönyvek lejátszásának lehetősége, jelenleg a DAISY hangos formátumot (beleértve a DAISY hangos + szöveg kombinációt) és a hangfájlok ZIP-archívumait támogatja.
* Billentyűparancsok és menüelemek a narráció lejátszásához/szünetelteteéséhez, az előretekeréshez és visszatekeréshez, valamint a léptetési időegység beállításához.
* Lehetőségek az olvasási kurzor audiólejátszáshoz való szinkronizálásához, a léptetési időegység beállításához, valamint annak kiválasztásához, hogy a fejezet vége után történő tekerés folytatódjon-e a következő fejezetben.

##### CHM-dokumentumok
* Listák, listaelemek, ábrák és képek támogatása.

##### PowerPoint
* A PowerPoint dokumentumok már támogatják a táblákat.

#### Javított

##### Általános
* Az örökölt CJK kódolásokkal, például GBK, Big5 és Shift_JIS formátumokkal kódolt dokumentumok mostantól helyesen jelennek meg a mojibake-szövegesség helyett.
* A „Legutóbb bezárt dokumentum megnyitása" már nem próbálja meg újra megnyitni a csomagolt readme fájlt.
* A kijelölt lap mostantól megfelelően fókuszálódik a Paperback újraindítása után.
* A Paperback Windows-hálózati meghajtókon lévő fájlok kezelése: a mappa-megjelenítés megnyomásakor most megfelelően fókuszálódik a fájl a hálózati tárolóban, és az útvonalak már nem tartalmaznak furcsa karaktereket.
* A .paperback fájlokat mostantól nem kényszerítik be a dokumentum-helyreállítás során; helyette megerősítést kérnek, ha egyet találnak.
* A mappában lévő mappa megnyitása mostantól megfelelően fókuszálja a fájlt az intézőben.
* A readme megnyitása mostantól tiszteletben tartja a kijelölt nyelvet.
* A Paperback felhasználói felülete mostantól megfelelően méretez a nagy DPI-s kijelzőkön.
* A menü mostantól megfelelően frissül, és a fókusz a szövegvezérlőre kerül, amikor megnyitja a súgót a Paperbackben.
* Windowson egy sokkal biztonságosabb IPC-módszerre váltott.
* Az aktív dokumentum címe mostantól felolvasódik a lapok közötti váltáskor.
* Csökkentett memóriahasználat nagy dokumentumokon a belső karakterenkénti indextáblázatok méretének felezésével.

##### Összes dokumentum párbeszédpanel
* Az Escape billentyű nem zárja be a Dokumentuminformáció és az Összes dokumentum párbeszédpaneleket.
* A címsor nem frissül a dokumentum bezárása után az összes dokumentum párbeszédpanelből.
* A Readme.html már nem kerül hozzáadásra az összes dokumentum listájához, amikor a Shift+F1 billentyűparanccsal nyitja meg.
* A dokumentumok legutóbbi listából való eltávolítása már bezárja az aktív lapot is.
* A keresőszűrő megmarad a dokumentum eltávolítása után.

##### Navigáció
* Oldalnavigáció helytelen sornövényzetet jelez bizonyos helyzetekben.
* Az Ugrás sorra, Ugrás oldalra és Ugrás adott százalékra a kurzort helytelen pozícióba helyezi nagy dokumentumokban.
* A Keresés és Következő keresése nem tartja tiszteletben a betöltött dokumentumablakot nagy dokumentumokban.

##### Könyvjelzők
* A „Könyvjelzők és jegyzet hangok" beállítás mostantól megfelelően működik: a hangok csak akkor szólalnak meg, ha egy könyvjelzővel vagy jegyzettel rendelkező szóra navigál.

##### Olvashatóság
* A sortörés alkalmazása az dokumentum elejére visz.

##### Webes nézet
* A webview-párbeszédpanel nem átméretezhető és nagyon kis kezdeti mérettel jelenik meg.
* A képek mostantól megfelelően megjelennek a beágyazott webview-ban.

##### Frissítő
* A frissítő mostantól helyesen megjeleníti a markdown kódcímkék tartalmát a kiadási megjegyzésekben.

##### DAISY-könyvek
* A DAISY-könyvek helytelen információt jelenítik meg az állapotsorban.
* DAISY-könyvek betöltése hibás kódolási nyilatkozatokkal.

##### RTF-dokumentumok
* RTF-dokumentumok elemzése nem latin karaktereket tartalmazó szöveggel.
* RTF `\pict` csoportok, így a beágyazott képadatok már nem kerülnek be a dokumentum szövegébe.

##### Mobi/AZW3 e-könyvek
* A Mobi e-könyvek filepos-horgonyai HTML-címkéket szétválasztanak és szemetet helyeznek el a könyv szövegében.
* Hivatkozások az örökölt Mobi e-könyvekben.
* Jelentősen javított AZW3-elemzés.

##### Word-dokumentumok
* Olyan Word-dokumentumok, amelyekben a területi beállításokhoz kötött stílusnevek nem jelenítik meg megfelelően a címsorokat.

##### HTML/XHTML dokumentumok
* A `dl`, `dt` és `dd` elemek nem hoznak létre sortöréseket XHTML-dokumentumokban.

##### PDF-dokumentumok
* A Paperback mostantól egyszerű szövegkivonást használ helytelenül megjelölt PDF-ekhez.
* A PDF-dokumentumok már nem esnek össze, ha a címük és/vagy könyvjelzőjük vezérlőkaraktereket tartalmaz.

### 0.8.5-ös verzió
* Az EPUB-könyvekhez oldaltámogatás adódott.
* Támogatás hozzáadva a titkosított Microsoft Office-dokumentumokhoz. Jelenleg a régi Word, a modern Word és a modern PowerPoint támogatott, a régi PowerPoint később várható.
* Régi Microsoft Word-dokumentumokhoz támogatás adódott!
* Támogatás hozzáadva a régi PowerPoint-bemutatókhoz!
* MOBI és AZW3 formátumú könyvekhez támogatás adódott!
* Felcímkézett PDF-fájlokhoz támogatás adódott!
* `Ctrl+Q` billentyűparancs adódott az alkalmazás bezárásához.
* A Bookshare-ból származó tömörített könyvekhez támogatás adódott (DAISY és Word egyaránt)!
* A beágyazott képekhez tartozó helyettesítő szöveg mostantól megfelelően jelenik meg.
* A CHM-dokumentumok mostantól megfelelően támogatják a belső hivatkozások navigációját.
* Az oldalra ugrás már nem 1-gyel eltolódott.
* Az Escape-billentyű mostantól megfelelően működik a megnyitás párbeszédablak bezárásához.
* Az olvasó helyi menüje mostantól megjelenik a jobb klikk vagy az Applications-billentyű lenyomásakor.
* A parancssorból megnyitott dokumentumok közül a helytelen dokumentum már nem kerül fókuszba.
* Az csak képet tartalmazó PDF-fájlok ismét felismerik és értesítik erről.
* Lehetséges az összes képen és ábrán navigálni a `G`/`Shift+G` és `F`/`Shift+F` billentyűkkel.
* A Paperback mostantól tiszteletben tartja az alkalmazás sötét mód beállítását.
* A DAISY XML-támogatás eltávolítva, mivel már nem szükséges.
* Visszaváltás a natív Win32 első betűs navigációra a tartalomjegyzék fájában.
* A hibabetöltési párbeszédablak mostantól részletesebb hibaüzeneteket jelenít meg.
* A webes nézet mostantól sokkal gyorsabban és simábban nyílik meg.

### 0.8.2-es verzió
* Oldalszámozási támogatás került az RTF-dokumentumokhoz!
* Kijavítva egy hiba, amelyet az weboldalnézet megnyitásakor az EPUB-ban lévő külső hivatkozások automatikus aktiválása okozott.
* Kijavítva egy hiba, amelyet az RTF-feldolgozó ritka esetben a szavak közötti szóköz hiánya okozott.
* Kijavítva, hogy a bekezdések több rövid sorra oszlottak egyes PDF-dokumentumokban.
* A PDF-dokumentumok már támogatják az alapvető hivatkozás- és címsornavigációt!
* Az RTF-tabulátorok és soremelések mostantól pontosan úgy jelennek meg, ahogyan a dokumentumban szerepelnek.
* Visszatértünk az ismert és jól bevált pdfium könyvtárra a PDF-ek feldolgozásához, így a PDF-megjelenítés ismét sokkal megbízhatóbb lett.

### 0.8.1 verzió
* Hozzáadva a `Ctrl+Shift+T` billentyűparancs a legutóbb bezárt dokumentum megnyitásához.
* Az Összes dokumentum párbeszédablak mostantól támogatja több dokumentum egyidejű megnyitásához való kiválasztását.
* Javítva néhány hiba az RTF-elemzőben.
* Javítva, hogy nem-ASCII karaktereket tartalmazó fájlútvonalak (például bosnyák š, č, ć, ž) megromlottak egy második Paperback-példányon keresztül történő fájlmegnyitáskor.
* Javítva, hogy a PDF-szöveg rossz sorrendben hangzott el, és helytelen térköz volt a nagybetűs szavak körül.
* Javítva, hogy lassú volt a dokumentumok betöltése nagyméretű fájlok megnyitásakor.
* Javítva a Igen/Nem gombok lokalizációja a megerősítési párbeszédablakokban.

### 0.8.0-s verzió
* Japán, egyszerűsített kínai és vietnami fordítások kerültek hozzáadásra!
* Hozzáadott automatikus frissítő, amely mostantól lecseréli a Paperback jelenleg telepített verzióját, ahelyett hogy csak letöltené az új verziót!
* Hozzáadott opcionális hangfeedback a könyvjelzőhöz vagy jegyzethez éréskor, köszönet Andre Louisnak a hangokért!
* Hozzáadott RTF-dokumentum-támogatás!
* Hozzáadott DAISY XML-dokumentumok támogatása.
* Hozzáadott Flat Open Document Text fájlok támogatása!
* Hozzáadott Flat Open Document bemutatók támogatása!
* Hozzáadott elválasztók támogatása az s és `Shift+S` billentyűkkel.
* A 300 karakternél nagyobb mozgások mostantól automatikusan hozzáadódnak a navigációs előzményekhez.
* Kijavítva a Paperback ablakának helyreállítása a rendszertálcáról.
* Kijavítva, hogy a Markdown-dokumentumok nyers szöveg helyett renderelt HTML-t jelenítsenek meg a Webes nézetben.
* Kijavítva, hogy a táblázatok nem jelennek meg megfelelően a Markdown-fájlokban.
* A csak képet tartalmazó PDF-ek mostantól figyelmeztetést jelenítenek meg, ha megpróbálnak betölteni egyet.
* A verziós információ megfelelően beágyazódik a Paperback végrehajtható fájljában.
* Az Beállítások párbeszédpanel fülekre lett felosztva a könnyebb használat és navigáció érdekében.
* Átváltás a Hayro PDF-elemzésre, ami nagyobb megbízhatóságot, sebességet és kevesebb DLL-t eredményez.
* Az egész alkalmazást átírták Rustba. Az új kódbázis biztonságosabb, gyorsabban tölt be dokumentumokat, és könnyebb karbantartani és bővíteni.
* A szövegvezérlő helyi menüje mostantól az olvasóspecifikus műveleteket fogja tartalmazni az olyan általános elemek helyett, mint a kivágás és beillesztés.

### 0.7.0 verzió
* Táblázattámogatás hozzáadva HTML és XHTML-alapú dokumentumokhoz! A táblázatok között a T és a Shift+T billentyűvel lehet navigálni, az Enter billentyű megnyomásával pedig meg lehet tekinteni azokat webes nézetben.
* Alapszintű webes megjelenítési funkció hozzáadva! A Ctrl+Shift+V billentyűparancs megnyomásával megnyitható a dokumentum aktuális szakasza webes megjelenítőben, hasznos az olyan tartalomhoz, mint az összetett formázás vagy a kódmintaek.
* Orosz fordítás hozzáadva, köszönet Ruslan Gulmagemedovnak!
* A Összes eltávolítása gomb hozzáadva az Összes dokumentum párbeszédablakhoz.
* A verzióellenőrzés mostantól megjeleníti a kibocsátási megjegyzéseket, amikor új verzió érhető el.
* Az ablak rendszertálcából való visszaállítása kijavítva.
* Igen/Nem gomb fordításai kijavítva a megerősítő párbeszédablakokban.
* Konfigurációk betöltésének javítása, amikor rendszergazdaként fut az alkalmazás.
* Megjegyzések kezelésének javítása XML és HTML dokumentumokban.
* Tartalomjegyzék-elemzés kijavítva az Epub 2 könyvekhez.
* Az a navigálás kijavítva a tartalomjegyzékben lévő következő olyan elemhez, amely ugyanezzel a betűvel kezdődik.
* A keresés párbeszédablakok nem felolvasott rendesen a következő/előző gombokkal.
* Az EPUB tartalomjegyzéke már nem dob olyan helyre téged, amit nem szándékosan.
* Az XML, HTML és pre címkékben lévő különféle szóköz-kezelési problémák kijavítva.
* Az egy pozícióval eltolt hiba kijavítva a hivatkozások közötti navigálásban.
* Néhány könyv végén maradt szóköz kijavítva.
* Különféle elemzési problémák kijavítva.
* A könyvjelzővel kapcsolatos menüelemek és az elemlista mostantól megfelelően le vannak tiltva, ha nincs nyitott dokumentum.
* A lista kezelésének javítása különféle dokumentumformátumok esetén.
* A fordítási munkafolyamat javítása a közreműködők számára.
* Számos belső átszervezés: az alkalmazás üzleti logikájának nagy része a C++-ból a Rustba kerül a jobb teljesítmény és karbantarthatóság érdekében.

### 0.6.1-es verzió
* Jelszóval védett PDF-fájlok támogatása!
* Hozzáadva egy nagyon alapvető funkció az előző/következő pozícióba való visszatéréshez. Ha `Enter` billentyűvel egy belső hivatkozásra rálépve az azt a pozíciót megjegyzi, és az `Alt+Balra/Jobbra nyíl` billentyűkkel lehet rá visszatérni.
* Hozzáadva egy elemlista! Jelenleg csak a dokumentum összes címsorának egy fáját vagy egy hivatkozáslista tartalmazza, de a jövőben terv van a bővítésre.
* Hozzáadva egy beállítás, amellyel alapértelmezésben maximalizált módban indítható a Paperback.
* Javítva, hogy az egyes EPUB-dokumentumok hivatkozásai nem működtek megfelelően.
* Javítva az EPUB tartalomjegyzékek relatív útvonalakkal való feldolgozása.
* Javítva, hogy egyes EPUB-dokumentumok nem mutattak címet vagy szerzőt.
* Javítva, hogy egyes EPUB-fejezetek címei nem jelentek meg megfelelően a tartalomjegyzék párbeszédablakban.
* Javítva, hogy a szóköz billentyűvel nem lehetett aktiválni az OK/Mégse gombokat a tartalomjegyzék párbeszédablakban.
* Javított a Word-dokumentumok címsorainak kezelésén.
* Felolvasott visszajelzést fog kapni, ha az előzőleg megnyitott dokumentumok listája üres, amikor megpróbálja megnyitni a párbeszédablakot.

### 0.6.0-s verzió
* Az Ugrás menü kompaktabb formához egy új beállítás került az Beállítások párbeszédpanelbe, alapértelmezés szerint be van jelölve.
* Hozzáadva egy beállítás, amely lehetővé teszi a szerkezeti elemek szerinti navigálás körbefordulását.
* Az Eszközök menühez bekerült egy új lehetőség az aktuálisan fókuszban lévő dokumentum tartalmazó mappájának megnyitásához.
* Implementálva lett egy meglehetősen egyszerű, de nagyon hatékony frissítési rendszer.
* Hozzáadva egy alapvető elalvási időzítő funkció, amely a `Ctrl+Shift+S` billentyűparanccsal érhető el.
* Implementálva lett az FB2 e-könyvek elemzésének támogatása!
* Implementálva lett az OpenDocument prezentációk elemzésének támogatása!
* Implementálva lett az OpenDocument Text fájlok elemzésének támogatása!
* A könyvjelzők most már használhatók egy teljes sor megjelöléséhez, vagy csak adott szöveg megjelöléséhez. Ha nincs kijelölés aktív, amikor könyvjelzőt helyez el, a viselkedés a 0.6 előtti verzióhoz hasonló lesz, és a teljes sort jelöli meg. Ha azonban kijelöl szöveget, csak az jelenik meg a könyvjelzőben.
* A könyvjelzőkhöz mostantól opcionálisan szöveges jegyzeteket lehet csatolni! A jegyzeteket tartalmazó könyvjelzők között az N és a `Shift+N` billentyűparanccsal navigálhat, vagy az `Ugrás...` párbeszédpanelt előhozhatja az összes könyvjelzővel, csak a jegyzetekkel vagy csak nem-jegyzeteket tartalmazó könyvjelzőkkel az adott billentyűparancsokkal.
* A Könyvjelzők és jegyzetek párbeszédpanelen a könyvjelzők már nem rendelkeznek az irritáló „könyvjelző x" előtaggal.
* Az XML-nek álcázott HTML-tartalmú Epub-könyvek mostantól megfelelően kezelhetők.
* A nagy Markdown-dokumentumok betöltésének hibája kijavítva.
* A táblázatjegyzék fastruktúrában a szóköz megnyomásának hibája kijavítva, amely az OK gombot aktiválta.
* A szóközkezelés hibája kijavítva a pre címkék elején mind HTML, mind XHTML dokumentumokban.
* A szöveggomb nem nyeri vissza a fókuszt hibája kijavítva, amikor visszatér a Paperback ablakához.
* Az adott százalékra történő ugrás párbeszédpanelen a szövegmezőnek a csúszka értékét nem frissítő hibája kijavítva.
* Az egyéni HTML-azonosítók Markdown-dokumentumokban való megjelenítésének hibája kijavítva.
* A Markdown-kódblokkokon belüli HTML mostantól megfelelően jelenik meg.
* Ha egy parancssor-paraméteres könyvet tölt be, miközben már egy Paperback-példány fut, már nem kap hibaüzenetet, ha dokumentuma betöltése több mint 5 másodpercig tart.
* Ha rendszergazdaként futtatja a Paperbackot, a beállítások mostantól megfelelően betöltve és elmentve lesznek.
* Lehetőség van arra, hogy közvetlenül a Könyvjelzők és jegyzetek párbeszédpanelből töröljön egy könyvjelzőt.
* Lehetőség van az adott dokumentum könyvjelzőinek és olvasási pozíciójának importálására és exportálására. A generált fájl a fájl neve után egy .paperback kiterjesztéssel van elnevezve. Ha egy ilyen fájl az ugyanabban a könyvtárban található, mint egy fájl a betöltéskor, automatikusan betöltve lesz. Ellenkező esetben manuálisan importálhatja azokat az Eszközök menü egyik elemével.
* A dokumentumon belüli hivatkozások mostantól teljes mértékben támogatottak! A `k` és a `Shift+K` billentyűparanccsal előre és hátra haladhat, és az `Enter` megnyomásával megnyithat/aktiválhat egy hivatkozást.
* Számos belső átalakítás, amely az alkalmazást gyorsabbá és a bináris fájlt kisebbé teszi.
* A Markdown-tartalom mostantól előfeldolgozva lesz a CommonMark-kompatibilitás biztosítása érdekében, még a megjelenítés előtt.
* A listák és azok elemei szerinti navigálás mostantól teljes mértékben támogatott! Használja az `L` és a `Shift+L` billentyűparancsot a listák közötti mozgáshoz, és az `I` és a `Shift+I` billentyűparancsot a listaelem közötti mozgáshoz.
* A numerikus billentyűzet Delete billentyűje mostantól a normál Delete mellett is működik a dokumentumok eltávolításához a lap sávjáról.
* A Paperback mostantól opcionálisan lekicsinyíthető a rendszertálcájára! Ez a beállítás alapértelmezés szerint ki van kapcsolva, de ha bekapcsolja, a rendszer menü lekicsinyítési lehetősége a Paperbackot a tálcájára helyezi, ahol a megjelenített ikonra kattintva visszaállítható.
* A Paperback mostantól teljesen lefordítható! A jelenleg támogatott nyelvek listája meglehetősen kicsi, de folyamatosan bővül!
* A Paperbacknek mostantól van egy hivatalos weboldala: [paperback.dev](https://paperback.dev)!
* A PPTX-dokumentumok mostantól alapvető tartalomjegyzéket mutatnak, amely az összes diaot tartalmazza.
* A megnyitott dokumentum teljes elérési útja mostantól a Dokumentuminformáció párbeszédpanelen jelenik meg.
* A telepítő mostantól lehetőséget nyújt a readme megtekintésére a böngészőben a telepítés után.
* A legutóbbi dokumentumok listája drasztikusan kibővült! Ahelyett, hogy egyszerűen az utolsó 10 megnyitott dokumentumot mutatná, mostantól testre szabható számú dokumentumot jelenít meg, a többi eddig megnyitott dokumentum egy kis párbeszédpanelen keresztül érhető el.
* Számos apró javítás a teljes elemzőkön, beleértve egy üres sor beszúrását a PPTX-prezentációk diái között, a sortörés-kezelés javítása a Word-dokumentumok bekezdésein belül, valamint felsoroláspontok hozzáadása a listaelem kezeléshez.

### 0.5.0-s verzió
* Támogatás a Microsoft Word-dokumentumokhoz!
* Támogatás a PowerPoint-prezentációkhoz!
* Korrigálva bizonyos menüelemek lezárása, ha nincsenek megnyitott dokumentumok.
* Korrigálva az Ugrás adott százalékra csúszka tájolása.
* Korrigálva az EPUB-könyvek tartalomjegyzéke URL-kódolt fájlútvonalakkal és/vagy töredékazonosítókkal.
* Korrigálva a szóköz eltávolítása az XHTML címsorokból szokatlan módokon.
* Korrigálva a szóközkezelés az egymásba ágyazott pre címkéken belül HTML-dokumentumokban.
* HTML- és Markdown-dokumentumok mostantól támogatják a tartalomjegyzék funkciót! HTML/Markdown-dokumentum betöltésekor a Paperback létrehozza a saját tartalomjegyzékét a dokumentumban szereplő címsorok szerkezetéből, és megjeleníti azt a `ctrl+t` párbeszédben.
* HTML-dokumentumoknak mostantól a title címkében beállított cím lesz, ha létezik. Ellenkező esetben a fájlnév kiterjesztés nélkül lesz használva.
* Váltás az UniversalSpeechről egy élő régió használatára a beszéd jelentéséhez. Ez azt jelenti, hogy nem kerülnek képernyőolvasó DLL-ek a program mellé, és több képernyőolvasó lesz támogatott, például a Microsoft Narrator.
* Zip-könyvtárak váltása az EPUB-könyvek szélesebb skálájának megnyitásához.
* Az a párbeszéd, amely arra kérdez, hogy dokumentumot egyszerű szövegként szeretné-e megnyitni, teljesen újra lett dolgozva, és mostantól lehetővé teszi a dokumentum egyszerű szövegként, HTML-ként vagy Markdownként való megnyitását.
* Az Ugrás adott százalékra párbeszéd mostantól egy szövegmezőt is tartalmaz, amely lehetővé teszi, hogy manuálisan megadjon egy százalékot, amelyre szeretne ugrani.
* A HTML-elemzőszer mostantól felismeri a dd, dt és dl elemeket lista elemekként.
* Az EPUB-könyvek tartalomjegyzéke mostantól pontosan marad meg.
* Az Unicode nem törhető szóköz mostantól figyelembe vehető az üres sorok eltávolításakor.
* Az ismeretlen fájl megnyitása már nem kérdez rá minden alkalommal, csak az első alkalommal.

### 0.4.1-es verzió
* Az installálóhoz hozzáadtunk egy opcionális Start menü ikont.
* A tartalomjegyzék mostantól tisztább lesz néhány esetben, például ha egy szülő- és gyermekeleme ugyanazzal a szöveggel szerepel ugyanazon a helyen, csak a szülőelemet fogja látni.
* Javítottuk a tartalomjegyzéket bizonyos CHM-dokumentumokban.
* Javítottuk a tartalomjegyzéket az Epub 3 könyvekben, amelyek abszolút elérési utakkal rendelkeznek.
* A CHM-dokumentumok mostantól a metaadatfájlban beállított címet fogják megjeleníteni.

### 0.4.0 verzió
* CHM-fájltámogatás hozzáadva!
* Könyvjelzőtámogatás hozzáadva! Tetszőleges számú könyvjelzőt lehet beállítani tetszőleges számú dokumentumban. Közöttük a b és shift+b billentyűkkel lehet előre és hátra lépkedni, control+shift+b billentyűkkel lehet beállítani egyet, és control+b billentyűkkel lehet megjeleníteni egy párbeszédpanelt, amellyel adott könyvjelzőre lehet ugrani.
* Az hordozható zip-fájl mellett telepítőprogram is hozzáadva! A telepítő a Paperbacket a Program Files mappájába telepíti, és automatikusan beállítja a fájltársításokat.
* A BOM-os szövegfájlok mostantól megfelelően kerülnek dekódolásra, a BOM pedig már nem fog megjelenni a szöveg elején.
* Sokkal több információ hozzáadva az állapotsorhoz. Most megjeleníti az aktuális sort, karaktert és olvasási százalékot.
* A HTML-megjegyzések, valamint a script és style címkék tartalma már nem jelenik meg a szövegkimenetben.
* Ha relatív útvonalat adnak át a Paperbacknek a parancssorban, mostantól megfelelően oldja fel azt.
* A százalékos mozgás mostantól saját csúszka-alapú párbeszédpanellel bír, amely control+shift+g billentyűkkel érhető el.
* Az ismeretlen cím vagy szerző nélküli dokumentumoknak mostantól mindig alapértelmezettje van.
* A pozíciómentési logika mostantól sokkal intelligensebb, és csak akkor ír a lemezre, amikor ez feltétlenül szükséges.
* Az a dokumentum, amelyik fókuszban volt a Paperback bezárásakor, mostantól megjegyzésre kerül az alkalmazás újraindításai között.
* Az ugrás sorra és ugrás oldalra párbeszédpanelekbe való bevitel mostantól szigorúbban kerül szanitálásra.
* Rögzítve az EPUB 3-as könyvek tartalomjegyzék-navigációja, ha az jegyzékeik relatív útvonalat tartalmaznak.

### Version 0.3.0
* Kijavítva a tartalomjegyzék az URL-kódolású manifest-tel rendelkező EPUB-könyvekben.
* Kijavítva a címsor-navigáció a többbájtos Unicode-karaktereket tartalmazó HTML-dokumentumokban.
* Kijavítva a magas CPU-terhelés a hosszú címmel rendelkező dokumentumok egy wxWidgets-regresszió miatt.
* Kijavítva az UTF-8 szövegfájlok betöltése.
* Kijavítva az egymásba ágyazott tartalomjegyzék-elemek EPUB-könyvekben, amelyek a kurzort nem a megfelelő helyre helyezték.
* Kijavítva az alkalmazásból való kilépéskor bizonyos esetekben előforduló összeomlás.
* Jelölőnégyzet hozzáadva az Beállítások párbeszédpanelhez a sortörés engedélyezéséhez vagy letiltásához!
* Most már lehetséges a Paperback fejlesztésének támogatása a Súgó menü új támogatás menüpontjában vagy a GitHub-adattár főoldalának alján található projekt szponzorálása hivatkozáson keresztül.
* A Markdown-dokumentumok mostantól mindig rendelkeznek címmel, és a Paperbacknak lényegében bármilyen Markdown-fájlt be kell tudnia töltenie.
* A PDF-dokumentumok mostantól mindig rendelkeznek címmel, még akkor is, ha hiányzik a metaadat.
* Váltás a PDF-kódtárakra, amelyeket a Chromium használ, így sokkal megbízhatóbb PDF-elemzés történik az egész vonalon.
* Mostantól csak a Paperback egyik példánya futhat egyszerre. A paperback.exe fájl futtatása fájlnévvel, miközben már fut, megnyitja a dokumentumot a már futó példányban.
* Most már lehet a törlés billentyűt lenyomni egy dokumentumon a lap-kezelőben annak bezárásához.

### 0.2.1-es verzió
* Az oldal szám most már mutatja az összes oldal számát az oldal ugrási párbeszédben.
* Lehetővé vált a tabulátor segítségével a nyitott dokumentumok listájára lépni a dokumentum tartalmából.
* Javítva lett egy hiba, amely néha megnyitotta a legutóbbi dokumentumokat a címsor billentyűparancsai használatakor, ha túl sok nyitott dokumentum volt.
* A Paperback mostantól eltávolítja az szövegkimenetből az szükségtelen lágy kötőjeleket.
* Javítva lett egy hiba, amely néha rossz karakterre helyezte a kurzort a címsor navigáció használatakor.

### 0.2.0 verzió
* Hozzáadva markdown dokumentumok támogatása!
* Hozzáadva PDF-dokumentumok támogatása, beleértve az oldalak közötti navigálás lehetőségét!
* Hozzáadva billentyűparancsok a HTML-tartalom címsorai közötti navigáláshoz, beleértve az EPUB-könyveket és a markdown dokumentumokat. Ezek a billentyűparancsok a képernyőolvasóhoz hasonlóan működnek.
* Kijavítva az URL-kódolt fájlnevekkel rendelkező EPUB-ok betöltése a jegyzékekben.
* Kijavítva az XHTML-t tartalmazó EPUB 3 könyvek betöltése.
* Egy üzenet hangon közlésre kerül, ha a dokumentum nem támogatja a tartalomjegyzéket vagy a szakaszokat, ahelyett hogy a menüpontok letiltottak lennének.
* Hozzáadva legutóbbi dokumentumok menü! Jelenleg az utolsó 10 megnyitott dokumentumot tárgylja, és az egyikre az Enter billentyű lenyomásával megnyitható az olvasáshoz.
* Teljesen újraírva a Keresés párbeszédpanel, sokkal egyszerűbbé téve a használatot, miközben hozzáadva az utolsó 25 keresés előzménye és a reguláris kifejezések támogatása!
* A korábban megnyitott dokumentumok mostantól az alkalmazás újraindítása után is megjegyezhetők. Ez az Eszközök menü új Beállítások elemén keresztül konfigurálható.
* Hozzáadva Shift+F1 a readme közvetlen megnyitásához a Paperbackben.

### 0.1.0-s verzió
* Kezdeti kiadás.
