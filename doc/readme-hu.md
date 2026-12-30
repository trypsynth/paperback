<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback – 1.3-as verzió

## Bevezetés

A Paperback e-könyvek, dokumentumok és hangoskönyvek olvasóprogramja. Az EPUB-könyvek, PDF-fájlok, Word-fájlok és más dokumentumok egymás mellett, külön lapokon nyílnak meg, és mindegyikben ugyanazokkal a parancsokkal navigálhat, kereshet és helyezhet el könyvjelzőt. Bármelyiket fel is tudja olvasni.

A Paperback teljes mértékben együttműködik a képernyőolvasókkal, de nem csak vak olvasóknak készült: a betűtípust, a betűméretet, a színeket és a térközöket is saját igény szerint választhatja meg.

## Rendszerkövetelmények

A Paperback Windows 10 vagy újabb, macOS 15 vagy újabb, valamint a legtöbb Linux-rendszeren fut. iPhone-on és iPaden iOS 17 vagy újabb, Androidon pedig Android 7 vagy újabb szükséges hozzá. A telefonos alkalmazások az App Store-ban és a Google Playen érhetők el.

## Funkciók

* Az olvasás megkezdéséhez semmi mást nem kell telepíteni.
* A nagy könyvek is egy pillanat alatt megnyílnak, még régi számítógépen is.
* Tetszőleges számú dokumentumot tarthat megnyitva lapokon.
* Minden megnyitott dokumentumban pontosan megjegyzi az olvasási pozíciót.
* Ha kéri, megjegyzi, mely dokumentumok voltak megnyitva a program bezárásakor, és a következő indításkor újra megnyitja őket.
* Számos képernyőolvasó böngészési módjához hasonló navigációs funkciókat kínál, amelyekkel gyorsan és egyszerűen mozoghat a dokumentumokban.
* Sokoldalú keresési párbeszédpanel, többek között keresési előzményekkel és a reguláris kifejezések támogatásával.
* Teljesen hordozható módon is futtatható, de telepíthető is, ekkor a fájltársítások automatikusan beállnak.
* Több mint húsz formátumot nyit meg; ezeket a Jelenleg támogatott fájltípusok című rész sorolja fel.
* A könyvet úgy tördeli, hogy látva is kényelmesen olvasható legyen: a képek a helyükön maradnak, a címsorok körül hely van, választható a papírszínű oldal, a Beállítások > Megjelenés alatt pedig a sorok hossza nagyjából a megadott számú karakterre korlátozható, így a képernyőolvasó is soronként olvassa őket.
* Bármelyik dokumentumot felolvassa a kiválasztott beszédhangon, tetszőleges sebességgel.
* Hangoskönyveket is lejátszik, állítható sebességgel és olyan könyvjelzőkkel, amelyek a pontos időpontot jegyzik meg.
* A szkennelt PDF-oldalakat a Windows és a macOS beépített szövegfelismerésével, Linuxon pedig a Tesseract segítségével teszi olvashatóvá.
* Papírdokumentumokat szkennel síkágyas vagy lapadagolós szkennerről, minden lépést hangosan bejelent, és a szöveget szövegfelismeréssel olvashatóvá teszi.
* Könyvjelzők és jegyzetek, hogy megjelölhesse, hol tart, és később visszatérhessen oda.
* Minden billentyűparancs módosítható.
* Dokumentumokat közvetlenül http- és https-hivatkozásokról is megnyit, és újra letölti őket, amikor ismét megnyitja őket, vagy megnyomja az `F5` billentyűt; az olvasási pozíció és a könyvjelzők ilyenkor is megmaradnak. A korábban megnyitott dokumentumok visszaállításakor a hivatkozásról megnyitottak közül a legfeljebb 2 MB méretűeket tölti le újra.
* Része a `pb` parancssori eszköz, amely bármely támogatott dokumentumot HTML-ként, Markdownként vagy egyszerű szöveges formátumba alakít. Egyszerre tetszőleges számú dokumentumot feldolgoz, a `*.pdf` és a hasonló mintákat maga bontja ki, így ugyanaz a parancssor Windowson is működik, és dokumentumonként egy fájlt írhat egy mappába, így több dokumentumot egy időben konvertálhat (`--jobs` beállítja, hány fájlt). A `--files-from` kapcsolóval a dokumentumok listáját fájlból vagy a szabványos bemenetről (stdin) is beolvashatja, és közvetlenül http- és https-hivatkozásokról is konvertálhat dokumentumokat.
* Windowson és macOS-en a Pneuma Solutions akadálymentesítő szolgáltatásával, a Scribe for Documents segítségével is konvertál dokumentumokat, és az eredményt már érkezés közben olvashatja.

## Képernyőolvasó-kompatibilitás

A Paperback minden elterjedt képernyőolvasóval jól működik. A JAWS felhasználóinál azonban két ismert probléma van.

### A JAWS és a braille-kijelzők

Ha a JAWS-t braille-kijelzővel használja, előfordulhat, hogy a hosszú bekezdések csonkák lesznek, amikor a kijelző navigációs gombjaival előre léptet. A hiba a Bekezdés felolvasása parancsot is érinti. Ez a JAWS hibája a RICHEDIT50W szövegvezérlő kezelésében, nem magáé a Paperbacké, és elég sokáig tartott, mire megoldódott – ami nem meglepő, ha figyelembe vesszük, milyen lelkesen szokott reagálni a Vispero a nyílt forráskódú szoftverekkel kapcsolatos hibajelentésekre.

A megkerülő megoldás, amely hónapokig tartó várakozás után végül a JAWS vitacsoportjában került elő: szerkessze a `paperback.jcf` fájlt, és a „Braille-leképezés és léptetés” beállításnál válassza a „Ha van, mindig a DOM használatával.” lehetőséget. Érdemes a „Szöveg léptetése bekezdésenként” beállítást is bekapcsolni, különben a kijelző az aktív bekezdésen marad, és nem lép tovább. Ha mindkét beállítás érvényben van, a léptetésnek megfelelően kell működnie.

