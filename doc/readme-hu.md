<!-- machine-translated from doc/readme.md (source-hash: d86cceecefa7505d; sections: dac496c9,e2725f20,105e592c,0866bac8,7e568c6e,022141e0,b7f93f8c,899c0816,b17aa0a9,0136544f,2671102b,7e5b8f6f,6c77e381,cc45f088,9e2ee66c,19306b0d,173d3ab6,2d4a0ff2,8de6fa85,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback – 1.3-as verzió

## Bevezetés

A Paperback több mint harminc formátumban nyit meg e-könyveket, dokumentumokat és hangoskönyveket. Mindegyik külön lapot kap, és ugyanazokkal a parancsokkal mozoghat, kereshet és tehet könyvjelzőt mindegyikben. A Paperback fel is tud olvasni, és a papírt be tudja szkennelni, majd szöveggé alakítani. Képernyőolvasókkal teljes körűen működik, és ha szemmel olvas, módosíthatja a betűtípust, a színeket és a térközöket.

Azért készítettem, mert minden olvasnivalóhoz más alkalmazásra volt szükségem. Az egyetemen a tanáraim PowerPoint- és Word-fájlokat küldtek, a PDF-eim webböngészőben nyíltak meg, a saját könyveim többsége pedig EPUB volt, amihez megint egy másik alkalmazás kellett. Vak vagyok, így ez minden alkalommal egy másik parancskészlet megtanulását is jelentette. Egy nyáron leültem, hogy pár napig egy jobb megoldáson dolgozzam, és ebből lett az az olvasó, amelyre szükségem volt. Ha egy könyv nem nyílik meg benne rendesen, [küldje el nekem](https://paperback.dev/support), és kijavítom.

## Első lépések

### A Paperback telepítése

A Paperbacket a [paperback.dev/downloads](https://paperback.dev/downloads) oldalról töltheti le. Ingyenes Windows 10 és újabb, macOS 15 és újabb, valamint a legtöbb Linux rendszeren.

* Windowson futtassa a telepítőt. A telepítő megkérdezi, hogy a Paperback legyen-e az alapértelmezett alkalmazás az EPUB-könyvekhez és a PDF-ekhez. Ha a Windows figyelmeztet, hogy nem ismeri az alkalmazást, válassza a „További információ”, majd a „Futtatás mindenképpen” lehetőséget.
* macOS-en nyissa meg a `.dmg` fájlt, és húzza a Paperbacket az Alkalmazások mappába.
* Linuxon töltse le az AppImage fájlt, tegye futtathatóvá, és indítsa el. Első alkalommal ugyanazokat a kérdéseket teszi fel, mint a Windows-telepítő.

Hordozható változat is van, amelyet USB-meghajtón is tarthat. Windowson csomagolja ki a `.zip` fájlt, Linuxon a `.tar.gz` fájlt, és a mappából futtassa a Paperbacket. A beállítások, az olvasási pozíciók és a könyvjelzők is ebben a mappában tárolódnak. Ne tegye a Program Files mappába, mert a Paperback ott nem tud semmit menteni.

### Az első könyv megnyitása

Nyomja le a `Ctrl+O` billentyűparancsot, válasszon ki egy fájlt, és kezdje el az olvasást a nyílbillentyűkkel vagy a képernyőolvasó folyamatos felolvasási parancsával. Mac gépen a `Cmd` billentyűt használja mindenhol, ahol ez az útmutató a `Ctrl` billentyűt említi, hacsak másként nem jelzi.

A Paperback mindig megjegyzi, hol hagyta abba az olvasást, és a következő indításkor újra megnyitja azt, ami nyitva volt. Ha azt szeretné, hogy üresen induljon, kapcsolja ki az „Előzőleg megnyitott dokumentumok visszaállítása indításkor” beállítást a Beállítások Általános lapján.

Tetszőleges számú dokumentumot megnyithat, mindegyiket a saját lapján. A `Ctrl+Tab` billentyűparancs lépked közöttük, a `Ctrl+R` pedig felsorolja az összes dokumentumot, amelyet valaha megnyitott.

### Az első tíz billentyű, amelyet érdemes megtanulni

A Paperback számos billentyűparancsa egyetlen betű, hasonlóan azokhoz, amelyeket a képernyőolvasó a weboldalakon használ. Ezzel a tíz billentyűvel a legtöbb könyvben eligazodhat, a többi a [Billentyűparancsok](#keyboard-shortcuts) részben található:

* `Ctrl+T` megnyitja a tartalomjegyzéket.
* `H` a következő címsorra ugrik.
* `]` a következő szakaszra ugrik, ami a legtöbb e-könyvben a következő fejezet.
* `K` a következő hivatkozásra ugrik, az `Enter` pedig megnyitja azt.
* `Alt+Left` (macOS-en `Cmd+[`) visszavisz oda, ahol a hivatkozás követése vagy az ugrás előtt volt.
* `Ctrl+F` szöveget keres, az `F3` (macOS-en `Cmd+G`) pedig megkeresi a következő találatot.
* `=` bejelenti, hogy a könyv hányadánál tart.
* `Ctrl+Shift+B` könyvjelzőt helyez el.
* `Ctrl+Space` (macOS-en `Control+Space`) felolvassa a könyvet, hangoskönyv esetén pedig lejátssza.
* `Ctrl+F4` (macOS-en `Cmd+W`) bezárja a könyvet.

A `Shift` billentyűt egy betűvel együtt lenyomva az ellenkező irányba ugorhat. A szakaszoknál ez a `[`.

Ha azt hallja, hogy „Nincsenek címsorok.”, akkor a könyvben nincs címsor. Sok könyvben nincs.

A Paperbackben minden billentyűparancsot módosíthat a Beállítások Általános lapján található Billentyűparancsok testreszabása funkcióval.

## Tájékozódás a programban

### Mozgás betűvel

Ezek a betűk a következő ugyanilyen elemre lépnek, a `Shift` billentyűvel pedig az előzőre:

* `H` a címsorokhoz, illetve `1`–`6` az adott szintű címsorokhoz.
* `K` a hivatkozásokhoz.
* `P` az oldalakhoz.
* `L` a listákhoz, és `I` a lista elemeihez.
* `T` a táblázatokhoz.
* `G` a képekhez, és `F` az ábrákhoz.
* `M` a képletekhez.
* `S` az elválasztókhoz.

A `]` és a `[` a következő, illetve az előző szakaszra lép. Listában vagy táblázatban a `,` a végén túlra viszi, a `Shift+,` pedig az elejére.

A Paperback az utolsó elemnél megáll. Ha azt szeretné, hogy a dokumentum elejéről kezdje újra, kapcsolja be a „Körkörös navigáció” beállítást a Beállítások Olvasás lapján.

### Hivatkozások, táblázatok és képletek

Az `Enter` követi a hivatkozást, a táblázatot vagy képletet pedig külön ablakban nyitja meg, ahol a képernyőolvasó táblázat- és matematikai parancsai használhatók. A webhivatkozások a böngészőben nyílnak meg.

Az `Alt+Left` (macOS-en `Cmd+[`) visszavisz a hivatkozás követése után, az `Alt+Right` (macOS-en `Cmd+]`) pedig újra előre lép.

### A tartalomjegyzék és az elemlista

A `Ctrl+T` megnyitja a tartalomjegyzéket azon a fejezeten, amelyben éppen jár. A HTML- és Markdown-dokumentumoknak nincs tartalomjegyzékük, ezért a Paperback a címsoraikból készít egyet.

Az `F7` felsorolja a dokumentum összes címsorát, hivatkozását, oldalát, táblázatát vagy listáját. A Megjelenítés: listában választhatja ki, melyiket. Ez a leggyorsabb módja annak, hogy megtaláljon egy hivatkozást, ha csak arra emlékszik, mi állt benne.

### Ugrás oldalra, sorra vagy százalékra

* A `Ctrl+P` oldalra ugrik.
* A `Ctrl+G` (macOS-en `Cmd+L`) sorra ugrik.
* A `Ctrl+Shift+G` (macOS-en `Cmd+Shift+L`) százalékra ugrik.

Az oldalszámokat a dokumentum adja meg, ezért sok e-könyvben egyáltalán nincsenek.

### Keresés

A `Ctrl+F` megnyitja a Keresést, az `F3` és a `Shift+F3` (macOS-en a `Cmd+G` és a `Cmd+Shift+G`) pedig a következő és az előző találatra ugrik anélkül, hogy újra meg kellene nyitni. A keresőmezőben a lefelé nyíllal lehet elővenni a korábbi kereséseket.

Az Összes keresése felsorolja az összes találatot tartalmazó sort. Válasszon ki egyet, és nyomja meg az `Enter` billentyűt, hogy odaugorjon.

A keresésnél megkülönböztetheti a kis- és nagybetűket, kereshet csak teljes szavakat, vagy használhat reguláris kifejezést. A Paperback kijelöli, amit talál. Ha azt szeretné, hogy csak a kurzort vigye oda, kapcsolja ki a „Talált szöveg kiemelése” beállítást a Beállítások Olvasás lapján.

### Kijelölés és másolás

Az összes szokásos kijelölő billentyű működik, az `F6` pedig minden megnyomásra egyre többet jelöl ki: először a szót, majd a mondatot, a sort, a bekezdést, az oldalt, végül az egész dokumentumot. A `Shift+F6` egy lépést visszalép, a `Ctrl+F6` pedig felolvassa a kijelölt szöveget.

Hosszabb szövegrész másolásához nyomja meg az `Alt+F9` billentyűparancsot (macOS-en `Cmd+F9`) a szövegrész elején, lépjen a végére, majd nyomja meg az `Alt+F10` billentyűparancsot (macOS-en `Cmd+F10`), így a kettő közötti teljes szöveg a vágólapra kerül.

## Könyvjelzők és jegyzetek

### Könyvjelző beállítása

Nyomja meg a `Ctrl+Shift+B` billentyűparancsot, ha könyvjelzőt szeretne tenni az aktuális helyre. Ha előbb kijelöl egy szövegrészt, a könyvjelző csak arra a szövegrészre vonatkozik. A szöveg nélküli hangoskönyvekben a könyvjelző a pontos időpontot őrzi meg.

Könyvjelző eltávolításához nyomja meg a `B` vagy a `Shift+B` billentyűt, amíg a könyvjelzőre nem kerül, majd nyomja meg újra a `Ctrl+Shift+B` billentyűparancsot. Ha a könyvjelző kijelölt szövegen volt, törölje a könyvjelzők listájából.

### Jegyzet hozzáadása

A `Ctrl+Shift+N` jegyzettel ellátott könyvjelzőt hoz létre. Ha az aktuális helyen már van könyvjelző, a jegyzetet ahhoz adja hozzá, vagy lehetővé teszi a meglévő jegyzet szerkesztését. A `Ctrl+Shift+W` (macOS-en `Control+Shift+W`) a jegyzetet saját ablakban nyitja meg, ami hosszú jegyzeteknél hasznos.

### Visszatérés hozzájuk

A `B` és a `Shift+B` a könyvjelzők között lépked, az `N` és a `Shift+N` pedig a jegyzettel rendelkezők között. A Paperback először a jegyzetet olvassa fel, majd azt a sort, amelyen található.

A `Ctrl+B` felsorolja az összeset, az olvasási pozícióhoz legközelebbivel kezdve. Az `Enter` megnyomásával az adott elemre ugorhat, a `Delete` megnyomásával pedig törölheti. A jegyzeteket innen is szerkesztheti. A `Ctrl+Alt+B` ugyanezt a listát nyitja meg, de csak a jegyzet nélküli könyvjelzőkkel, a `Ctrl+Alt+M` pedig csak a jegyzetekkel.

Hang szólal meg, amikor könyvjelzőre lép, jegyzetnél pedig egy másik. Windowson akkor is megszólalhat, ha a szóban, sorban vagy bekezdésben, ahová lépett, bárhol van könyvjelző. Ezt módosíthatja, vagy kikapcsolhatja a hangokat a Beállítások Hang lapján a „Könyvjelző- és jegyzethangok” beállítással.

### Ideiglenes könyvjelzők

Néha csak meg szeretne nézni valamit anélkül, hogy elveszítené a helyét, és egy igazi könyvjelző túlzásnak tűnik. Nyomja meg a `/` billentyűt egy ideiglenes könyvjelző beállításához, böngésszen el, ameddig csak szeretne, majd nyomja meg a `\` billentyűt, hogy rögtön visszatérjen. Dokumentumonként egy ilyen könyvjelző van, és a Paperback újraindítása után is megmarad.

### Exportálás és importálás

A `Ctrl+Shift+E` egy `.paperback` fájlba menti a könyvjelzőket, a jegyzeteket és az olvasási pozíciót, a `Ctrl+Shift+I` pedig importál egyet. A telefonos alkalmazások ugyanezeket a fájlokat használják. Ha egy könyv mellett van ilyen fájl ugyanazzal a névvel, a Paperback a könyv megnyitásakor felajánlja az importálását. Az importálás lecseréli a könyvben már meglévő könyvjelzőket.

A `Ctrl+Alt+E` szöveges vagy HTML-fájlba menti a könyvjelzőket és a jegyzeteket, hogy el lehessen olvasni vagy el lehessen küldeni valakinek.

## Hallgatás

A Paperback bármilyen dokumentumot fel tud olvasni, és hangoskönyveket is lejátszik. A `Ctrl+Space` (macOS-en `Control+Space`) mindkettőt elindítja és leállítja.

### Felolvasás

Nyomja meg a `Ctrl+Space` billentyűparancsot, és a Paperback elkezdi a felolvasást a kurzortól. Ez Windowson és macOS-en működik, Linuxon egyelőre nem.

A kurzor követi a felolvasást, és ha elmozdítja, a felolvasás onnan folytatódik. Egy mondat közepén is megnyomhatja a `H` billentyűt, vagy használhatja a Keresést, és közben tovább hallgathatja a szöveget.

* A `'` a következő bekezdésre ugrik, a `;` pedig egy bekezdéssel visszalép.
* A `Ctrl+Shift+.` gyorsabban, a `Ctrl+Shift+,` lassabban olvas.
* A `Ctrl+'` hangosabbá, a `Ctrl+;` halkabbá teszi a felolvasást.

Windowson a fejhallgatón vagy a billentyűzeten található lejátszás, szünet és ugrás gombok is működnek. A felolvasás leáll, ha másik dokumentumra vált.

### Beszédhang kiválasztása

A beszédhangok a Beállítások Hang lapján, a Felolvasás csoportban találhatók, a beszédsebességgel és a hangmagassággal együtt. A Minta lejátszása segítségével meghallgatható a kiválasztott beszédhang. Az egyes bekezdések után legfeljebb egy másodperces szünetet is be lehet illeszteni.

Windowson a motorok listája is megjelenik:

* Az OneCore az alapértelmezett, és a Windowshoz tartozó beszédhangokat tartalmazza.
* A SAPI 5 a legtöbb megvásárolt vagy saját maga által telepített beszédhangot tartalmazza, a régi 32 bites beszédhangokat is beleértve. Ha ugyanaz a beszédhang 32 és 64 bites változatban is megvan, a 32 bites elrejthető.
* A SAPI 4 nagyon régi szintetizátorokat tartalmaz, például a Microsoft Samet. Csak akkor jelenik meg a listában, ha telepítve van.

Ha egy könyvnek saját beszédhangot szeretne adni, nyissa meg a Beállításokat az adott könyvben, válassza ki a beszédhangot, majd jelölje be a „Beszédhang, sebesség és hangmagasság használata csak ennél a könyvnél” jelölőnégyzetet.

### A kiejtési szótár

Ha egy beszédhang újra és újra rosszul ejt ki egy szót, a Beállítások Hang lapján található Kiejtési szótárral javíthatja. Válassza a Hozzáadás lehetőséget, írja be a szót a Minta mezőbe, a kívánt kiejtést pedig a Helyettesítő szöveg mezőbe. A kis- és nagybetűknek egyezniük kell. Ha a helyettesítő szöveget üresen hagyja, a szót a program kihagyja.

Egy szabály vonatkozhat minden beszédhangra vagy csak néhányra. Ha a „Csak teljes szavak” be van jelölve, az „Ann” szabály nem érinti az „Annual” szót.

Reguláris kifejezések is használhatók. Állítsa a „Mire vonatkozik” beállítást „Teljes bekezdés” értékre, majd jelölje be a „Reguláris kifejezés” jelölőnégyzetet. A helyettesítő szövegben a `\1` az első csoport által illesztett szöveget jelenti.

### Hangoskönyvek

A Paperback lejátssza az M4B-, MP3-, FLAC-, Ogg-, Opus-, WAV- és AIFF-fájlokat, a DAISY-könyveket, valamint az MP3- vagy M4B-fájlokat tartalmazó zip-archívumokat. Megjegyzi a pontos időpontot, ahol abbahagyta.

* A `'` és a `;` 10 másodperccel előre-, illetve visszaugrik. A `Shift+'` és a `Shift+;` ezt 5 másodperc és egy óra közötti tetszőleges értékre módosítja.
* A `Ctrl+Shift+.` és a `Ctrl+Shift+,` a lejátszási sebességet módosítja 0,5x és 4x között. Ez az összes hangoskönyvre érvényes.
* A `Ctrl+'` és a `Ctrl+;` a hangerőt módosítja 10% és 200% között. Minden könyvnek saját hangereje van.
* A `Ctrl+J` egy időpontra ugrik, például `1:23:45`. Megadhatja a `+5:00` értéket is, hogy öt percet előreugorjon, vagy a `-5:00` értéket, hogy ugyanennyit visszalépjen. Ez egyes DAISY-könyveknél nem működik, mert nem adják meg a felvételek hosszát.
* Az `=` bejelenti, hogy hol tart a könyvben, a `Shift+=` pedig azt, hogy hol tart a fejezetben.

Egyes DAISY-könyvek a felvétel mellett a teljes szöveget is tartalmazzák. Ezeknél a kurzor követi a narrációt, és ha egy címsorra ugrik, a felvétel is oda ugrik. Ezt kikapcsolhatja a Beállítások Hang lapján a „Kurzor szinkronizálása a hanglejátszással” beállítással.

Ha az ugrás megáll a fejezet végén, kapcsolja be ugyanezen a lapon a „A fejezet végén túli tekerés a következő fejezetben folytatódik” beállítást.

### Az elalvási időzítő

A `Ctrl+Shift+S` billentyűparanccsal elalvási időzítőt lehet beállítani. Amikor az idő lejár, a Paperback elmenti az olvasási pozíciót, majd bezárul. A megszakításhoz nyomja meg újra a `Ctrl+Shift+S` billentyűparancsot. Az állapotsor mutatja, mennyi idő van hátra.

## Szkennelés és szövegfelismerés

A szövegfelismerés a szöveget ábrázoló képet olvasható szöveggé alakítja. A Paperback a Windowsba és a macOS-be beépített szövegfelismerést használja, amely a rendszerbeállításokban hozzáadott nyelveket ismeri fel. Linuxon telepítse a Tesseractot és a hozzá tartozó nyelvi csomagokat a csomagkezelővel.

### Szkennelt PDF-ek

Egyes PDF-ek csak az oldalaik képeiből állnak. A Paperback mindegyiknél ezt jeleníti meg: „[Csak kép. Szövegfelismeréshez nyomja meg az Entert.]”, és ha ott megnyomja az `Enter` billentyűt, felismeri az adott oldal szövegét.

Az összes oldal felismeréséhez nyomja meg a `Ctrl+Shift+O` billentyűparancsot a Kötegelt szövegfelismeréshez, majd válassza a Felismerés lehetőséget. Helyette oldaltartományt is megadhat. Kihagyja azokat az oldalakat, amelyeken már van szöveg, kivéve ha bejelöli a „Szöveges oldalak is” lehetőséget. A leállításhoz nyomja meg újra a `Ctrl+Shift+O` billentyűparancsot.

Egyes PDF-ekben értelmetlen a szöveg, általában azért, mert valaki más rosszul végezte el a szövegfelismerést. A `Ctrl+Shift+R` újra felismeri az aktuális oldalt, és lecseréli a korábbi szöveget. Képregényeknél is működik.

A Paperback elmenti a felismert szöveget, így a dokumentum következő megnyitásakor is megvan.

### A képeken lévő szöveg

Nyomja meg az `Enter` billentyűt egy képen, hogy felismerje a rajta lévő szöveget. Ha a kép egyben hivatkozás is, az `Enter` követi a hivatkozást, a szövegfelismerés parancsa pedig a helyi menüben (`Shift+F10`) érhető el. Ugyanez a menü a képet fájlba is menti.

### Papír szkennelése

A Fájl > Dokumentum szkennelése a szkennerrel beszkenneli a papírt, és dokumentumként megnyitja. A Paperback felolvassa az egyes lépéseket, a szkenner saját ablaka pedig soha nem nyílik meg.

Itt minden olyan szkennernek működnie kell, amely a rendszer saját szkennelőalkalmazásában működik, a hálózatiakat is beleértve. Linuxon telepítse a `sane-utils` csomagot, hálózati szkennerekhez pedig a `sane-airscan` csomagot.

Első alkalommal a Paperback megkeresi a szkennereket, és listázza őket. Ezután az utoljára használtat használja. A Más szkennerek keresése újra keres. A következőket választhatja ki:

* Forrás: a síkágyas, vagy a lapadagolóban lévő dokumentum minden lapjának egyik vagy mindkét oldala.
* Szín: szürkeárnyalatos vagy színes. A szövegfelismerés mindkettővel egyformán jól működik, a szürkeárnyalatos fájlok mérete viszont a harmada.
* Felbontás: a 300 DPI a legjobb szövegfelismeréshez.
* Üres oldalak kihagyása: ez a lapadagolóhoz való, és alapértelmezés szerint ki van kapcsolva. Az az oldal, amelyen csak halvány aláírás van, üresnek tűnhet.

A Paperback szkennerenként megjegyzi ezeket a beállításokat.

### A síkágyas szkenner használata

Helyezzen egy oldalt lefelé fordítva az üvegre, és válassza a Szkennelés lehetőséget. A Paperback feldolgozza az oldalt, dokumentumként megnyitja, és közli az eredményt, például: „1. oldal: 245 szó.” A fókusz ezután a szöveg alatti Következő oldal szkennelése gombra kerül. Helyezze le a következő oldalt, és nyomja meg az `Enter` billentyűt, vagy nyomja meg a `Shift+Tab` billentyűparancsot, hogy elolvassa az eddigi szöveget.

Ha egy oldal üresnek tűnik, valószínűleg rossz oldalával van felfelé. Fordítsa meg, és válassza az Újraszkennelés lehetőséget, vagy válassza a Kihagyás lehetőséget, ha ki szeretné hagyni. Ha egy oldalon nagyon kevés a szöveg, vagy a szöveg túlnyúlik a szélén, valószínűleg nem egyenesen került az üvegre, és ilyenkor a Paperback az Újraszkennelést is felajánlja.

### A lapadagoló használata

Töltse be az oldalakat, és válassza a Szkennelés lehetőséget. A dokumentum megnyílik, amint az első oldal szövegét felismerte a program, és a többi oldal szkennelése közben már olvashat. Az új oldalak a végére kerülnek, és nem mozdítják el az olvasási pozíciót. Ha a lapadagoló kiürült, a Paperback bejelenti, hány oldalt szkennelt, és melyekkel volt probléma. További oldalak hozzáadásához töltse be őket, a `Tab` billentyűvel lépjen a szöveg alatti További oldalak szkennelése gombra, és nyomja meg az `Enter` billentyűt. A Leállítás ugyanott található, amíg az oldalak szkennelése tart.

A fejjel lefelé vagy oldalirányban betöltött oldalakat a program a síkágyas szkenneren és a lapadagolóban is a megfelelő irányba fordítja.

Ha az „Üres oldalak kihagyása” be van kapcsolva, a program mindig megtartja a tintát tartalmazó oldalt, akkor is, ha a szövegfelismerés nem tudja elolvasni. A fényképek és a kézírás megmaradnak. Ha a beállítás ki van kapcsolva, az üres oldalak is megmaradnak, és a Paperback bejelenti, melyek voltak ezek.

A szkennelést nem lehet elmenteni vagy bezárni, amíg az utolsó oldalát el nem olvasta a program.

### Oldalak hozzáadása később

Minden dokumentumnak, amelyet a Paperbackkel szkennelt, van egy További oldalak szkennelése gombja a szövege alatt, akkor is, ha elmentette, majd újra megnyitotta. Így egy egész halom levelet egyetlen dokumentumban tarthat. A mentett szkennelésekhez hozzáadott oldalak szkennelés közben elmentődnek.

A Fájl > További oldalak szkennelése ugyanezt teszi a dokumentum bármelyik pontjáról. Nincs hozzá billentyűparancs, amíg nem rendel hozzá egyet a Billentyűparancsok testreszabása segítségével a Beállítások Általános lapján.

### Szkennelés mentése

A Fájl > Szkennelés mentése másként, illetve a szöveg alatti Mentés az oldalakat a bennük lévő szöveggel együtt képregényarchívumként (`.cbz`) menti el. A Paperback bármelyik számítógépen megnyitja a fájlt anélkül, hogy újra szövegfelismerést kellene futtatnia, a többi képregényolvasó pedig megjeleníti az oldalakat.

Menthet PDF-fájlt, illetve minden oldalról JPEG-képet is, hogy kinyomtassa vagy elküldje valakinek. Ezek csak a képeket tartalmazzák, a szöveget nem, ezért a Paperback a szkennelést továbbra is mentetlennek tekinti. Ha csak a szövegre van szüksége, használja a Fájl > Exportálás parancsot.

A Paperback rákérdez, mielőtt bezár egy nem mentett szkennelést. Ha úgy lép ki, hogy egy ilyen még meg van nyitva, vagy ha a Paperback összeomlik, a szkennelés a következő indításkor is megvan.

## Braille-könyvek

A Paperback megnyitja a BRF-, PEF-, eBraille- és BES-fájlokat, valamint a BARD braille-könyveit, és visszaalakítja őket nyomtatott szöveggé. Ezek működnek a felolvasással, a Keresés funkcióval és minden mással, mint bármelyik másik könyv.

Az angol nyelvű BRF-fájlok nem jelzik, hogy EBAE vagy UEB kódolásúak, ezért a Paperback a szövegből következtet rá. Ha téved, válassza ki a helyes kódot a Nézet > Braille-kód menüben. Más nyelvek esetén a Beállítások Dokumentumok lapján, „A BRF- és PEF-könyvek braille-kódja” alatt adhatja meg a kódot. Az eBraille- és a BARD-könyvek megadják, melyik kódot használják.

A japán könyvek kanaként jelennek meg, mert a braille nem rögzíti a kandzsikat.

Ha braille-kijelzőn olvas, kapcsolja be a Dokumentumok lapon a „Braille-könyvek megtartása braille formában, braille-kijelzőn való olvasáshoz” beállítást. Ilyenkor a braille úgy jelenik meg, ahogyan le volt írva.

## A könyvek megjelenésének módosítása

Ezek mind a Beállítások Megjelenés lapján találhatók:

* Betűtípus, a hozzá tartozó mérettel és színnel. A Betűtípus kiválasztása megnyitja a rendszer betűtípusablakát.
* Háttérszín. A Papírszín használata meleg, törtfehér színt ad, vagy meleg, szinte fekete színt, ha a szöveg világos.
* Sortörés, amelyet a `Ctrl+Alt+W` billentyűparanccsal is be- és kikapcsolhat.
* A Sorhossz korlátozása a sorokat a megadott, 20 és 200 közötti karakterszám körül tartja. Bekapcsolt sortörés szükséges hozzá. A képernyőolvasó a rövidebb sorokat is felolvassa.
* Sor-, bekezdés- és betűköz.
* Szöveg igazítása.

A `F11` (macOS-en `Control+Cmd+F`) teljes képernyős módot kapcsol be.

## A dokumentumok olvasási módjának módosítása

### Rossz sorrendben felolvasott PDF-ek

A PDF-fájlok a szöveget tetszőleges sorrendben tárolhatják, és némelyikben a második hasáb szövege az első közepére kerül. Nyissa meg a Nézet > Oldalelrendezés menüt, és próbálja ki a következőket:

* Az Automatikus a PDF által megadott sorrendet követi, és a sorokat bekezdésekké fűzi össze. Ez az alapértelmezett.
* A Hasábok szerint figyelmen kívül hagyja ezt a sorrendet, és a hasábokat a szöveg oldalon belüli helye alapján állapítja meg.
* A Hasábok szerint, minden sor külön ugyanezt teszi, de nem fűzi össze a sorokat. Versekhez és kódhoz jó választás.
* A Minden sor külön, a dokumentum sorrendjében a PDF sorrendjét követi, a sorok összefűzése nélkül.

A Paperback megjegyzi a választást az adott dokumentumhoz. Ha az összesnél módosítani szeretné, használja a Beállítások Dokumentumok lapját. Az XPS-fájlok ugyanígy működnek.

A Paperback az minden oldalon ismétlődő élőfejeket és élőlábakat is eltávolítja. Ha ezzel olyasmi is eltűnik, amire szüksége van, kapcsolja ki a „Remove repeated page headers and footers” beállítást a Dokumentumok lapon.

### Szövegfájlok hibás betűkkel

Előfordulhat, hogy egy régi szövegfájl nem jelzi, melyik karakterkódolást használja, és a Paperback néha rosszul találja ki. Válassza ki a megfelelőt a Nézet > Újranyitás kódolással menüpontban, és a Paperback megjegyzi azt az adott fájlhoz. Ez egyszerű szövegnél, HTML-nél, Markdownnál és reStructuredTextnél működik.

### Üres sorok a szövegfájlokban

Ha egy TXT- vagy RTF-fájlban több üres sor követi egymást, a Paperback csak egyet jelenít meg. Ha egyet sem szeretne látni, kapcsolja be az „Üres sorok eltávolítása a TXT- és RTF-dokumentumokból” beállítást a Dokumentumok lapon. Hagyja kikapcsolva azoknál a könyveknél, amelyek sorait rögzített szélességnél törték meg, például a Project Gutenberg könyveinél, ahol az üres sor zárja le a bekezdést.

### Matematikai képletek

A Beállítások Dokumentumok lapján a „Matematikai képletek megjelenítése” beállítás határozza meg, hogyan jelennek meg a képletek a szövegben: AsciiMath (`x^2 + 1/2`), egyszerű szavakkal, Nemeth-braille-ként vagy Unified English Braille-ként. A felolvasás mindig szavakkal mondja fel őket. Ha képleten megnyomja az `Enter` billentyűt, a képlet megnyílik a képernyőolvasó saját matematikai parancsaihoz.

A Paperback a Markdownban a dollárjelek közötti szöveget matematikai képletként olvassa. Ha a fájlokban a dollárjelek árakat jelölnek, kapcsolja ki ezt ugyanezen a lapon.

### Hivatkozások, képek és táblázatok

Ezek szintén a Dokumentumok lapon találhatók:

* A „Hivatkozások megjelölése a szövegben” beállítás teszi lehetővé, hogy a képernyőolvasó kimondja: „hivatkozás”. Windowson és macOS-en alapértelmezés szerint be van kapcsolva.
* A „Képek és ábrák elrejtése” eltávolítja a képeket és a leírásukat a szövegből. A szkennelt oldalak és a képregények megtartják a sajátjukat.
* A „Táblázatok megjelenítése a szövegben” a táblázat szövegét a dokumentumban jeleníti meg. Kapcsolja ki, ha inkább minden táblázathoz egy hivatkozást szeretne.

### Több verziós könyvek

Egyes EPUB-könyvek ugyanannak a szövegnek több verzióját is tartalmazzák, például az eredetit és egy fordítást. Az `F8` a következő verzióra ugrik, a `Shift+F8` pedig az előzőre. Ugyanannál a szövegrésznél marad, amelyet olvasott, és a Paperback bejelenti, hogy melyik verzió az.

A `Ctrl+F8` (macOS-en `Cmd+F8`) felsorolja a verziókat. Ha itt egyet megszüntet a jelölését, az `F8` ebben a könyvben átugorja.

A Paperback a könyvet abban a verzióban nyitja meg, amelyet az Ön nyelvéhez jelöltek meg, ennek hiányában az elsőben. Miután kiválasztott egy verziót, a könyvet a továbbiakban abban nyitja meg.

### Módosuló fájlok és a webről származó fájlok

Ha egy megnyitott fájl megváltozik, a Paperback újra beolvassa, és megtartja az olvasási pozíciót. Ezt kikapcsolhatja a Beállítások Általános lapján, és az `F5` billentyűvel saját kezűleg is elvégezheti az újraolvasást.

A `Ctrl+L` (macOS-en `Cmd+Option+O`) megnyit egy dokumentumot webhivatkozásról. Az `F5` újra letölti. A Paperback indításakor újra letölti azokat a megnyitott dokumentumokat, amelyek legfeljebb 2 MB méretűek voltak.

### Az eredeti dokumentum

A `Ctrl+Shift+V` megnyitja az olvasott dokumentumot a Webes nézetben, amely egy kis böngészőablak. Az `Escape` bezárja. A `Ctrl+U` új lapon megnyitja a dokumentum forrását.

## Exportálás

A `Ctrl+E` egyszerű szövegként exportálja a dokumentumot. A Fájl > Exportálás menüben HTML és Markdown is elérhető, ezek megőrzik a címsorokat, a hivatkozásokat és a listákat. Az Eszközök > Kijelölés exportálása csak a kijelölt szöveget exportálja, a három formátum bármelyikében.

Ha sok fájlt szeretne egyszerre konvertálni, használja a [pb](#pb-the-command-line-tool) eszközt.

## Scribe for Documents

A Scribe for Documents a Pneuma Solutions online szolgáltatása dokumentumok akadálymentesítésére. Beolvassa a szkennelt oldalakat, és leírja a képeket. Fiókra van szükség hozzá, és minden konvertált oldal egyet használ fel a Scribe-oldalak közül. A Paperback Windowson és macOS-en működik együtt vele.

### Bejelentkezés

Válassza a Beállítások Scribe lapján a Bejelentkezés lehetőséget, jelentkezzen be a böngészőben, majd térjen vissza a Paperbackhez. A lapon ezután látható, hány oldala maradt még, és itt találhatók a fiók beállításai az új konvertálásokhoz, például a nyelv, a beszédhang és a braille-tábla. Ezek meg vannak osztva a Scribe webhellyel.

### Dokumentum konvertálása

A Szolgáltatások > Scribe > Dokumentum konvertálása a megnyitott dokumentumot konvertálja, vagy egy másikat, amelyet Ön választ ki. A Paperback az indítás előtt megmondja, hány oldalt fog felhasználni. Ha nincs elég, a Scribe ingyenes előnézetet konvertál az első néhány oldalból.

Az olvasást elkezdheti, amíg a többi rész konvertálása folyamatban van. PDF esetén az állapotsor mutatja, mennyi készült el.

### A Scribe-dokumentumok

A Szolgáltatások > Scribe > Saját dokumentumok listázza a fiókban lévő összes elemet. Megnyithat egy dokumentumot, áthelyezheti a kukába, vagy elmentheti EPUB-, Word-, PDF-, HTML-, braille-, DAISY-, MP3- vagy MOBI-fájlként. A fájl létrehozása eltarthat egy ideig. Ha megszakítja a folyamatot, a Scribe tovább dolgozik rajta, és a Mentés másként ismételt kiválasztásakor folytatódik.

A konvertált dokumentum a Scribe-fiókban marad, a Paperback nem tart meg belőle másolatot. Mentse el fájlként, ha meg szeretné őrizni benne az olvasási pozíciót és a könyvjelzőket. A Scribe a kukában lévő dokumentumokat 7 nap után véglegesen törli.

## iPhone, iPad és Android

A Paperback elérhető az App Store-ban iPhone-ra és iPadre (iOS 17 és újabb), valamint a Google Playen Androidra (7 és újabb). Ugyanazokat a formátumokat nyitja meg, mint a számítógépen.

### Könyv megnyitása

Érintse meg a Könyv megnyitása elemet, vagy nyisson meg egy fájlt egy másik alkalmazásból, és válassza a Paperbacket. Ha nincs kéznél könyv, a Mintakönyv kipróbálása egy illusztrált, angol nyelvű *Alice Csodaországban* könyvet nyit meg.

Tartsa hosszan lenyomva a Könyv megnyitása elemet, vagy használja a képernyőolvasó műveleteit a `.paperback` fájlok importálásához és exportálásához. iOS-en a Legutóbbi dokumentumok is itt található, Androidon pedig külön parancs van webhivatkozás megnyitásához.

Androidnak saját fájlböngészője is van, amelyet a Beállításokban kapcsolhat be. Ehhez szükség van a Hozzáférés az összes fájlhoz engedélyre, és a nagy fájlokat előzetes másolás nélkül nyitja meg.

### Felolvasás és Olvasás

A lapok alatti kapcsolónak két állása van. Olvasás módban a szöveget a képernyőolvasóval vagy szemmel olvassa. Felolvasás módban a Paperback felolvassa a szöveget, és a háttérben, illetve lezárt képernyő mellett is tovább szól. A hangoskönyvek Felolvasás módban a saját felvételüket játsszák le.

A Felolvasás nézet megjeleníti az aktuális fejezetet és a Haladás a könyvben csúszkát, amely egyszerre egy százalékot lép a könyvben. Androidon a Show Chapter Progress beállítás azt is megmutatja, hogy hol tart a fejezetben.

### Az olvasósáv

A képernyő alján lévő sáv tartalma:

* Az, hogy mi szerint lépjen, például bekezdés, címsor vagy oldal. A módosításhoz legyintsen rajta felfelé vagy lefelé.
* Előző, lejátszás és következő.
* A beszédsebesség. A módosításhoz legyintsen felfelé vagy lefelé.

A lejátszás gombon is legyinthet felfelé vagy lefelé a lépéshez. Ha mindig így használja, kapcsolja be a „Hide previous and next buttons” beállítást a Beállításokban. A „Felfelé legyintés előre léptet” beállítás megadja, hogy a legyintések melyik irányba lépjenek.

### Könyvjelzők és jegyzetek

A felül lévő könyvjelző gomb könyvjelzőt helyez a bekezdésre, vagy eltávolítja a már meglévő könyvjelzőt. A szöveg nélküli hangoskönyvekben a pontos időpontot menti el. Nyomja hosszan, vagy használja a hozzá tartozó képernyőolvasó-műveleteket, ha jegyzetet szeretne írni, vagy meg szeretné nyitni a könyvjelzők listáját.

Az Olvasás nézetben minden bekezdéshez tartoznak képernyőolvasó-műveletek a könyvjelzőhöz és a jegyzethez. iOS-en a VoiceOver rotorjában is megtalálható a Könyvjelzők. A Felolvasás nézetben a bekezdés jegyzete alatta jelenik meg, és a szerkesztéséhez elég megérinteni.

A listában iOS-en legyintsen a könyvjelzőre, Androidon nyomja hosszan, ha szerkeszteni szeretné a jegyzetét, vagy törölni szeretné. A képernyőolvasó-műveletekkel ugyanezt elvégezheti.

Ha egy könyvben már vannak könyvjelzők, az olvasósávon lépkedhet közöttük.

### A könyv verziói

Ha egy könyvnek több verziója is van, válthat közöttük. Ugyanannál a szövegrésznél marad, amelyet olvasott.

* Ha listából szeretne választani, válassza a További lehetőségek menü Verziók elemét. Ott az Edit megérintésével kikapcsolhat egy verziót. A gyors legyintések és a legyintések ezután átlépik ezt a verziót ebben a könyvben, de a listából továbbra is kiválaszthatja.
* Felolvasás módban a verzió közvetlenül a Haladás a könyvben csúszka felett található. A módosításhoz legyintsen rajta felfelé vagy lefelé, a listához pedig koppintson rá duplán.
* Olvasás módban iOS-en a következő verzióhoz legyintsen balra három ujjal, az előzőhöz pedig jobbra. A VoiceOver bemondja, hogy melyik verzióról van szó.

### További lehetőségek

Ez a menü minden mást tartalmaz:

* A Tartalomjegyzék ott nyílik meg, ahol éppen olvas.
* A Verziók felsorolja a több verzióval rendelkező könyv verzióit.
* Az Elemek felsorolja a dokumentum címsorait vagy hivatkozásait.
* A Keresés ugyanúgy működik, mint a számítógépen. Felolvasási módban a keresés után az olvasósávon a találatok között is lépkedhet. A Paperback a találat felolvasása után leáll, hacsak ki nem kapcsolja a „Felolvasás leállítása a keresési találatok után” beállítást a Beállításokban.
* Az Ugrás egy sorra, oldalra vagy százalékos pozícióra ugrik.
* A Legutóbbi dokumentumok felsorolja az összes megnyitott dokumentumot. Ha áthelyezett egy fájlt, a Megkeresés segítségével újra megtalálhatja.
* A Dokumentuminformáció megjeleníti a címet, a szerzőt, a haladást és a szavak számát.
* Az Exportálás egyszerű szövegként, HTML-ként vagy Markdownként menti a dokumentumot.
* Az Elalvási időzítő a kiválasztott idő elteltével leállítja a felolvasást. Nyissa meg újra, hogy lássa, mennyi idő van hátra, vagy hogy lemondja.
* Az iOS-en elérhető A könyv felolvasási beállításai külön beszédhangot, beszédsebességet vagy hangmagasságot állít be ehhez a könyvhöz.
* Az Androidon elérhető Újranyitás kódolással kijavítja a hibás betűket tartalmazó szövegfájlokat.

Ha iOS-en az összes dokumentumot be szeretné zárni, nyomja hosszan bármelyik lapot. Androidon az Összes bezárása ebben a menüben található.

### Beállítások telefonon

A beszédhangok, a beszédsebesség, a hangmagasság, a bekezdések közötti szünet és a kiejtési szótár a szövegfelolvasás beállításai között találhatók. Androidon itt a beszédmotort is kiválaszthatja.

Az Olvashatóság a szövegméretet, a térközt, az igazítást, a talpas betűtípust, a nagy kontrasztú szöveget és a Papírszerű oldalt tartalmazza. Ez utóbbi egy meleg tónusú háttér, amely alapértelmezés szerint be van kapcsolva. iOS-en világos vagy sötét megjelenés is beállítható.

Módosíthatja a PDF-ek oldalelrendezését, a matematikai jelölések megjelenését, és azt is, hogy el legyenek-e rejtve a képek. Ezek ugyanúgy működnek, mint [számítógépen](#changing-how-documents-are-read).

### Billentyűzetek és headsetek

Ha billentyűzetet csatlakoztat, a mozgáshoz használt betűk, valamint a könyvjelzők, a Keresés, az Ugrás, a tartalomjegyzék és az elalvási időzítő billentyűparancsai ugyanazok, mint számítógépen. iOS-en a `Cmd` helyett a `Ctrl` billentyűt használja. A `Space` elindítja és szünetelteti a lejátszást. Az `F8` és a `Shift+F8` a könyv következő, illetve előző verziójára lép, Androidon pedig a `Ctrl+F8` felsorolja a verziókat. iOS-en a betűk csak akkor működnek, ha a VoiceOver egybetűs gyorsnavigációja ki van kapcsolva.

Androidon a headset gombjának egyszeri megnyomása elindítja vagy szünetelteti a lejátszást, a kétszeri megnyomás előre lép, a háromszori megnyomás pedig vissza.

## Jelenleg támogatott fájltípusok

A Paperback a következő formátumokat és kiterjesztéseket támogatja:

* Hangfájlok (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`), fejezetekre bontva, ha a FLAC-, Ogg- vagy Opus-fájl tartalmaz fejezeteket
* BARD braille-könyvek az amerikai National Library Service-től (NLS), az összes kötetük egyetlen könyvként, a csomagjukban megnevezett braille-kóddal visszafordítva (a `.zip` BARD-letöltések, vagy kibontás után a bennük lévő `.bopf` fájl)
* Braille Ready Files és Portable Embosser Format könyvek, a kiválasztott braille-táblázattal visszafordítva nyomtatásra (`.brf`, valamint a Duxbury és a MicroBraille `.brl` fájljai, `.pef`). Az angol nyelvű könyveket a program abban a kódban olvassa, amelyben vannak, EBAE vagy UEB, akkor is, ha a kiválasztott táblázat a másik, mert a fájl nem jelzi, melyik. A Nézet > Braille-kód egy könyvhöz kézzel állítja be a kódot.
* Japán braille-fájlok a BES programból és a formátumát író más szerkesztőkből, kanára visszafordítva a [MOMO](https://github.com/ji6czd/momo) japán braille-fordítójával (`.bes`, `.bet`). A kandzsi nem állítható vissza, mert a braille-átírás a szövegnek csak az olvasatát őrzi meg. Az átíró által címsorként megjelölt sorok a Paperbackben is címsorok, és ezekből áll össze a tartalomjegyzék.
* Képregényarchívumok (`.cbz`, `.cbr`)
* CHM-súgófájlok (`.chm`)
* DAISY-könyvek (`.opf`, `.zip`)
* eBraille-könyvek, nyomtatásban olvasva, ha tartalmazzák, egyéb esetben pedig a megnevezett braille-kóddal visszafordítva (`.ebrl`, vagy az `.opf` fájlja, amely nincs tömörítve)
* EPUB-könyvek (`.epub`, vagy az `.opf` fájlja, amely nincs tömörítve)
* FB2 formátumú e-könyvek (`.fb2`)
* GNU Info-kézikönyvek (`.info`, tömörítve vagy sem, valamint felosztott kézikönyvek megnyitva bármelyik részükből)
* HTML-dokumentumok (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Kurzweil 1000 könyvek, a könyvjelzőikkel tartalomjegyzékként, a hivatkozásaikkal és a szöveges jegyzeteikkel (`.kes`)
* Unix-kézikönyvoldalak, `man` és BSD `mdoc` formátumban is (`.1`–`.9`, `.man`, `.roff`, valamint mindegyik gzippel tömörített változata)
* Markdown-dokumentumok (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Microsoft Word-dokumentumok (`.docx`, `.docm`, `.doc`)
* M4B-hangoskönyvek (`.m4b`)
* MOBI/Kindle-könyvek (`.mobi`, `.azw`, `.azw3`)
* MP3-hangoskönyvek (`.mp3`)
* OpenDocument-bemutatók (`.odp`, `.fodp`)
* OpenDocument-szövegfájlok (`.odt`, `.fodt`)
* OS/2-súgófájlok és könyvek a képeikkel (`.inf`, `.hlp`)
* PDF-dokumentumok (`.pdf`)
* Qt-súgófájlok, vagyis a Qt Assistant és a Qt Creator által olvasott dokumentáció, például a Qt és a CMake saját súgója (`.qch`)
* QRead-könyvek, vagyis azok a másolatok, amelyeket a QRead minden megnyitott könyvről mentett (`.qrd`)
* PowerPoint-bemutatók (`.pptx`, `.pptm`, `.ppt`)
* Könyvarchívumok RAR-formátumban, amelyek úgy nyílnak meg, mint egy zip-fájl, és több könyvet tartalmazva válassza ki a kívántat (`.rar`)
* reStructuredText-dokumentumok (`.rst`, `.rest`)
* RTF-dokumentumok (`.rtf`)
* Windows Write-dokumentumok (`.wri`)
* WinHelp-fájlok (`.hlp`)
* XPS és OpenXPS dokumentumok (`.xps`, `.oxps`)
* Egyszerű szöveges és naplófájlok (`.txt`, `.log`)

## Billentyűparancsok

Mindegyiket módosíthatja a Billentyűparancsok testreszabása párbeszédpanelen, a Beállítások Általános lapján. Mac gépen a `Cmd` helyett a `Ctrl` billentyűt használja, kivéve, ha másik billentyű szerepel.

A írásjelek neve az amerikai billentyűzet billentyűit követi. Más kiosztásnál a billentyűzet ugyanazon helyén lévő billentyűt nyomja meg. Magyar billentyűzeten például az `é` feliratú billentyű a `;` billentyűnek felel meg.

Egy billentyűparancs Windowson és Linuxon bármelyik programból működik: a `Ctrl+Alt+P` megjeleníti vagy elrejti a Paperbacket. Módosíthatja a Billentyűparancsok testreszabása Rendszerszintű lapján.

### Fájl

* `Ctrl+O`: Dokumentum megnyitása.
* `Ctrl+L` (`Cmd+Option+O` macOS-en): Dokumentum megnyitása webhivatkozásból.
* `Ctrl+F4` (`Cmd+W` macOS-en): A dokumentum bezárása.
* `Ctrl+Shift+F4` (`Cmd+Shift+W` macOS-en): Az összes dokumentum bezárása.
* `Ctrl+Shift+T`: Az utoljára bezárt dokumentum újranyitása.
* `Ctrl+R`: Az összes megnyitott dokumentum listázása.
* `Ctrl+Shift+C`: A fájl megjelenítése a mappájában.
* `Ctrl+E`: Exportálás egyszerű szövegként.
* `Ctrl+Shift+E`: A könyvjelzők, jegyzetek és az olvasási pozíció exportálása `.paperback` fájlba.
* `Ctrl+Shift+I`: `.paperback` fájl importálása.
* `Ctrl+Alt+E`: A könyvjelzők és jegyzetek exportálása szövegként vagy HTML-ként.
* `Ctrl+Q`: Kilépés.

A Dokumentum szkennelése, a Szkennelés mentése másként, valamint a HTML-ként és Markdownként való exportálás alapértelmezés szerint nem rendelkezik billentyűparanccsal, de megadhat hozzájuk.

### Szerkesztés

* `Ctrl+F`: Keresés.
* `F3` (`Cmd+G` macOS-en): Következő keresése.
* `Shift+F3` (`Cmd+Shift+G` macOS-en): Előző keresése.
* `F6`: Kijelölés bővítése: szó, mondat, sor, bekezdés, oldal, végül az egész dokumentum. macOS-en és Linuxon a sor kimarad.
* `Shift+F6`: Kijelölés szűkítése.
* `Ctrl+F6`: A kijelölt szöveg felolvasása.
* `Alt+F9` (`Cmd+F9` macOS-en): A kijelölés elejének megjelölése.
* `Alt+F10` (`Cmd+F10` macOS-en): Másolás a jelölőtől a kurzorig.
* `Alt+Shift+F9` (`Cmd+Shift+F9` macOS-en): Visszaugrás a jelölőre.

### Nézet

* `F5`: A dokumentum újratöltése.
* `F8` / `Shift+F8`: Több verziót tartalmazó könyv következő vagy előző verziója.
* `Ctrl+F8` (`Cmd+F8` macOS-en): A könyv verzióinak listázása.
* `Ctrl+Alt+W`: A sortörés be- és kikapcsolása.
* `F11` (`Control+Cmd+F` macOS-en): Teljes képernyő.
* `Ctrl+Shift+V`: Megnyitás webes nézetben.
* `Ctrl+U`: A forrás megtekintése.

### Ugrás

A `Shift` billentyűt a betűkkel és a számokkal együtt lenyomva az előzőre ugorhat.

* `Ctrl+T`: Tartalomjegyzék.
* `F7`: Elemlista.
* `Ctrl+G` (`Cmd+L` macOS-en): Ugrás a sorra.
* `Ctrl+Shift+G` (`Cmd+Shift+L` macOS-en): Ugrás a százalékra.
* `Ctrl+P`: Ugrás az oldalra.
* `=`: A haladás bejelentése a dokumentumban, valamint az oldal vagy az idő.
* `Alt+Left` (`Cmd+[` macOS-en): Vissza.
* `Alt+Right` (`Cmd+]` macOS-en): Előre.
* `[` és `]`: Előző és következő szakasz.
* `H`: Következő címsor.
* `1` – `6`: Következő címsor az adott szinten.
* `P`: Következő oldal.
* `K`: Következő hivatkozás.
* `L`: Következő lista.
* `I`: Következő listaelem.
* `T`: Következő táblázat.
* `G`: Következő kép.
* `F`: Következő ábra.
* `M`: Következő képlet.
* `S`: Következő elválasztó.
* `,`: Ugrás a lista vagy a táblázat vége utánra. A `Shift+,` az elejére ugrik.

### Könyvjelzők

* `Ctrl+Shift+B`: Könyvjelző hozzáadása vagy eltávolítása.
* `Ctrl+Shift+N`: Jegyzet hozzáadása vagy szerkesztése.
* `Ctrl+Shift+W` (macOS-en `Control+Shift+W`): A jegyzet olvasása külön ablakban.
* `B` és `Shift+B`: Következő és előző könyvjelző.
* `N` és `Shift+N`: Következő és előző jegyzet.
* `Ctrl+B`: Könyvjelzők és jegyzetek listázása.
* `Ctrl+Alt+B`: Csak a könyvjelzők listázása.
* `Ctrl+Alt+M`: Csak a jegyzetek listázása.
* `/`: Ideiglenes könyvjelző beállítása.
* `\`: Ugrás az ideiglenes könyvjelzőre.

### Hang

* `Ctrl+Space` (macOS-en `Control+Space`): Lejátszás vagy szüneteltetés.
* `'` és `;`: Ugrás előre és vissza.
* `Shift+'` és `Shift+;`: Az ugrás mértékének növelése vagy csökkentése.
* `Ctrl+Shift+.` és `Ctrl+Shift+,`: Gyorsabb és lassabb lejátszás.
* `Ctrl+'` és `Ctrl+;`: Hangosabb és halkabb.
* `Ctrl+J`: Ugrás egy időpontra a hangoskönyvben.
* `Shift+=`: Bejelenti, hogy hol tart a fejezetben, és mennyi van még hátra.

### Eszközök és súgó

* `Ctrl+W` (`Control+W` macOS-en): Szószámlálás és olvasási idő, kijelölés esetén a kijelölésre.
* `Ctrl+I`: Dokumentuminformáció.
* `Ctrl+Shift+O`: Kötegelt szövegfelismerés.
* `Ctrl+Shift+R`: Az aktuális oldal szövegfelismerése.
* `Ctrl+Shift+S`: Az elalvási időzítő beállítása vagy megszakítása.
* `Ctrl+,`: Beállítások.
* `F1`: A kézikönyv megnyitása a böngészőben.
* `Shift+F1`: A kézikönyv megnyitása a Paperbackben.
* `Ctrl+Shift+U`: Frissítések keresése.
* `Ctrl+D`: Adományozás.
* `Ctrl+F1`: A Paperback névjegye.

### Lapok és a dokumentum

* `Ctrl+Tab` és `Ctrl+Shift+Tab`: Következő és előző dokumentum.
* `Ctrl+1` – `Ctrl+9`: Ugrás az első kilenc dokumentum egyikére.
* `Delete` a lapok sorában: A dokumentum bezárása.
* `Enter` vagy `Space`: Hivatkozás követése, illetve táblázat vagy képlet megnyitása.
* `Enter` szkennelt oldalon vagy képen: A szöveg felismerése.
* `Shift+F10`: A helyi menü megnyitása.

## Beállítások

A Beállítások megnyitásához nyomja meg a `Ctrl+,` billentyűparancsot. macOS-en a módosítások azonnal érvénybe lépnek. Máshol az OK gomb megnyomásakor lépnek érvénybe.

### Általános

* A „Korábban megnyitott dokumentumok visszaállítása indításkor” kezdetben be van kapcsolva.
* A „Módosult dokumentumok automatikus újratöltése” kezdetben be van kapcsolva.
* A „Megjelenítendő legutóbbi dokumentumok száma” azt adja meg, hány dokumentum szerepel a Legutóbbi dokumentumok menüben. A menü Az összes megjelenítése parancsa mindig az összeset megjeleníti.
* Az „Indítás teljes méretű ablakban” teljes méretben nyitja meg a Paperback ablakát.
* A „Kis méret a rendszertálcára” Windowson használható.
* A „Frissítések keresése indításkor”, valamint hogy mennyi ideig várjon a program, mielőtt újra rákérdez, ha nemet mond.
* A „Nyelv” a Paperback felületének nyelve.
* Billentyűparancsok testreszabása.

### Olvasás

* A „Kompakt Ugrás menü megjelenítése” a címsorokra, hivatkozásokra és hasonlókra vonatkozó parancsokat almenükbe teszi. Kapcsolja ki, ha azt szeretné, hogy mind egyetlen hosszú menüben legyen.
* A „Körkörös navigáció” a másik végétől kezdi újra, ha nincs több címsor, hivatkozás stb.
* Az „Ugrás a sor elejére” a kurzort minden olyan sor elejére helyezi, amelyre nyílbillentyűvel lép. Windowshoz készült.
* A „Talált szöveg kiemelése” kijelöli a Keresés által talált szöveget.
* A „Kijelölés kiterjesztése az eredeti kurzorpozícióból” hatására minden `F6` lenyomásnál a kurzor eredeti helyétől indul a kijelölés, nem a már kijelölt szövegtől.
* Az „Olvasási sebesség (szó percenként)” a Szavak száma ablakban megjelenő olvasási időhöz tartozik.

### Hang

A [Felolvasás](#listening) fejezet a beszédhangokat és a kiejtési szótárat mutatja be.

* A „Könyvjelző- és jegyzethangok” beállítás azt választja ki, mikor szólaljanak meg.
* A „Kurzor szinkronizálása a hanglejátszással” a kurzort az audionarrációval együtt mozgatja.
* A „Léptetési időegység” azt adja meg, mennyit ugrik a `'` és a `;` a hangoskönyvekben.
* „A fejezet végén túli léptetés a következő fejezetben folytatódik”.

### Megjelenés és dokumentumok

Lásd: [A könyvek megjelenésének módosítása](#changing-how-books-look), [A dokumentumok olvasási módjának módosítása](#changing-how-documents-are-read) és [Braille-könyvek](#braille-books).

### Scribe

Lásd: [Scribe for Documents](#scribe-for-documents). Ez a lap Windowson és macOS-en érhető el.

### Speciális

* A „Frissítési csatorna” lehet Stabil vagy Fejlesztői. A Fejlesztői csatorna minden változtatást azonnal megad, amint elkészítem, a hibákkal együtt.
* A „Naplózási szint” azt határozza meg, mennyit ír a Paperback a naplóba. Hagyja Hibakeresés értéken, mert ez segít a jelentett problémák kijavításában.

## pb, a parancssori eszköz

A `pb` a Paperback által megnyitható bármely dokumentumot egyszerű szöveggé, HTML-lé vagy Markdownná konvertálja. A Paperbackkel együtt települ. Windowson a telepítő hozzáadhatja a `PATH` változóhoz. Linuxon ezt a beállítási párbeszédpanel végzi el.

Így jeleníthető meg egy könyv szövegként:

```
pb book.epub
```

Ez egy mappa minden PDF-fájlját Markdownná konvertálja, és az eredményt az `out` nevű mappába helyezi:

```
pb *.pdf --format markdown --output-dir out
```

Ezek a leggyakrabban használt beállítások, a többit a `pb --help` parancs mutatja meg:

* `-f` vagy `--format`: `text`, `html` vagy `markdown`.
* `-o` vagy `--output`: A kimeneti fájl egyetlen dokumentum esetén.
* `--output-dir`: A mappa, ahová a fájlok kerülnek, több dokumentum esetén.
* `--force`: A már meglévő fájlok felülírása.
* `--files-from`: A fájlban felsorolt dokumentumok konvertálása.
* `--pages`, `--lines` vagy `--percent`: Csak egy rész konvertálása, például `--pages 5-10,55`.
* `--ocr-image-pages`: A szkennelt oldalak felismerése szövegfelismeréssel.
* `--layout`: A PDF-oldalak olvasási módja: `automatic`, `columns`, `lines` vagy `drawn-lines`.
* `--metadata`: A cím, a szerző és a többi adat megjelenítése.
* `--password`: A dokumentum jelszava.
* `--no-prompt`: Soha nem áll meg jelszót kérni. Szkriptekhez való.
* `--list-formats`: A `pb` által olvasható összes formátum listázása.

Webhivatkozásokat is megadhat. A `?` vagy `&` karaktert tartalmazó hivatkozást tegye idézőjelek közé.

## Ha valami nem működik

### Probléma jelentése

Válassza a Súgó menü Probléma jelentése parancsát, és írja le, mit csinált, amikor a hiba történt. A Paperback elküldi a naplóját, hacsak ki nem kapcsolja az „A napló csatolása” jelölőnégyzetet, az Előnézet gomb pedig megmutatja az elküldendő adatokat. Adja meg az e-mail-címet, ha választ szeretne kapni. Ha a Paperback összeomlik, a következő indításkor felajánlja a hibajelentést.

A [támogatási oldalról](https://paperback.dev/support) is írhat nekem. Ha egy adott könyv okozza a problémát, lehetőség szerint küldje el azt is.

### JAWS és a braille-kijelzők

Ha a JAWS-t braille-kijelzővel használja, előfordulhat, hogy a hosszú bekezdések csonkán jelennek meg, amikor előre léptet. A Bekezdés felolvasása parancs is érintett. Ez a hiba a JAWS RICHEDIT50W szövegvezérlő-kezelésében van, nem a Paperbackben, és a javítása elég sokáig váratott magára, tekintve, hogy a Vispero mennyire lelkes a nyílt forráskódú szoftverekkel kapcsolatos hibajelentések megválaszolásában.

A megoldást a JAWS vitacsoportjában találták meg, hónapokig tartó várakozás után. Szerkessze a `paperback.jcf` fájlt, és állítsa a „Braille-leképezés és léptetés” beállítást „Ha van, mindig a DOM használatával.” értékre. Kapcsolja be a „Szöveg léptetése bekezdésenként” beállítást is, különben a kijelző ugyanazon a bekezdésen marad.

### A JAWS nem olvassa fel a Paperback üzeneteit

Ha a JAWS semmit sem mond, amikor egy címsor nélküli dokumentumban megnyomja a `H` billentyűt, nyomja meg az `Insert+6` billentyűkombinációt a megnyitott Paperbackben, így eljut a Beállítási központba. Keressen az „értesítés” szóra, és jelölje be az „Elérhető értesítési események engedélyezése” jelölőnégyzetet. Ez a beállítás csak a Paperbackre vonatkozik.

### A fájl nem nyílik meg

* Ha a Paperback nem ismeri fel a fájl típusát, megkérdezi, hogyan szeretné megnyitni.
* Ha a dokumentum jelszóval védett, a Paperback elkéri a jelszót.
* A Paperback nem tudja megnyitni a DRM-mel védett könyveket, köztük a legtöbb Kindle-könyvet.

### Frissítések

A Paperback az indításkor frissítéseket keres. Ha elutasít egy frissítést, 12 óráig nem kérdez rá újra. Ezt módosíthatja vagy kikapcsolhatja a Beállítások Általános lapján. A Súgó > Frissítések keresése parancs mindig keres frissítést.

## Támogatott nyelvek

A Paperback angol nyelvű, emellett az alábbi nyelveken is elérhető. Ha szeretné hozzáadni a saját nyelvét, vagy javítani valamelyik fordítást, olvassa el a [fordítási útmutatót](https://paperback.dev/translations).

* bosnyák
* cseh
* holland
* finn
* francia
* német
* magyar
* japán
* lengyel
* portugál (Brazília)
* orosz
* egyszerűsített kínai
* szerb
* spanyol
* ukrán
* vietnami

## Köszönetnyilvánítás
### Fejlesztés
* Quin Gillespie: fő fejlesztő és a projekt alapítója.
* Aryan Choudhary: fő közreműködő.

### Adományok
Az alábbiak kisebb-nagyobb összeggel támogatták a Paperback fejlesztését. Ha adományoz, a neve nem kerül fel automatikusan erre a listára: csak azokat veszem fel, akik szeretnék, hogy az adományuk nyilvános legyen.

Megjegyzés: a nyilvános GitHub-támogatást (GitHub Sponsors) elegendő oknak tekintem ahhoz, hogy valaki automatikusan felkerüljön erre a listára.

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

## Változásnapló

A [változásnapló](https://paperback.dev/changelog-hu.html) felsorolja az egyes verziók újdonságait.