### A JAWS és a Paperback üzenetei

A Paperback az olyan üzeneteket, mint a „Nincsenek oldalak.” vagy az „Ehhez a dokumentumhoz nem tartozik hang.”, akadálymentességi értesítésként küldi; ez teszi lehetővé, hogy a képernyőolvasó akkor is kimondja őket, ha éppen mást mond. A JAWS csak akkor reagál ezekre, ha az alkalmazáshoz be van kapcsolva az „Elérhető értesítési események engedélyezése” beállítás, egyes gépeken pedig nincs bekapcsolva.

Ha a JAWS semmit sem mond, amikor olyan billentyűt nyom meg, amelynek valamit be kellene jelentenie, nyissa meg a Beállítási központot, miközben a Paperback van előtérben (`Insert+6`), keressen rá az „értesítés” szóra, és jelölje be az „Elérhető értesítési események engedélyezése” beállítást. Ez a `paperback.jcf` fájlba írja a beállítást, így csak a Paperbackre vonatkozik.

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

## Dokumentumok szkennelése

A Fájl > Dokumentum szkennelése paranccsal papírt szkennelhet a szkennerével, és a Paperback olyan dokumentumként nyitja meg, amelyet olvashat, kereshet benne és exportálhat. A Paperback a rendszer saját szkennelési támogatását használja: Windowson a Windows Image Acquisition (WIA), macOS-en az Image Capture (Képletöltés), Linuxon a SANE szolgáltatást. Azok a hálózati szkennerek, amelyek a rendszer saját szkennelőalkalmazásával működnek, itt is működnek, külön illesztőprogram nélkül. Szkennerablak soha nem jelenik meg: helyette a Paperback minden lépést bejelent.

### Szkenner kiválasztása

Az első alkalommal a Paperback megkeresi a szkennereket, ami néhány másodpercig tarthat, és felsorolja őket. Ezután a legutóbb használt szkennert használja, így egy szkenneléshez elég egy menüpont és egy Enter. Másik szkenner használatához válassza a Dokumentum szkennelése párbeszédpanelen a Más szkennerek keresése gombot.

A Dokumentum szkennelése párbeszédpanelen a következőket választhatja ki:

* Forrás: Síkágyas (az üveg), Lapadagoló, egyoldalas vagy Lapadagoló, kétoldalas. Csak azok a források jelennek meg, amelyek a szkenneren rendelkezésre állnak.
* Szín: Szürkeárnyalatos (ez az alapértelmezés) vagy Színes. A szövegfelismerés a szürkeárnyalatos képet ugyanolyan jól olvassa, mint a színeset, a szürkeárnyalatos oldalak pedig harmadakkorák.
* Felbontás: alapértelmezés szerint 300 DPI, ezen működik legjobban a szövegfelismerés. Nem minden szkenner kínál minden felbontást; ha a szkenner nem tudja a kiválasztottat, a Paperback jelzi.
* Üres oldalak kihagyása, a lapadagolóhoz. Csak akkor van bekapcsolva, ha bekapcsolja. Lásd lent.

A Paperback ezeket a beállításokat szkennerenként külön megjegyzi.

### Szkennelés síkágyas szkennerrel

Tegye az oldalt az üvegre, írott oldalával lefelé, és válassza a Szkennelés gombot. A Paperback beszkenneli, szövegfelismeréssel elolvassa, megnyitja a dokumentumot, és bejelenti az oldalszámot és a talált szavak számát, például: „1. oldal: 245 szó.” A szóközök nélkül írt nyelveknél, például a kínainál, a japánnál vagy a thainál, ehelyett a karaktereket számolja. Ezután tegye az üvegre a következő oldalt, és a szkenneléshez nyomja le az Enter, a befejezéshez az Escape billentyűt. A befejezés után a dokumentum első oldalára kerül.

### Szkennelés lapadagolóval

Tegye be a lapokat, és válassza a Szkennelés gombot. A Paperback mindet beszkenneli, az első oldalt a szövegfelismerés után bejelenti, utána pedig néhány másodpercenként elmondja, hány oldalnál tart, hogy a beszéd ne maradjon le a lapadagoló mögött. Minden oldal megmarad; amelyiken nincs semmi, arról jelzi, hogy üresnek tűnik, mert lehet, hogy fordítva volt. Amikor a lapadagoló kiürül, bejelenti, hány oldalt szkennelt, majd azt, amit az egyes oldalakon észrevett (elforgatva, üres, nem áll egyenesen). Ha további oldalakat szeretne ugyanabba a dokumentumba szkennelni, tegye be őket, és nyomja le az Enter billentyűt; a befejezéshez nyomja le az Escape billentyűt. Ha az Escape billentyűt akkor nyomja le, amikor a lapadagoló még szkennel, a Paperback a leállítás előtt rákérdez.

A Lapadagoló, kétoldalas forrás minden lap elejét és hátulját beszkenneli, és mindkettőt megtartja.

Ha bejelöli az Üres oldalak kihagyása jelölőnégyzetet, a Paperback kihagyja az üres oldalakat (kétoldalas szkennelésnél a lapok üres oldalát is), így az egyoldalasan nyomtatott kötegből csak a nyomtatott oldalak maradnak meg, kétoldalas szkennelésnél akkor is, ha a köteget bármelyik oldalával felfelé tette be. Egy oldal akkor számít üresnek, ha nincs rajta semmi, vagy csak a vékony papír túloldaláról átütő írás látszik rajta. Az az oldal, amelyen van valami, de a szövegfelismerés nem tudja elolvasni (például fénykép, kézírás, számtáblázat, vagy olyan nyelvű szöveg, amelyre a szövegfelismerés nincs beállítva), megmarad, és a Paperback jelzi, hogy nem talált rajta szöveget. A beállítás alapértelmezés szerint ki van kapcsolva, mert egy csak halvány aláírást tartalmazó oldal is tűnhet üresnek. Ha be van kapcsolva, a végén a Paperback összegzi az eredményt, például: „5 lap, 7 oldal, 3 üres oldal kihagyva.” Ha egymás után több oldalon van valami, de olvasható szöveg nincs, a Paperback figyelmeztet, hogy a szövegfelismerés nyelve talán nem egyezik a dokumentuméval.

A dokumentum az első oldal szövegfelismerése után nyílik meg, a további oldalak pedig a felismerésük után jelennek meg benne, így megnézheti, ami már megvan, miközben a többit szkenneli. Amíg a Szkennelés ablak nyitva van, a dokumentum nagyjából másodpercenként frissül; az ablak bezárása után a még feldolgozás alatt álló oldalak a feldolgozás végén, egyszerre kerülnek bele, így olvasás közben nem változik meg a kurzor alatti szöveg, és a Paperback ekkor bejelenti a végleges oldalszámot. Addig a szkennelés nem menthető és nem zárható be, a kilépés pedig előbb rákérdez, mert az utolsó oldalak elvesznének.

Ha egy oldal nem menthető, például mert megtelt a lemez, a Paperback leállítja a szkennelést, és jelzi ezt; az előtte szkennelt oldalak megmaradnak.

### Ha egy oldallal gond van

A Paperback egyszerű szavakkal szól, ha valami nincs rendben egy oldallal:

* A fejjel lefelé álló vagy 90 fokkal elfordult oldalt automatikusan a helyes állásba forgatja, és röviden jelzi is, például: „3. oldal: fejjel lefelé állt, kijavítva.” Ilyenkor nincs teendője.
* Az üres oldal általában azt jelenti, hogy fordítva került a szkennerbe. Síkágyas szkennernél a Paperback megáll, és megkérdezi: fordítsa meg az oldalt, és válassza az Újraszkennelés gombot, vagy válassza a Kihagyás gombot, és az oldal kimarad. Lapadagolónál az üres oldal megmarad, és a Paperback bejelenti, hogy üresnek tűnik, kivéve, ha az Üres oldalak kihagyása be van kapcsolva: ekkor kimarad, és a Paperback megszámolja.
* Ha nagyon kevés a szöveg, vagy a szöveg a kép széléig ér, lehet, hogy az oldal nem áll egyenesen. A Paperback jelzi ezt, de nem áll meg: síkágyas szkennernél a Következő oldal szkennelése mellett megjelenik az Újraszkennelés gomb. Igazítsa meg az oldalt, és válassza az Újraszkennelés gombot, ha a helyére újra szeretné szkennelni, vagy egyszerűen nyomja le az Enter billentyűt, és folytassa a következő oldallal. Lapadagolónál a Paperback megmondja, melyik oldalról van szó.

### A szkennelés mentése

Az új szkennelés félkész munka: a mentéséig a Paperback beállítási mappájának `scans` mappájában marad. Ha meg szeretné tartani, válassza a Fájl > Szkennelés mentése másként parancsot, és adja meg, hová kerüljön. A Paperback az oldalak képeiből képregényarchívumot (`.cbz`) készít, amelyet a Paperback és más képregény-olvasók is megnyitnak. A felismert szöveg az archívumban, az egyes oldalak mellett tárolódik, így újbóli megnyitáskor, akár egy másik számítógépen is, nem fut le újra a szövegfelismerés; a többi képregény-olvasó egyszerűen nem veszi figyelembe. Mentés után a mentett példány lesz megnyitva a Paperbackben.

Szkennelés küldéséhez vagy nyomtatásához válasszon másik fájltípust a Szkennelés mentése másként párbeszédpanelen:

* JPEG-képek (`.jpg`): minden oldalt külön képként ment. Ha csak egy oldal van, az a megadott nevet kapja, több oldalnál pedig a név után az oldal száma áll, például `Receipt 1.jpg` és `Receipt 2.jpg`.
* PDF-dokumentumok (`.pdf`): az összes oldalt egyetlen fájlban tartja, mindegyiket a papíron mért méretében.

Mindkettő csak az oldalak képét tartalmazza, a Paperback által felismert szöveget nem, ezért a szkennelés nyitva marad, és továbbra is mentetlennek számít. Ha egy nem mentett szkennelés bezárásakor, a Paperback kérdésére választja valamelyiket, a Paperback a fájl mentése után bezárja és törli a szkennelést.

Ha olyan szkennelést zár be, amelyet még nem mentett, a Paperback megkérdezi, hogy menti-e előbb. Ha a Ne mentse gombot választja, a szkennelés törlődik.

A Paperback soha nem töröl olyan szkennelést, amelynek a törlését nem kérte. Ha kilépéskor egy szkennelés még nyitva van, a következő indításkor visszakerül, ha a Paperback úgy van beállítva, hogy újra megnyissa a dokumentumokat. Ha nem így van beállítva, vagy a szkennelés nem nyílt meg újra, a Paperback induláskor bejelenti, hány nem mentett szkennelést talált az előző alkalomról, és felajánlja a megnyitásukat: válassza a Megnyitás, a Törlés (ez megerősítést kér) vagy a Később gombot, ha azt szeretné, hogy legközelebb újra rákérdezzen. Ha a Paperback egy oldal hozzáadása közben váratlanul leállt, a következő indításkor helyreállítja a szkennelést: minden teljes oldal megmarad, és a Paperback ezt jelzi is.

Ha csak a szöveget szeretné menteni, használja a Fájl > Exportálás menü Exportálás egyszerű szövegként vagy Exportálás Markdownként parancsát. Egy oldal újbóli felismeréséhez használja az Aktuális oldal szövegfelismerése parancsot (`Ctrl+Shift+R`).

Linuxon a szkenneléshez SANE szükséges: telepítse a csomagkezelővel a `sane-utils` csomagot, hálózati szkennerekhez pedig a `sane-airscan` csomagot is. Ha a SANE nincs telepítve, a Paperback jelzi.

## Billentyűparancsok

A Paperback elsősorban billentyűzetes használatra készült. Az alábbiakban a jelenlegi billentyűparancsok olvashatók.

Az alábbi billentyűparancsok a Windowsra vonatkoznak. Ahol a macOS eltér, a megfelelő billentyűparancs zárójelben szerepel – főleg azért, mert ezen a platformon a Ctrl+G, a Ctrl+W és az Alt+Balra/Jobbra nyíl már más rendszer- vagy alkalmazáskonvenciókhoz tartozik. macOS-en a Ctrl helyett a Cmd billentyűt kell használni ott is, ahol nincs külön macOS-billentyűparancs feltüntetve: a `Ctrl+R` például `Cmd+R`.

Az írásjelekre vonatkozó billentyűparancsok az amerikai billentyűzet billentyűiről kapták a nevüket. Más billentyűzetkiosztás esetén nyomja meg az ugyanazon helyen lévő billentyűt, függetlenül annak feliratától: magyar billentyűzeten az `é` feliratú billentyű `;` szerepét tölti be, az `á` feliratú pedig `'` szerepét, így a `Ctrl+'` a Ctrl billentyűt és az `á` billentyűt jelenti. Windowson és macOS-en a menükben a saját kiosztásának megfelelő billentyűk jelennek meg, Windowson pedig a Billentyűparancsok testreszabása ablakban is.

### Fájl menü

* `Ctrl+O`: Dokumentum megnyitása.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Dokumentum megnyitása webcímről.
* A Dokumentum szkennelése és a Szkennelés mentése másként parancsnak nincs saját billentyűparancsa; a Billentyűparancsok testreszabása ablakban adhat nekik egyet.
* `Ctrl+F4` (macOS: `Cmd+W`): Az aktuális dokumentum bezárása.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Az összes megnyitott dokumentum bezárása.
* `Ctrl+Shift+T`: A legutóbb bezárt dokumentum ismételt megnyitása.
* `Ctrl+R`: Az „Összes dokumentum” párbeszédpanel megjelenítése (a Legutóbbi dokumentumok almenüből).
* `Ctrl+Shift+C`: A fájl megjelenítése a mappájában.
* `Ctrl+Shift+E`: Dokumentumadatok exportálása (`.paperback`).
* `Ctrl+Alt+E`: Könyvjelzők és jegyzetek exportálása olvasható szöveg- vagy HTML-fájlként.
* `Ctrl+Shift+I`: Dokumentumadatok importálása (`.paperback`).
* `Ctrl+E`: Az aktuális dokumentum exportálása egyszerű szövegként.
* `Ctrl+Q`: Kilépés (Windowson és Linuxon; macOS-en az alkalmazásmenüben található, ott `Cmd+Q`).

### Szerkesztés menü

* `Ctrl+F`: A Keresés párbeszédpanel megjelenítése.
* `F3` (macOS: `Cmd+G`): Következő keresése.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Előző keresése.
* `Alt+F9` (macOS: `Cmd+F9`): A kijelölés elejének megjelölése, hogy innen addig, ameddig eljut, egyetlen lépésben kimásolhasson mindent.
* `Alt+F10` (macOS: `Cmd+F10`): Minden szöveg másolása a kijelölés megjelölt elejétől az aktuális pozícióig.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Visszaugrás a kijelölés megjelölt elejére; a jelölés megmarad.
* `F6`: A kijelölés fokozatos bővítése szavanként, mondatonként, soronként, bekezdésenként, oldalanként, végül a teljes dokumentumra. macOS-en és Linuxon a sor lépése kimarad, mert ugyanazt a szöveget jelölné ki, mint a bekezdés lépése.
* `Shift+F6`: A fokozatos kijelölés szűkítése egy szinttel, a korábbi kijelölési határok visszaállításával.
* `Ctrl+F6` (macOS: `Cmd+F6`): Az aktuálisan kijelölt szöveg felolvasása (ha a kijelölés teljes oldalakból áll, vagy a teljes dokumentum, csak a kijelölt rész bejelentése, például „Oldal kijelölve.”, „2 oldal kijelölve.” vagy „Dokumentum kijelölve.”).

### Nézet menü

* `F5`: Az aktuális dokumentum ismételt beolvasása a lemezről, illetve újbóli letöltése, ha hivatkozásról nyitotta meg. Attól függetlenül működik, hogy a Beállításokban be van-e kapcsolva a „Módosult dokumentumok automatikus újratöltése” beállítás.
* `Ctrl+Alt+W`: Sortörés be- és kikapcsolása.
* `F11` (macOS: `Control+Cmd+F`, azaz Control+Command+F): Teljes képernyő be- és kikapcsolása.
* `Ctrl+Shift+V`: Az aktuális tartalom megnyitása webes nézetben.
* `Ctrl+U`: A dokumentum forrásának megtekintése új lapon.

Ha egy egyszerű szöveges, HTML-, Markdown- vagy reStructuredText-dokumentum betűi hibásan jelennek meg, válassza ki a dokumentum eredeti karakterkódolását a Nézet > Újranyitás kódolással menüpontban. A Paperback ebben a kódolásban olvassa be újra a dokumentumot, és megjegyzi azt az adott dokumentumhoz. Az Automatikus felismerés visszaadja a kódolás megállapítását a Paperbacknek.

### Ugrás menü

* `Ctrl+T`: A tartalomjegyzék megjelenítése.
* `F7`: Az elemlista megjelenítése.
* `Ctrl+G` (macOS: `Cmd+L`): Ugrás sorra.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Ugrás adott százalékra.
* `Ctrl+P`: Ugrás oldalra (ha az aktuális dokumentum támogatja).
* `=`: Az aktuális olvasási százalék és oldal bejelentése, például „15%, 30. oldal”. Az oldalszám nélküli dokumentumoknál az oldal kimarad. A hangoskönyvben az eddigi lejátszási idő és a teljes hossz is megjelenik, például „15%, 1:02:03 / 10:30:00”.
* `Alt+Left` (macOS: `Cmd+[`): Visszalépés a navigációs előzményekben.
* `Alt+Right` (macOS: `Cmd+]`): Előrelépés a navigációs előzményekben.
* `[`: Előző szakasz.
* `]`: Következő szakasz.
* `Shift+H`: Előző címsor.
* `H`: Következő címsor.
* `Shift+1`-től `Shift+6`-ig: Előző 1–6. szintű címsor.
* `1`-től `6`-ig: Következő 1–6. szintű címsor.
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
* `Shift+,`: Ugrás az aktuális tároló (lista vagy táblázat) elejére.
* `,`: Ugrás az aktuális tároló (lista vagy táblázat) vége mögé.

### Könyvjelzők menü

* `Ctrl+Shift+B`: Könyvjelző hozzáadása vagy eltávolítása az aktuális kijelölésnél vagy a kurzornál.
* `Ctrl+Shift+N`: Könyvjelzőjegyzet hozzáadása vagy szerkesztése az aktuális kijelölésnél vagy a kurzornál.
* `Shift+B`: Előző könyvjelző.
* `B`: Következő könyvjelző.
* `Shift+N`: Előző jegyzet.
* `N`: Következő jegyzet.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, azaz a fizikai Control billentyű, nem a Cmd): Az aktuális pozíción lévő jegyzet szövegének megtekintése.
* `Ctrl+B`: Ugrás könyvjelzőre vagy jegyzetre (az összes közül).
* `Ctrl+Alt+B`: Ugrás könyvjelzőre (csak a könyvjelzők közül).
* `Ctrl+Alt+M`: Ugrás jegyzetre (csak a jegyzetek közül).
* `/`: Az ideiglenes könyvjelző beállítása.
* `\`: Ugrás az ideiglenes könyvjelzőre.

### Hang menü

* `Ctrl+Space` (macOS: `Control+Space`, azaz a fizikai Control billentyű, mivel a Cmd+Space a Spotlightot nyitja meg): Az audionarráció lejátszása vagy szüneteltetése.
* `Ctrl+J`: Ugrás a felvétel egy adott helyére. Írja be így: `1:23:45`, `23:45` vagy `45` másodperc, vagy a `+` vagy `-` jellel módosítsa az aktuális pozícióból, például `+5:00`. A párbeszédpanel mutatja, hogy hol tart a felvételben, és a könyv teljes hossza.
* `Shift+=`: Annak bejelentése, hol tart az aktuális fejezetben, és mennyi van még hátra belőle, például „3. fejezet, 4:10 / 12:00, 7:50 van hátra”. Hangfelvétel nélküli könyvben a fejezeten belüli százalék és a fejezetből hátralévő szavak száma, például „3. fejezet, 42%, 1850 szó van hátra”.
* `'`: Az audionarráció előretekerése.
* `;`: Az audionarráció visszatekerése.
* `Shift+'`: A léptetési időegység növelése.
* `Shift+;`: A léptetési időegység csökkentése.
* `Ctrl+Shift+.`: Az audionarráció gyorsítása.
* `Ctrl+Shift+,`: Az audionarráció lassítása.
* `Ctrl+'`: Az audionarráció hangosítása.
* `Ctrl+;`: Az audionarráció halkítása.

### Eszközök menü

* `Ctrl+W` (macOS: `Control+W`, azaz a fizikai Control billentyű, nem a Cmd): Az aktuális dokumentum szavainak száma.
* `Ctrl+I`: A dokumentuminformációk megjelenítése.
* `Ctrl+Shift+O`: Szkennelt PDF-oldalak egy tartományának szövegfelismerése.
* `Ctrl+Shift+R`: A kurzornál lévő PDF- vagy képregénylap szövegfelismerése, az esetleges meglévő szöveg helyettesítésével.
* `Ctrl+Shift+S`: Az elalvási időzítő be- és kikapcsolása.
* `Ctrl+,`: A Beállítások megnyitása (macOS-en az alkalmazásmenüben).

### Súgó menü

* `Ctrl+F1`: A Paperback névjegyének megjelenítése.
* `F1`: A súgó megtekintése az alapértelmezett böngészőben.
* `Shift+F1`: A súgó megtekintése a Paperbackben.
* `Ctrl+Shift+U`: Frissítések keresése.
* `Ctrl+D`: Az adományozási oldal megnyitása az alapértelmezett böngészőben.

### További billentyűk a dokumentumnézetben

* `Delete` / `Numpad Delete` a lapsávon: A kijelölt dokumentumlap bezárása.
* `Ctrl+1`-től `Ctrl+9`-ig (macOS: `Cmd+1`-től `Cmd+9`-ig) a dokumentum szövegében vagy a lapsávon: Ugrás az első kilenc megnyitott dokumentumra, a megnyitásuk sorrendjében.
* `Ctrl+Tab` és `Ctrl+Shift+Tab`: Ugrás a következő vagy az előző megnyitott dokumentumra; az utolsó után az első, az első előtt az utolsó következik.
* `Enter` vagy `Space` a dokumentum szövegében: A kurzornál lévő hivatkozás követése, illetve táblázat- vagy képletnézet megnyitása.
* `Enter` egy szkennelt PDF-oldalon: Az oldal szövegfelismerése.
* `Enter` egy olyan képen, amely nem hivatkozás: A képből felismert szöveg megjelenítése egy olyan nézetben, amelyet az `Escape` bezár. A kép maga nem változik, és a dokumentum szövege sem.
* `Shift+F10` vagy a helyimenü-billentyű a dokumentum szövegében: A helyi menü megnyitása. Ha a kurzor egy PDF-, EPUB-, HTML-, Markdown-, CHM-, FB2-dokumentum vagy képregény képén áll, a kép fájlba menthető, Windowson és macOS-en pedig a képen lévő szöveg is felismerhető. Így olvasható el az olyan kép is, amely egyben hivatkozás.

## Frissítések

A Paperback indításkor frissítést keres, hacsak ki nem kapcsolja ezt a Beállítások Általános lapján. Ha nemet mond egy frissítésre, a Paperback 12 óráig indításkor sem kérdez rá újra. Ugyanezen a lapon ezt 1 órára vagy 1 napra módosíthatja, vagy beállíthatja, hogy már a következő indításkor kérdezzen rá. A Súgó menü Frissítések keresése parancsa mindig azonnal keres.

## Scribe for Documents

A Scribe for Documents a Pneuma Solutions online szolgáltatása, amely akadálymentessé teszi a dokumentumokat: felismeri a szkennelt oldalak szövegét, és leírja a képeket. Windowson és macOS-en a Paperback elküldhet neki egy dokumentumot, és megnyitja, amit visszakap. Scribe-fiók szükséges hozzá, és a konvertálás a dokumentum minden oldalához egy Scribe-oldalt használ fel.

* **Bejelentkezés:** a Beállítások Scribe lapján a Bejelentkezés gomb megnyitja a böngészőt. Jelentkezzen be ott, majd térjen vissza a Paperbackhez. A lap ezután megjeleníti a fiókot és azt, hány oldala maradt, a Fiók kezelése gomb pedig megnyitja a fiókot a Scribe webhelyén. A Paperback a bejelentkezést Windowson a Hitelesítőadat-kezelőben, macOS-en a Kulcskarikában tárolja, a Kijelentkezés pedig törli.
* **A konvertálás alapértelmezései:** a Scribe lapon a fiók alapértelmezéseit is beállíthatja az új konvertálásokhoz: a nyelvet és a dialektust, a beszédhangot, annak nemét és beszédsebességét, valamint a braille-táblát és a soronkénti cellák számát. Ezek az alapértelmezések közösek a Scribe webhelyével és alkalmazásaival. Az OK gomb megnyomásakor mentődnek.
* **Szolgáltatások > Scribe > Dokumentum konvertálása:** konvertálja a megnyitott dokumentumot, vagy egy másikat, amelyet kiválaszt. Indítás előtt a Paperback bejelenti, hány oldalt használ fel, és hány marad. Ha nincs elég oldala, a Scribe az első oldalakat konvertálja, ingyenes előnézetként. A dokumentum az oldalak érkezésével együtt telik meg, így már a konvertálás vége előtt elkezdheti olvasni. PDF esetén az állapotsor megjeleníti, mennyi van már konvertálva. A megnyitott dokumentum konvertálása a dokumentum saját lapján jelenik meg.
* **Szolgáltatások > Scribe > Saját dokumentumok:** felsorolja a Scribe-fiók dokumentumait, így újra megnyithat egyet, fájlba mentheti, vagy áthelyezheti a kukába. A „Mentés másként” EPUB-könyvként, Word-dokumentumként, PDF-fájlként, weboldalként, braille-fájlként, DAISY hangoskönyvként, MP3 hangfájlként vagy MOBI-könyvként menti a dokumentumot, majd felajánlja a megnyitását. A fájl elkészítése eltarthat egy ideig. Ha megszakítja, a Scribe folytatja, és a „Mentés másként” ismételt választásakor onnan folytatódik. A kukába helyezett dokumentumot a Scribe 7 nap múlva véglegesen törli.

A Paperback nem tárol másolatot a konvertálásokról: azok a Scribe-fiókban maradnak. Ha meg szeretné őrizni az olvasási pozíciót és a könyvjelzőket, mentse a konvertált dokumentumot fájlként, és azt olvassa.

## iOS és Android

Az iOS- és az Android-alkalmazás ugyanazt az olvasómotort használja, mint az asztali változat, így ugyanazokat a formátumokat nyitja meg, és ugyanúgy jegyzi meg, hol tart. Úgy készültek, hogy iOS-en a VoiceOverrel, Androidon a TalkBackkel lehessen használni őket.

### Dokumentumok megnyitása

* Használja a Könyv megnyitása gombot, vagy nyisson meg egy dokumentumot a Fájlok alkalmazásból vagy egy másik alkalmazásból, és válassza a Paperbacket.
* Ha nincs megnyitott dokumentum, a Mintakönyv kipróbálása megnyitja az alkalmazáshoz mellékelt, illusztrált, angol nyelvű *Alice Csodaországban* című könyvet. iOS-en a Fájlok alkalmazásban, a Paperback mappájában van elmentve, ott törölheti is.
* Androidon a Beállításokban bekapcsolhatja a beépített fájlböngészőt is. Ehhez a „Hozzáférés az összes fájlhoz” engedély szükséges, cserébe a nagy fájlokat azonnal megnyitja, és nem másolja át őket előbb.
* Ha hosszan megnyomja a Könyv megnyitása gombot, vagy a képernyőolvasó-műveleteit használja, importálhatja vagy exportálhatja egy dokumentum adatait (`.paperback`); ezek ugyanazok a fájlok, amelyeket az asztali alkalmazás is használ. iOS-en így a Legutóbbi dokumentumok is megnyithatók, Androidon pedig egy dokumentum webhivatkozásból is megnyitható.

### Olvasás és hallgatás

Mindkét alkalmazásban kétféleképpen olvashat egy dokumentumot. Szöveges módban a képernyőolvasóval olvassa a szöveget. Felolvasási módban a Paperback olvassa fel a szöveget a Beállításokban kiválasztott beszédhangon, és a háttérben, illetve a zárolási képernyőn is folytatja. A lapok alatti Felolvasás és Olvasás kapcsolóval válthat a két mód között.

A hangoskönyvek, például a DAISY-, M4B- és MP3-könyvek ehelyett a saját hangfelvételüket játsszák le.

Felolvasási módban a képernyő tetején az aktuális fejezet neve látható, a Haladás a könyvben csúszka pedig megmutatja, hol tart a könyvben. Ha felfelé vagy lefelé legyint rajta, vagy húzza, százalékonként lépkedhet a könyvben, hangoskönyvnél pedig a felvételben. Androidon a csúszka alatti „Fejezet haladásának megjelenítése” megmutatja, hol tart a fejezetben, és hány szó van még hátra belőle, például „3. fejezet, 42%, 1850 szó van hátra”. Hangoskönyvben az időt mutatja, például „3. fejezet, 4:10 / 12:00, 7:50 van hátra”. Ha újra rákoppint, elrejti.

### Az olvasósáv

A képernyő alján lévő sávon balról jobbra a következők találhatók:

* A navigációs egység, például bekezdés, címsor, oldal vagy hivatkozás. A módosításához legyintsen rajta felfelé vagy lefelé.
* Az előző, a lejátszás és a következő gomb. Az előző és a következő gomb navigációs egységenként léptet.
* A beszédsebesség. Felfelé vagy lefelé legyintve módosíthatja, milyen gyorsan olvas a Paperback.

A lejátszás gombon felfelé vagy lefelé legyintve is léptethet navigációs egységenként, anélkül hogy az előző vagy a következő gombhoz kellene nyúlnia. Ha csak ezt használja, az „Előző és következő gomb elrejtése” beállítással ezek a gombok nem lesznek a képernyőolvasó útjában. A „Felfelé legyintés előre léptet” beállítással azt adhatja meg, merre léptessen a legyintés.

### Könyvjelzők és jegyzetek

A képernyő tetején lévő könyvjelző gomb megjelöli, hol tart. Ha rákoppint, könyvjelzőt tesz arra a bekezdésre, amelyen áll, ha pedig újra rákoppint, eltávolítja a könyvjelzőt. Ha a bekezdésen már van könyvjelző, a képernyőolvasó azt mondja: „Kijelölve”. Ha a könyvjelzőhöz jegyzet is tartozik, az eltávolítás előtt a program rákérdez.

* Felolvasási módban a könyvjelző a felolvasott bekezdés elejére kerül, így ha visszatér hozzá, a program a bekezdést az elejétől olvassa fel újra. Szöveges módban arra a bekezdésre kerül, amelyen áll.
* Szöveg nélküli hangoskönyvben, például MP3-könyvben a könyvjelző a pontos időpontot őrzi meg, ahogy az asztali verzióban is.
* Ha hosszan megnyomja a könyvjelző gombot, vagy a képernyőolvasó műveleteit használja, jegyzetet adhat hozzá vagy szerkeszthet, illetve megnyithatja a Könyvjelzők listát. Amíg jegyzetet ír, a felolvasás szünetel, és a jegyzet bezárásakor folytatódik.
* Felolvasási módban a bekezdés jegyzete a bekezdés alatt jelenik meg. A szerkesztéséhez koppintson a jegyzetre.
* Szöveges módban minden bekezdéshez tartoznak képernyőolvasó-műveletek: könyvjelző hozzáadása vagy eltávolítása, illetve jegyzet hozzáadása vagy szerkesztése. iOS-en a könyvjelzővel ellátott bekezdés szövege után a VoiceOver azt mondja: „Könyvjelző”, vagy felolvassa a jegyzetet, a Könyvjelzők rotorral pedig ezek között léphet.
* A További lehetőségek menü **Könyvjelzők** eleme felsorolja az összes könyvjelzőt és jegyzetet, az Összes, a Könyvjelzők és a Jegyzetek szűrővel. A lista az aktuális helyhez legközelebbi elemnél nyílik meg. Válasszon ki egyet, és a program odaugrik. A jegyzet szerkesztéséhez vagy a könyvjelző törléséhez iOS-en legyintsen a könyvjelzőn, Androidon nyomja meg hosszan, vagy használja a képernyőolvasó műveleteit.
* Ha a dokumentumban már vannak könyvjelzők, a Könyvjelző is megjelenik az olvasósáv navigációs egységei között, így az előző és a következő gomb a könyvjelzők között lép.

A könyvjelzők és a jegyzetek ugyanazok, mint az asztali verzióban, ezért a dokumentum `.paperback` fájljával a mobil és az asztali verzió között is átvihetők.

### További lehetőségek

A További lehetőségek menüben található minden más, Navigálás és Ez a könyv csoportokba rendezve. Egyes elemek a két alkalmazásban kissé eltérően működnek.

* **Felolvasás (Androidon, szöveges módban):** elindítja és szünetelteti a felolvasást anélkül, hogy kilépne a szöveges módból.
* **Tartalomjegyzék:** a könyv fejezetei, az éppen olvasottnál megnyitva. Válasszon ki egyet, és közvetlenül odaugrik. Az alfejezeteket tartalmazó bejegyzések a képernyőolvasó műveleteivel kibonthatók és összecsukhatók.
* **Könyvjelzők:** a dokumentum könyvjelzői és jegyzetei, ahogy fent olvasható.
* **Elemek:** a dokumentum címsorainak vagy hivatkozásainak listája. iOS-en a Típus választóval, Androidon a lapokkal válthat a kettő között, majd válasszon ki egy elemet, és odaugrik.
* **Keresés:** írja be, mit keres, vagy válasszon egy korábbi keresést a Keresési előzmények közül, és adja meg, hogy megkülönböztesse-e a kis- és nagybetűket, csak teljes szavakra keressen-e, illetve reguláris kifejezést használjon-e. Az Előző keresése és a Következő keresése a találatra ugrik, és bejelenti, hová került, a Keresés pedig nyitva marad, így folytathatja. Felolvasási módban a Keresés navigációs egységként is megjelenik az olvasósávon, így onnan is végiglépkedhet a találatokon. A Beállításokban a Szövegfelolvasás alatt található **Felolvasás leállítása a keresési találatok után** beállítás alapértelmezés szerint be van kapcsolva, és a találatot tartalmazó bekezdés felolvasása után leállítja a felolvasást. Kapcsolja ki, ha a találattól folytatni szeretné a felolvasást; az olvasósáv előző és következő gombja ekkor is a keresési találatok között navigál.
* **Ugrás:** ugrás egy sorra, egy oldalra vagy a dokumentum adott százalékára. Hogy melyikre, azt a Mód választóval adhatja meg.
* **Legutóbbi dokumentumok** (iOS-en a Könyv megnyitása gomb hosszú megnyomásával; ha nincs megnyitott dokumentum, az utolsó néhány a főképernyőn is látható)**:** az összes dokumentum, amelyet valaha megnyitott; mindegyiknél ott áll, hogy „Jelenleg megnyitva”, „Bezárva” vagy „A fájl hiányzik”. Mindegyikhez két képernyőolvasó-művelet tartozik: az Eltávolítás leveszi a listáról, a Megkeresés segítségével pedig megkeresheti azt a dokumentumot, amelynek a fájlja máshová került. A Legutóbbi dokumentumok listájának kiürítése kiüríti a listát, de egyetlen dokumentumot sem töröl.
* **Összes bezárása** (iOS-en bármelyik lap hosszú megnyomásával vagy képernyőolvasó-műveletével, ha egynél több dokumentum van megnyitva)**:** az összes megnyitott dokumentum bezárása.
* **Újranyitás kódolással** (Androidon, egyszerű szöveges, HTML-, Markdown- és reStructuredText-dokumentumoknál)**:** a dokumentumot újra beolvassa a kiválasztott karakterkódolással, ha a betűk hibásan jelennek meg, és megjegyzi a beállítást az adott dokumentumhoz.
* **Dokumentuminformáció:** a cím, a szerző, a fájlnév, az, hogy hol tart a dokumentumban, valamint a szavak, a sorok és a karakterek száma. Hangoskönyvnél azt is mutatja, hány fájlból áll, és ha a Paperback meg tudja állapítani, a fájlok teljes és átlagos lejátszási idejét.
* **Exportálás:** a dokumentum mentése egyszerű szövegként, HTML-ként vagy Markdownként.
* **Elalvási időzítő:** 5, 10, 15, 30, 45 vagy 60 perc, illetve egy saját maga által megadott idő elteltével leállítja a felolvasást. Ha futás közben újra megnyitja, láthatja, mennyi idő van hátra, és le is állíthatja.
* **Súgó:** megnyitja ezt a kézikönyvet.
* **Beállítások:**
    * **Szövegfelolvasás:** a beszédhang, a beszédsebesség és a hangmagasság, a meghallgatásukhoz egy Minta lejátszása gomb, valamint a bekezdések közötti szünet. Androidon a beszédmotor is kiválasztható. iOS-en itt található a kiejtési szótár is: szabályok, amelyek megváltoztatják bizonyos szavak kiejtését, akár minden beszédhangnál, akár csak egyeseknél.
* **Olvashatóság:** szövegméret, sorköz, bekezdésköz, igazítás, nagy kontrasztú szöveg, talpas betűtípus és az alapértelmezés szerint bekapcsolt, meleg tónusú Papírszerű oldal. iOS-en világos és sötét megjelenés is választható. Mindkét alkalmazás megjeleníti a könyv képeit szöveges módban, ahol a képernyőolvasó továbbra is felolvassa a leírásukat.
    * **Működés:** a dokumentumok újbóli megnyitása az alkalmazás indításakor, a lejátszás gombon végzett legyintés iránya, valamint az előző és a következő gomb elrejtése. Androidon itt kapcsolható be a beépített fájlböngésző is.

### Billentyűzet és headset

Billentyűzettel az asztali verzió billentyűparancsai is működnek a könyvek megnyitásához, a legutóbbi dokumentumokhoz, a Kereséshez, az Ugráshoz, a tartalomjegyzékhez, a szavak számához (Androidon), a dokumentuminformációkhoz, az exportáláshoz és az elalvási időzítőhöz; iOS-en a `Ctrl` helyett a `Cmd` billentyűvel. Ugyanígy működnek a címsorok, oldalak, hivatkozások és a többi elem közötti navigáció egybetűs billentyűi is, a `Space` pedig elindítja és szünetelteti a lejátszást. A könyvjelző-billentyűk is megegyeznek az asztali verzióéval: a `B` és a `Shift+B` a következő és az előző könyvjelzőre lép, az `N` és a `Shift+N` a következő és az előző jegyzetre, a `Ctrl+Shift+B` hozzáad vagy eltávolít egy könyvjelzőt, a `Ctrl+Shift+N` hozzáad vagy szerkeszt egy jegyzetet, a `Ctrl+B` pedig megnyitja a Könyvjelzők listát. iOS-en az egybetűs billentyűk csak akkor jutnak el a Paperbackhez, ha a VoiceOver egybillentyűs gyorsnavigációja ki van kapcsolva.

Androidon a headset gombjának egyszeri megnyomása elindítja vagy szünetelteti a lejátszást, a kétszeri előre, a háromszori pedig visszaléptet.

## Támogatott nyelvek

A Paperback számos nyelvre le van fordítva, és a sor folyamatosan bővül. Az alábbiakban a teljes lista olvasható.

Ha szeretne részt venni a fordításban, olvassa el a [fordítási útmutatót](translating.md).

* Bosnyák
* Cseh
* Holland
* Finn
* Francia
* Német
* Magyar
* Japán
* Lengyel
* Portugál (brazíliai)
* Orosz
* Egyszerűsített kínai
* Szerb
* Spanyol
* Ukrán
* Vietnami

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
