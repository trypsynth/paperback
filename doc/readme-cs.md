<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,f997a1b8); please review and edit as needed -->

# Paperback - verze 1.3

## Úvod

Paperback je čtečka elektronických knih, dokumentů a audioknih. EPUB, PDF, soubory Word a další formáty se otevřou vedle sebe na kartách a všechny je procházíte, vyhledáváte v nich a vkládáte do nich záložky stejnými příkazy. Umí také přečíst kterýkoli z nich nahlas.

Paperback plně spolupracuje se čtečkami obrazovky, ale není určen jen nevidomým čtenářům: můžete si zvolit písmo, velikost, barvy i řádkování, které vám vyhovují.

## Systémové požadavky

Paperback funguje na Windows 10 a novějších, macOS 15 a novějších a na většině systémů Linux. Na iPhonu a iPadu vyžaduje iOS 17 nebo novější, na Androidu vyžaduje Android 7 nebo novější. Mobilní aplikace jsou dostupné v App Store a Google Play.

## Funkce

* K zahájení čtení není potřeba nic dalšího instalovat.
* Velké knihy se otevřou během okamžiku, i na starém počítači.
* Můžete mít otevřeno libovolné množství dokumentů na kartách.
* Ukládá přesnou pozici čtení ve všech dokumentech, které otevřete.
* Volitelně si pamatuje, které dokumenty jste měli otevřené při zavření programu, a při dalším spuštění je obnoví.
* Obsahuje navigační funkce podobné těm, které najdete v prohlížecím režimu mnoha odečítačů obrazovky, takže se dokumenty snadno a rychle procházejí.
* Obsahuje robustní dialog hledání s funkcemi, jako je historie a podpora regulárních výrazů.
* Může běžet zcela přenosně, nebo si ho můžete nainstalovat s automaticky nastavenými asociacemi souborů.
* Otevře více než dvacet formátů, které jsou uvedeny v části Aktuálně podporované typy souborů.
* Rozvrhne knihu tak, aby se pohodlně četla zrakem: obrázky na svých místech, mezery kolem nadpisů, volitelná stránka v barvě papíru a v nabídce Nastavení > Vzhled řádky omezené zhruba na zvolený počet znaků, které pak odečítač obrazovky čte také po řádcích.
* Přečte libovolný dokument nahlas zvoleným hlasem, tak rychle či pomalu, jak chcete.
* Přehrává audioknihy s nastavitelnou rychlostí a záložkami, které si pamatují přesný čas.
* Čte stránky naskenovaných PDF pomocí OCR zabudovaného ve Windows a macOS, nebo pomocí Tesseractu v Linuxu.
* Skenuje papírové dokumenty z plochého skeneru nebo skeneru s podavačem, každý krok oznamuje nahlas a výsledek přečte pomocí OCR.
* Záložky a poznámky, díky nimž si můžete označit místo a později se k němu vrátit.
* Každou klávesovou zkratku lze změnit.
* Otevírá dokumenty přímo z odkazů http a https a znovu je stáhne, když je otevřete znovu nebo stisknete `F5`, přičemž zachová vaši pozici čtení i záložky. Při obnovování dokumentů, které jste měli otevřené, znovu stáhne ty z odkazů, jejichž velikost byla 2 MB nebo menší.
* Je dodáván s nástrojem `pb`, nástrojem příkazového řádku, který převede libovolný podporovaný dokument do HTML, Markdownu nebo prostého textu. Zpracuje tolik dokumentů, kolik mu zadáte, sám rozbalí `*.pdf` a podobné zápisy, takže stejný příkazový řádek funguje i ve Windows, a umí zapsat jeden soubor pro každý dokument do složky, přičemž převádí několik dokumentů najednou (`--jobs` určuje kolik). Pomocí `--files-from` také dokáže načíst seznam dokumentů ze souboru nebo ze stdin a převádět dokumenty přímo z odkazů http a https.
* Převádí dokumenty pomocí služby Scribe for Documents, přístupnostní služby společnosti Pneuma Solutions, ve Windows a macOS a výsledek čte průběžně, jak přichází.

## Kompatibilita se čtečkami obrazovky

Paperback dobře funguje se všemi hlavními čtečkami obrazovky. Uživatelé čtečky JAWS se však mohou setkat se dvěma známými problémy.

### JAWS a Braillské řádky

Pokud používáte JAWS s Braillským řádkem, můžete zjistit, že se dlouhé odstavce při posouvání vpřed navigačními klávesami řádku zkracují. Týká se to i příkazu pro přečtení aktuálního odstavce. Jde o chybu ve způsobu, jakým JAWS pracuje s textovým ovládacím prvkem RICHEDIT50W, nikoli o chybu v samotném Paperbacku. Oprava se navíc objevila poměrně pozdě, vzhledem k tomu, jak nadšeně Vispero reaguje na hlášení problémů v softwaru s otevřeným zdrojovým kódem.

Řešením, které se nakonec po měsících čekání objevilo v diskusní skupině JAWS, je upravit soubor `paperback.jcf` a nastavit "Braille Presentation and Panning" na "Always use DOM if available". Je také vhodné povolit "Pan Text by Paragraph", jinak váš řádek zůstane na aktivním odstavci a neposune se dál. Když jsou obě nastavení zapnutá, posouvání by mělo fungovat správně.

### JAWS a zprávy Paperback

Paperback hlásí například „Žádné stránky." nebo „Tento dokument neobsahuje žádný zvuk." jako oznámení přístupnosti. Díky tomu je čtečka obrazovky přečte nahlas, i když právě mluví o něčem jiném. JAWS na ně reaguje, jen když je pro danou aplikaci zapnutá volba „Povolit události přístupných oznámení“. Na některých počítačích zapnutá není.

Pokud JAWS mlčí, když stisknete klávesu, která by měla něco oznámit, otevřete Středisko nastavení při aktivním okně Paperback (`Insert+6`), vyhledejte „oznámení“ a zaškrtněte „Povolit události přístupných oznámení“. Nastavení se zapíše do souboru `paperback.jcf`, takže platí pouze pro Paperback.

## Aktuálně podporované typy souborů

Paperback podporuje následující formáty a přípony:

* Zvukové soubory (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`), rozdělené na kapitoly, pokud je soubor FLAC, Ogg nebo Opus obsahuje
* Braillovské knihy BARD z National Library Service, čtené jako jedna kniha složená ze všech svazků, zpětně převedené podle braillské tabulky uvedené v jejich balíčku (soubor `.zip` stažený z BARD nebo po rozbalení jeho `.bopf`)
* Soubory Braille Ready Files a knihy ve formátu Portable Embosser Format, zpětně převedené do černotisku podle braillské tabulky, kterou zvolíte (`.brf`, a `.brl` z Duxbury a MicroBraille, `.pef`). Anglická kniha se čte v kódu, v němž je zapsána, tedy EBAE nebo UEB, i když je vaše tabulka nastavena na ten druhý, protože soubor neuvádí, o který jde. Pomocí Zobrazit > Braillský kód nastavíte kód pro jednu knihu ručně.
* Japonské braillské soubory z BES a z editorů, které je zapisují, zpětně převedené do kany pomocí japonského braillského překladače [MOMO](https://github.com/ji6czd/momo) (`.bes`, `.bet`). Kandži se zpět získat nedají, protože braillský přepis textu uchovává jen jeho čtení. Řádky, které přepisovatel označil jako nadpisy, jsou nadpisy i v Paperback a vytvářejí obsah.
* Archivy komiksů (`.cbz`, `.cbr`)
* Soubory nápovědy CHM (`.chm`)
* Knihy DAISY (`.opf`, `.zip`)
* Knihy eBraille, čtené v černotisku, pokud jej obsahují, a jinak zpětně převedené podle braillské tabulky, kterou uvádějí (`.ebrl`, nebo `.opf` nezabalené knihy)
* Knihy EPUB (`.epub`, nebo `.opf` nezabalené knihy)
* E-knihy FB2 (`.fb2`)
* Příručky GNU Info (`.info`, komprimované gzipem i nekomprimované; rozdělené příručky otevřete z kterékoli jejich části)
* Dokumenty HTML (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Knihy Kurzweil 1000, se záložkami jako obsahem, s odkazy a textovými poznámkami (`.kes`)
* Manuálové stránky, jak `man`, tak BSD `mdoc` (`.1` až `.9`, `.man`, `.roff` a jejich formy komprimované gzipem)
* Dokumenty Markdown (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Dokumenty Microsoft Word (`.docx`, `.docm`, `.doc`)
* Audioknihy M4B (`.m4b`)
* Knihy MOBI/Kindle (`.mobi`, `.azw`, `.azw3`)
* Audioknihy MP3 (`.mp3`)
* Prezentace OpenDocument (`.odp`, `.fodp`)
* Textové soubory OpenDocument (`.odt`, `.fodt`)
* Soubory nápovědy a knihy OS/2 včetně jejich obrázků (`.inf`, `.hlp`)
* Dokumenty PDF (`.pdf`)
* Soubory nápovědy Qt, tedy dokumentace, kterou čtou Qt Assistant a Qt Creator, například vlastní dokumentace Qt a CMake (`.qch`)
* Knihy QRead, tedy kopie, které QRead uložil z každé otevřené knihy (`.qrd`)
* Prezentace PowerPoint (`.pptx`, `.pptm`, `.ppt`)
* Archivy RAR s knihami, které se otevírají jako zip, se seznamem k výběru, pokud jich obsahují více (`.rar`)
* Dokumenty reStructuredText (`.rst`, `.rest`)
* Dokumenty RTF (`.rtf`)
* Dokumenty Windows Write (`.wri`)
* Soubory WinHelp (`.hlp`)
* Dokumenty XPS a OpenXPS (`.xps`, `.oxps`)
* Prostý text a soubory protokolů (`.txt`, `.log`)

## Skenování dokumentů

Soubor > Skenovat dokument naskenuje papír pomocí vašeho skeneru a otevře ho jako dokument, který můžete číst, vyhledávat v něm a exportovat ho. Paperback využívá nativní podporu skenování vašeho systému: Windows Image Acquisition ve Windows, Image Capture v macOS a SANE v Linuxu. Síťové skenery, které fungují se skenovací aplikací vašeho systému, fungují i zde, bez dalších ovladačů. Nikdy se nezobrazí žádné okno skeneru: Paperback místo toho oznamuje každý krok hlasem.

### Výběr skeneru

Při prvním použití Paperback vyhledá skenery, což může trvat několik sekund, a zobrazí jejich seznam. Poté používá skener, který jste použili naposledy, takže sken znamená jednu položku nabídky a jedno stisknutí klávesy Enter. Chcete-li použít jiný skener, zvolte v dialogu Skenovat dokument možnost Najít další skenery.

V dialogu Skenovat dokument vybíráte:

* Zdroj: Plochý skener (sklo), Podavač dokumentů, jedna strana, nebo Podavač dokumentů, obě strany. Zobrazeny jsou pouze zdroje, které váš skener má.
* Barva: Odstíny šedi, výchozí možnost, nebo Barevně. OCR čte odstíny šedi stejně dobře jako barvy a stránky v odstínech šedi jsou třikrát menší.
* Rozlišení: Ve výchozím nastavení 300 DPI, při kterém OCR funguje nejlépe. Ne každý skener nabízí všechna rozlišení; pokud ten váš nenabízí, Paperback to oznámí.
* Přeskakovat prázdné stránky, pro podavač dokumentů. Je vypnuto, dokud to nezapnete. Viz níže.

Paperback si tato nastavení pamatuje pro každý skener zvlášť.

### Skenování z plochého skeneru

Položte stránku lícem dolů na sklo a zvolte Skenovat. Paperback ji naskenuje, přečte pomocí OCR, otevře dokument a oznámí číslo stránky a počet nalezených slov, například „Stránka 1: 245 slov.“ U jazyků psaných bez mezer mezi slovy, jako je čínština, japonština nebo thajština, počítá místo toho znaky. Poté položte na sklo další stránku a stisknutím klávesy Enter ji naskenujte, nebo stisknutím klávesy Escape skenování ukončete. Po dokončení budete přeneseni do dokumentu, na první stránku.

### Skenování z podavače dokumentů

Vložte stránky a zvolte Skenovat. Paperback je naskenuje všechny, oznámí první stránku, jakmile je přečten její text, a potom každých několik sekund řekne, kolik stránek má zatím hotových, aby řeč nezaostávala za podavačem. Každá stránka se zachová; stránka, na které nic není, je označena jako prázdná, protože může být otočená na špatnou stranu. Když je podavač prázdný, Paperback oznámí, kolik stránek naskenoval, a poté vše, čeho si u jednotlivých stránek všiml (otočená, prázdná, nezarovnaná). Chcete-li do stejného dokumentu naskenovat další stránky, vložte je a stiskněte Enter; skenování ukončíte stisknutím Escape. Pokud stisknete Escape, zatímco podavač ještě skenuje, Paperback se před zastavením zeptá.

Podavač dokumentů, obě strany, skenuje přední i zadní stranu každého listu a zachová obě.

Pokud zaškrtnete Přeskakovat prázdné stránky, Paperback prázdné stránky, respektive strany, vynechá, takže z balíku potištěného z jedné strany zůstanou jen potištěné stránky, a to i při skenování obou stran, ať už jste balík vložili jakkoli otočený. Stránka se považuje za prázdnou, pokud na ní není žádný inkoust, nebo pokud je jediným inkoustem prosvítání z druhé strany tenkého papíru. Stránka s inkoustem, který OCR nedokáže přečíst, například fotografie, rukopis, tabulka s čísly nebo jazyk, na který OCR není nastaveno, se zachová a označí se jako stránka bez nalezeného textu. Tato možnost je ve výchozím stavu vypnutá, protože stránka jen se slabým podpisem by mohla vypadat jako prázdná. Když je zapnutá, Paperback na konci shrne například: „5 listů, 7 stránek, 3 prázdné strany přeskočeny.“ Pokud je několik stránek po sobě s inkoustem, ale bez čitelného textu, Paperback upozorní, že jazyk OCR možná neodpovídá dokumentu.

Dokument se otevře po přečtení první stránky a další stránky se do něj přidávají, jakmile jsou přečteny, takže si můžete prohlížet, co už je k dispozici, zatímco se skenuje zbytek. Dokud je okno Skenování otevřené, dokument se aktualizuje zhruba každou sekundu; po jeho zavření se stránky, které se ještě zpracovávají, přidají, až budou všechny hotové, aby se text pod kurzorem během čtení neměnil, a Paperback vám pak oznámí konečný počet stránek. Do té doby nelze sken uložit ani zavřít a při ukončení programu se Paperback nejdřív zeptá, protože poslední stránky by se ztratily.

Pokud nelze stránku uložit, například protože je disk plný, Paperback skenování zastaví a oznámí to; předchozí stránky jsou v bezpečí.

### Když stránka vyžaduje pozornost

Paperback vám jasnými slovy oznámí, když se zdá, že je se stránkou něco v nepořádku:

* Stránka otočená vzhůru nohama nebo na bok se automaticky otočí správně a Paperback to krátce oznámí, například „Stránka 3 byla vzhůru nohama; opraveno.“ Nemusíte nic dělat.
* Prázdná stránka je obvykle ta, která byla položena otočená špatnou stranou. Na plochém skeneru se Paperback zastaví a zeptá se: stránku otočte a zvolte Skenovat znovu, nebo zvolte Přeskočit, aby byla vynechána. U podavače dokumentů se prázdná stránka ponechá a oznámí se, že vypadá prázdně, pokud není zapnuto Přeskakovat prázdné stránky; v takovém případě se vynechá a započítá.
* Velmi málo textu nebo text, který zasahuje až k okraji skenu, může znamenat, že stránka není správně srovnaná. Paperback to oznámí, ale nezastaví se: na plochém skeneru se vedle Skenovat následující stranu objeví tlačítko Skenovat znovu. Stránku srovnejte a zvolte Skenovat znovu, aby se naskenovala znovu na svém místě, nebo jen stiskněte `Enter` a pokračujte další stránkou. U podavače dokumentů vám Paperback oznámí, o kterou stránku šlo.

### Uložení naskenovaného

Nový sken je rozpracovaná věc, která je uložena ve složce `scans` ve složce nastavení Paperbacku, dokud ji neuložíte. Chcete-li ji zachovat, zvolte Soubor > Uložit sken jako a vyberte, kam se má uložit. Uloží se jako archiv komiksu (`.cbz`) s obrázky stránek, který Paperback a další čtečky komiksů otevřou. Text, který Paperback přečetl, je uložen uvnitř archivu vedle každé stránky, takže při opětovném otevření, i na jiném počítači, se OCR nespouští znovu; jiné čtečky komiksů jej jednoduše ignorují. Po uložení je v Paperbacku otevřena uložená kopie.

Chcete-li sken odeslat nebo vytisknout, vyberte v dialogu Uložit sken jako jiný typ souboru:

* Obrázky JPEG (`.jpg`) uloží každou stránku jako obrázek. Jedna stránka se uloží pod zadaným názvem, u více stránek se za název přidá jejich číslo, například `Receipt 1.jpg` a `Receipt 2.jpg`.
* Dokumenty PDF (`.pdf`) udržují všechny stránky pohromadě v jednom souboru, každou v její velikosti na papíře.

Oba formáty obsahují pouze obrázky stránek, nikoli text, který Paperback přečetl, takže sken zůstane otevřený a stále se počítá jako neuložený. Pokud jeden z těchto formátů uložíte, když se vás program ptá na zavření neuloženého skenu, Paperback sken zavře a po uložení souboru jej smaže.

Když zavřete sken, který jste neuložili, Paperback se zeptá, zda jej nejprve uložit. Pokud zvolíte Neukládat, sken se smaže.

Paperback nikdy nesmaže sken, který jste nezvolili ke smazání. Sken, který je při ukončení programu stále otevřený, se vrátí při příštím spuštění, pokud je Paperback nastaven tak, aby znovu otevíral vaše dokumenty. Jinak, nebo pokud nebyl znovu otevřen, vám Paperback při spuštění oznámí, kolik neuložených skenů z minula našel, a nabídne jejich otevření: zvolte Otevřít, Smazat (což vyžaduje potvrzení) nebo Ponechat na později, aby se vás program zeptal znovu příště. Pokud se Paperback při přidávání stránky neočekávaně zavřel, sken se při dalším spuštění opraví: každá dokončená stránka se zachová a Paperback vám to oznámí.

Chcete-li uložit pouze text, použijte Soubor > Exportovat do prostého textu nebo Exportovat do Markdown. Chcete-li stránku přečíst znovu, použijte Rozpoznat aktuální stránku (`Ctrl+Shift+R`).

V Linuxu skenování vyžaduje SANE: nainstalujte ze správce balíčků `sane-utils` a pro síťové skenery také `sane-airscan`. Pokud SANE není nainstalováno, Paperback vám to oznámí.

## Klávesové zkratky

Paperback je navržen především pro ovládání z klávesnice. Zde jsou aktuální zkratky.

Níže uvedené zkratky platí pro Windows. Pokud se na macOS liší, je ekvivalent uveden v závorce — hlavně proto, že `Ctrl+G`, `Ctrl+W` a `Alt+Left`/`Right` jsou na této platformě již obsazeny jinými systémovými nebo aplikačními konvencemi.

Zkratky s interpunkčními znaky jsou pojmenovány podle kláves americké klávesnice. Na jiném rozložení stiskněte klávesu na stejném místě, ať je popsána jakkoli: na maďarské klávesnici funguje klávesa s popiskem `é` jako `;` a klávesa s popiskem `á` jako `'`, takže `Ctrl+'` znamená Ctrl a klávesu `á`. Ve Windows a macOS nabídky místo toho zobrazují klávesy podle vašeho vlastního rozložení a ve Windows to platí i pro Nastavení klávesových zkratek.

### Nabídka Soubor

* `Ctrl+O`: Otevře dokument.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Otevře dokument z webového odkazu.
* Skenovat dokument a Uložit sken jako nemají vlastní zkratky; můžete jim je přiřadit v části Nastavit klávesové zkratky.
* `Ctrl+F4` (macOS: `Cmd+W`): Zavře aktuální dokument.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Zavře všechny otevřené dokumenty.
* `Ctrl+Shift+T`: Znovu otevře naposledy zavřený dokument.
* `Ctrl+R`: Zobrazí dialog „Všechny dokumenty“ (z Nedávných dokumentů).
* `Ctrl+Shift+C`: Otevře složku obsahující dokument.
* `Ctrl+Shift+E`: Exportuje data dokumentu (`.paperback`).
* `Ctrl+Alt+E`: Exportuje záložky a poznámky jako čitelný textový soubor nebo soubor HTML.
* `Ctrl+Shift+I`: Importovat data dokumentu (`.paperback`).
* `Ctrl+E`: Exportuje aktuální dokument do prostého textu.
* `Ctrl+Q`: Ukončit (pouze ve Windows; v macOS se tato položka nachází v nabídce aplikace).

### Nabídka Upravit

* `Ctrl+F`: Zobrazí dialog Najít.
* `F3` (macOS: `Cmd+G`): Najít následující.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Najít Předchozí.
* `Alt+F9` (macOS: `Cmd+F9`): Označí začátek výběru, takže vše odtud až do místa, kam se dostanete, lze zkopírovat najednou.
* `Alt+F10` (macOS: `Cmd+F10`): Zkopíruje vše od označeného začátku výběru po aktuální pozici.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Přejde zpět na označený začátek výběru a značku ponechá na místě.
* `F6`: Postupně rozšiřuje výběr o slovo, větu, řádek, odstavec, stránku a celý dokument. V macOS a Linuxu se krok po řádcích přeskočí, protože by vybral stejný text jako krok po odstavcích.
* `Shift+F6`: Zmenší postupný výběr o jednu úroveň zpět a obnoví předchozí hranice výběru.
* `Ctrl+F6` (macOS: `Cmd+F6`): Přečte aktuálně vybraný text (pokud je vybráno několik celých stránek nebo celý dokument, oznámí pouze to, co je vybráno, například „Vybrána stránka.“, „Vybrány 2 stránky.“ nebo „Vybrán dokument.“).

### Nabídka Zobrazit

* `F5`: Znovu načte aktuální dokument z disku, nebo ho stáhne znovu, pokud byl otevřen z odkazu. Funguje bez ohledu na to, zda je v Nastavení zapnuta možnost „Automatically reload changed documents“.
* `Ctrl+Alt+W`: Přepíná zalamování řádků.
* `F11` (macOS: `Control+Cmd+F`, tedy Control+Command+F): Přepíná režim celé obrazovky.
* `Ctrl+Shift+V`: Otevře aktuální obsah ve Webovém zobrazení.
* `Ctrl+U`: Zobrazí zdroj dokumentu na nové kartě.

Pokud se písmena v dokumentu ve formátu prostého textu, HTML, Markdown nebo reStructuredText zobrazují nesprávně, vyberte v nabídce Zobrazit > Znovu otevřít s kódováním znakovou sadu, ve které byl dokument napsán. Paperback dokument v tomto kódování načte znovu a zapamatuje si ho pro daný dokument. Volba Zjistit automaticky vrátí určení kódování zpět na Paperback.

### Menu Přejít

* `Ctrl+T`: Zobrazí obsah (osnovu) dokumentu.
* `F7`: Zobrazí seznam prvků.
* `Ctrl+G` (macOS: `Cmd+L`): Přejde na řádek.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Přejde na procenta.
* `Ctrl+P`: Přejít na stránku (pokud to aktuální dokument podporuje).
* `=`: Oznámí aktuální procento čtení a stránku, např. „15 %, strana 30“. U dokumentů bez čísel stránek se stránka vynechá. U audioknihy následuje údaj o tom, jak daleko jste a jak dlouhá kniha je, např. „15 %, 1:02:03 z 10:30:00“.
* `Alt+Left` (macOS: `Cmd+[`): Zpět v historii navigace.
* `Alt+Right` (macOS: `Cmd+]`): Vpřed v historii navigace.
* `[`: Předchozí oddíl.
* `]`: Další oddíl.
* `Shift+H`: Předchozí nadpis.
* `H`: Další nadpis.
* `Shift+1` až `Shift+6`: Předchozí nadpis úrovně 1–6.
* `1` až `6`: Další nadpis úrovně 1–6.
* `Shift+P`: Předchozí stránka.
* `P`: Další stránka.
* `Shift+K`: Předchozí odkaz.
* `K`: Další odkaz.
* `Shift+G`: Předchozí obrázek.
* `G`: Další obrázek.
* `Shift+F`: Předchozí obrázek s popiskem (figure).
* `F`: Další obrázek s popiskem (figure).
* `Shift+T`: Předchozí tabulka.
* `T`: Další tabulka.
* `Shift+M`: Předchozí vzorec.
* `M`: Další vzorec.
* `Shift+S`: Předchozí oddělovač.
* `S`: Další oddělovač.
* `Shift+L`: Předchozí seznam.
* `L`: Další seznam.
* `Shift+I`: Předchozí položka seznamu.
* `I`: Další položka seznamu.
* `Shift+,`: Přejde na začátek aktuálního kontejneru (seznamu nebo tabulky).
* `,`: Přejde za konec aktuálního kontejneru (seznamu nebo tabulky).

### Nabídka Záložky

* `Ctrl+Shift+B`: Přepne záložku na aktuálním výběru/kurzoru.
* `Ctrl+Shift+N`: Přidá nebo upraví poznámku záložky na aktuálním výběru/kurzoru.
* `Shift+B`: Předchozí záložka.
* `B`: Další záložka.
* `Shift+N`: Předchozí poznámka.
* `N`: Další poznámka.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, tedy fyzická klávesa Control, nikoli Cmd): Zobrazí text poznámky na aktuální pozici.
* `Ctrl+B`: Přejde na všechny záložky a poznámky.
* `Ctrl+Alt+B`: Přejde pouze na záložky.
* `Ctrl+Alt+M`: Přejde pouze na poznámky.
* `/`: Nastaví vaši dočasnou záložku.
* `\`: Přejde na vaši dočasnou záložku.

### Nabídka Zvuk

* `Ctrl+Space` (macOS: `Control+Space`, tedy fyzická klávesa Control, protože Cmd+Space otevírá Spotlight): Přehraje nebo pozastaví zvukové předčítání.
* `Ctrl+J`: Přejde na zadaný čas v nahrávce. Zadejte ho jako `1:23:45`, `23:45` nebo `45` sekund, případně před něj napište `+` nebo `-`, abyste se posunuli od aktuální pozice, např. `+5:00`. Dialog ukazuje, kolik jste již poslechli a jak dlouhá je celá kniha.
* `Shift+=`: Oznámí, jak daleko v aktuální kapitole jste a kolik z ní zbývá, např. „Kapitola 3, 4:10 z 12:00, zbývá 7:50“. U knihy bez nahraného zvuku oznámí procento průchodu kapitolou a počet slov, která v ní zbývají, např. „Kapitola 3, 42 %, zbývá 1850 slov“.
* `'`: Převine zvukové předčítání dopředu.
* `;`: Převine zvukové předčítání zpět.
* `Shift+'`: Zvětší krok převíjení zvuku.
* `Shift+;`: Zmenší krok převíjení zvuku.
* `Ctrl+Shift+.`: Zrychlí zvukové předčítání.
* `Ctrl+Shift+,`: Zpomalí zvukové předčítání.
* `Ctrl+'`: Zesílí zvukové předčítání.
* `Ctrl+;`: Zeslabí zvukové předčítání.

### Nabídka Nástroje

* `Ctrl+W` (macOS: `Control+W`, tedy fyzická klávesa Control, nikoli Cmd): Zobrazí počet slov aktuálního dokumentu.
* `Ctrl+I`: Zobrazí informace o dokumentu.
* `Ctrl+Shift+O`: Rozpozná pomocí OCR zadaný rozsah naskenovaných stránek PDF.
* `Ctrl+Shift+R`: Rozpozná pomocí OCR stránku PDF nebo komiksu, na které se nachází kurzor, a nahradí případný existující text.
* `Ctrl+Shift+S`: Přepne časovač vypnutí.
* `Ctrl+,`: Otevře Nastavení (macOS: v nabídce aplikace).

### Nabídka Nápověda

* `Ctrl+F1`: Zobrazí dialog O programu.
* `F1`: Zobrazí nápovědu ve výchozím prohlížeči.
* `Shift+F1`: Zobrazí nápovědu v Paperbacku.
* `Ctrl+Shift+U`: Zkontroluje dostupnost aktualizací.
* `Ctrl+D`: Otevře stránku pro poskytnutí daru ve výchozím prohlížeči.

### Další klávesy v zobrazení dokumentu

* `Delete` / `Numpad Delete` na ovládacím prvku záložek: Zavře vybranou záložku dokumentu.
* `Ctrl+1` až `Ctrl+9` (macOS: `Cmd+1` až `Cmd+9`) v textu dokumentu nebo na ovládacím prvku záložek: Přejde na prvních devět otevřených dokumentů v pořadí, v jakém byly otevřeny.
* `Ctrl+Tab` a `Ctrl+Shift+Tab`: Přejde na další nebo předchozí otevřený dokument, na obou koncích se pokračuje od druhého konce.
* `Enter` nebo `Space` v textu dokumentu: Následuje odkaz nebo otevře zobrazení tabulky či vzorce u kurzoru.
* `Enter` na naskenované stránce PDF: Rozpozná stránku pomocí OCR.
* `Enter` na obrázku, který není odkazem: Zobrazí text rozpoznaný v obrázku, a to v zobrazení, které zavřete klávesou `Escape`. Samotný obrázek zůstane beze změny a text dokumentu se nezmění.
* `Shift+F10` nebo klávesa Menu/Application v textu dokumentu: Otevře kontextovou nabídku. Na obrázku v PDF, EPUB, HTML, Markdownu, CHM, FB2 nebo komiksu nabídne také uložení obrázku do souboru a ve Windows a macOS i přečtení textu v něm, což je způsob, jak přečíst obrázek, který je zároveň odkazem.

## Aktualizace

Paperback při spuštění vyhledává aktualizace, pokud to nevypnete na kartě Obecné v Nastavení. Pokud aktualizaci odmítnete, počká po spuštění 12 hodin, než se znovu zeptá. Na stejné kartě to můžete změnit na 1 hodina nebo 1 den, případně nastavit, aby se zeptal až při dalším spuštění. Příkaz Vyhledat aktualizace v nabídce Nápověda vždy vyhledá aktualizace okamžitě.

## Scribe pro dokumenty

Scribe pro dokumenty je online služba společnosti Pneuma Solutions, která zpřístupňuje dokumenty: čte naskenované stránky a popisuje obrázky. Ve Windows a macOS může Paperback dokument do služby odeslat a přečíst si výsledek. Potřebujete účet Scribe a převod spotřebuje jednu vaši stránku Scribe za každou stránku dokumentu.

* **Přihlašování:** na kartě Scribe v části Nastavení tlačítko Přihlásit se otevře váš prohlížeč. Přihlaste se tam a pak se vraťte do Paperbacku. Karta poté zobrazí váš účet a počet zbývajících stránek a Spravovat účet otevře váš účet na webu Scribe. Paperback ukládá přihlášení do Správce přihlašovacích údajů ve Windows a do Klíčenky v macOS a Odhlásit se jej zapomene.
* **Výchozí nastavení převodu:** karta Scribe také určuje výchozí nastavení vašeho účtu pro nové převody: jazyk a dialekt, hlas, jeho pohlaví a rychlost řeči a také tabulku braillského písma a počet buněk na řádek. Web Scribe a aplikace sdílejí tato výchozí nastavení. Uloží se, když zvolíte OK.
* **Služby > Scribe > Převést dokument** převede otevřený dokument nebo jiný, který vyberete. Před zahájením Paperback oznámí, kolik stránek se spotřebuje a kolik vám jich zbývá. Pokud jich nemáte dost, Scribe převede bezplatný náhled prvních stránek. Převedený dokument se postupně doplňuje, jak Scribe odesílá stránky, takže můžete začít číst ještě před dokončením. U PDF stavový řádek ukazuje, kolik už je převedeno. Převod otevřeného dokumentu se zobrazí na kartě tohoto dokumentu.
* **Služby > Scribe > Moje dokumenty** zobrazí dokumenty ve vašem účtu Scribe, abyste některý mohli znovu otevřít, uložit do souboru nebo přesunout do koše. Uložit jako uloží knihu EPUB, dokument Word, PDF, webovou stránku, soubor v braillově písmu, mluvenou knihu DAISY, zvuk MP3 nebo knihu MOBI a poté nabídne její otevření. Vytvoření souboru může chvíli trvat. Pokud akci zrušíte, Scribe pokračuje a když znovu zvolíte Uložit jako, naváže se tam, kde skončil. Scribe dokument v koši trvale smaže po 7 dnech.

Paperback si kopii převodu neuchovává: zůstává ve vašem účtu Scribe. Chcete-li zachovat své místo a záložky, uložte ji jako soubor a čtěte ten.

## iOS a Android

Aplikace pro iOS a Android používají stejný čtecí modul jako desktopová verze, takže otevírají stejné formáty a stejným způsobem si pamatují, kde jste skončili. Jsou vytvořeny pro použití s VoiceOver v iOS a TalkBack v Androidu.

### Otevírání dokumentů

* Použijte tlačítko Otevřít knihu, nebo otevřete dokument v aplikaci Soubory či v jiné aplikaci a vyberte Paperback.
* Když není otevřený žádný dokument, položka Vyzkoušet ukázkovou knihu otevře ilustrovanou knihu *Alice's Adventures in Wonderland*, která je součástí aplikace. V iOS je uložená ve složce Paperbacku v aplikaci Soubory, takže ji tam můžete smazat.
* V Androidu můžete místo toho v Nastavení zapnout vestavěný prohlížeč souborů. Vyžaduje oprávnění Přístup ke všem souborům a velké soubory otevírá okamžitě, bez předchozího kopírování.
* Dlouhým stisknutím tlačítka Otevřít knihu nebo pomocí jeho akcí čtečky obrazovky můžete importovat nebo exportovat data dokumentu (`.paperback`), tedy stejné soubory, které používá desktopová aplikace. V iOS se jimi otevřou i Nedávné dokumenty a v Androidu také dokument z webového odkazu.

### Čtení a poslech

Každá aplikace nabízí dva způsoby, jak číst dokument. V režimu textu čtete text pomocí odečítače obrazovky. V režimu čtení nahlas vám Paperback text předčítá hlasem, který si zvolíte v Nastavení, a pokračuje dál na pozadí i ze zamčené obrazovky. Mezi nimi přepínáte přepínačem Poslech a Čtení pod kartami.

Audioknihy, například knihy ve formátu DAISY, M4B a MP3, místo toho přehrávají vlastní nahrávku.

V režimu čtení nahlas je kapitola, ve které se nacházíte, uvedena v horní části obrazovky a posuvník Průběh knihy ukazuje, jak daleko jste v knize. Přejetím nahoru nebo dolů po něm, nebo jeho přetažením, se po knize posouváte po jednom procentu, u audioknihy po nahrávce. V Androidu položka Zobrazit průběh kapitoly pod posuvníkem ukazuje, jak daleko jste v kapitole a kolik slov z ní zbývá, např. „Kapitola 3, 42 %, zbývá 1 850 slov". U audioknihy zobrazí čas, např. „Kapitola 3, 4:10 z 12:00, zbývá 7:50". Dalším klepnutím ji skryjete.

### Lišta čtení

Lišta ve spodní části obrazovky obsahuje zleva doprava:

* Navigační jednotku, například odstavec, nadpis, stránku nebo odkaz. Přejetím prstem nahoru nebo dolů ji změníte.
* Tlačítka předchozí, přehrát a další. Tlačítka předchozí a další se posouvají podle navigační jednotky.
* Rychlost řeči. Přejetím prstem nahoru nebo dolů změníte, jak rychle Paperback čte.

Přejetím prstem nahoru nebo dolů na tlačítku přehrát se také můžete pohybovat podle navigační jednotky, aniž byste museli sahat po tlačítkách předchozí a další. Pokud používáte jen tento způsob, nastavení Skrýt tlačítka předchozí a další je odstraní z cesty vašemu odečítači obrazovky. Nastavení Přejetí nahoru posouvá dopředu určuje, kterým směrem se přejetí prstem pohybuje.

### Záložky a poznámky

Tlačítko záložky v horní části obrazovky označuje vaše místo. Klepnutím na něj přidáte záložku k odstavci, na kterém se nacházíte, a dalším klepnutím záložku odstraníte. Odečítač obrazovky řekne Selected, pokud už odstavec záložku má. Před odstraněním záložky, která obsahuje poznámku, se aplikace nejprve zeptá.

* V režimu Číst nahlas se záložka umístí na začátek právě čteného odstavce, takže když se k ní vrátíte, odstavec se přečte znovu od začátku. V režimu textu se umístí na odstavec, na kterém se nacházíte.
* V audioknize bez textu, například v knize ve formátu MP3, si záložka místo toho uchová přesný čas, stejně jako na počítači.
* Dlouhým stisknutím tlačítka záložky nebo pomocí jeho akcí odečítače obrazovky můžete přidat nebo upravit poznámku, případně otevřít seznam Záložky. Během psaní poznámky se čtení pozastaví a po zavření poznámky se znovu spustí.
* V režimu Číst nahlas se poznámka k odstavci zobrazuje pod ním. Klepnutím na poznámku ji můžete upravit.
* V režimu textu má každý odstavec akce odečítače obrazovky pro přidání nebo odebrání záložky a pro přidání nebo úpravu poznámky. V systému iOS odstavec se záložkou po svém textu oznámí Bookmark nebo svou poznámku a mezi nimi se lze pohybovat pomocí rotoru Záložky.
* **Záložky** v nabídce Další možnosti zobrazí všechny záložky a poznámky a pomocí voleb Vše, Záložky a Poznámky je lze filtrovat. Seznam se otevře na položce nejbližší místu, kde se nacházíte. Výběrem položky na ni přejdete. Přejetím po záložce v systému iOS, dlouhým stisknutím v systému Android nebo pomocí akcí odečítače obrazovky můžete upravit její poznámku nebo ji odstranit.
* Jakmile dokument obsahuje záložky, přibude na panelu čtení mezi jednotkami navigace také položka Záložka, takže předchozí a následující se pohybují mezi nimi.

Záložky a poznámky jsou stejné jako ty, které používá počítačová verze, takže se mezi nimi přenášejí v souboru `.paperback` daného dokumentu.

### Další možnosti

V nabídce Další možnosti najdete všechno ostatní, rozdělené do částí Navigace a Tato kniha. Některé položky fungují v každé aplikaci trochu jinak.

* **Číst nahlas (Android, v části Čtení):** spouští a pozastavuje čtení nahlas, aniž byste museli opustit část Čtení.
* **Obsah:** kapitoly knihy, otevřené u té, kterou právě čtete. Vyberte některou a přejdete rovnou na ni. Položky, které mají pod sebou další kapitoly, lze rozbalit a sbalit pomocí akcí odečítače obrazovky.
* **Záložky:** vaše záložky a poznámky v tomto dokumentu, jak je popsáno výše.
* **Seznam prvků:** seznam nadpisů nebo odkazů v dokumentu. Mezi oběma přepínáte pomocí výběru Typ na iOS, nebo pomocí karet na Androidu, a poté vyberete položku, na kterou chcete přejít.
* **Najít:** zadejte, co hledat, nebo vyberte dřívější hledání z Historie vyhledávání a zvolte, zda rozlišovat velikost písmen, hledat pouze celá slova, nebo použít regulární výraz. Najít předchozí a Najít následující přeskočí na shodu a oznámí, kde skončil, a Najít zůstane otevřené, takže můžete pokračovat. V režimu čtení nahlas se Najít zobrazuje také jako navigační jednotka na liště čtení, takže mezi shodami můžete procházet i odtud. Volba **Zastavit čtení po nalezených shodách** v Nastavení v části Nastavení hlasu je ve výchozím stavu zapnutá a čtení se zastaví po přečtení odstavce, který obsahuje shodu. Vypnete-li ji, čtení bude pokračovat od shody, zatímco ovládací prvky předchozí a další na liště čtení budou stále procházet podle výsledků hledání.
* **Přejít na:** přeskočte na řádek, stránku nebo procentuální pozici v dokumentu. Co z toho použijete, vyberete pomocí výběru Režim.
* **Nedávné dokumenty** (na iOS dlouhým stisknutím tlačítka Otevřít knihu; když není otevřený žádný dokument, je posledních několik také na hlavní obrazovce)**:** všechny dokumenty, které jste otevřeli, každý označený jako aktuálně otevřený, zavřený nebo s chybějícím souborem. Každý má dvě akce odečítače obrazovky: Odstranit jej odebere ze seznamu a Dohledat umožňuje najít dokument, jehož soubor byl přesunut. Vymazat nedávné dokumenty vyprázdní seznam, aniž by se smazaly jakékoli dokumenty.
* **Zavřít všechny** (na iOS dlouhým stisknutím nebo akcí odečítače obrazovky na libovolné kartě, pokud je otevřeno více dokumentů)**:** zavře všechny otevřené dokumenty.
* **Znovu otevřít s kódováním** (Android, u dokumentů v prostém textu, HTML, Markdown a reStructuredText)**:** načte dokument znovu v kódování znaků, které vyberete, pro dokument, jehož písmena se zobrazují špatně, a zapamatuje si je pro daný dokument.
* **Informace o dokumentu:** název, autor, název souboru, kolik z dokumentu jste již prošli a počet slov, řádků a znaků. U audioknihy zobrazuje také počet souborů a, pokud to Paperback dokáže zjistit, jejich celkovou a průměrnou délku.
* **Exportovat:** uloží dokument jako prostý text, HTML nebo Markdown.
* **Časovač spánku:** zastaví čtení po 5, 10, 15, 30, 45 nebo 60 minutách, nebo v čase, který si sami zvolíte. Když běží, otevřete jej znovu a zjistíte, kolik času zbývá, nebo jej můžete zrušit.
* **Nápověda:** otevře tuto příručku.
* **Nastavení:**
    * **Nastavení hlasu:** hlas, rychlost řeči a výška hlasu, tlačítko Přehrát ukázku, kterým si je poslechnete, a pauza mezi odstavci. Android také umožňuje vybrat řečový engine. Na iOS je zde také slovník výslovnosti: pravidla, která mění způsob, jakým se slova vyslovují, pro všechny hlasy nebo jen pro některé.
* **Čitelnost:** velikost textu, řádkování, mezery mezi odstavci, zarovnání, text s vysokým kontrastem, patkové písmo a teplá Papírová stránka, která je ve výchozím stavu zapnutá. iOS má navíc světlý a tmavý vzhled. Obě aplikace vykreslují obrázky z knihy v části Čtení, kde váš odečítač obrazovky stále čte jejich popisy.
    * **Chování:** zda se mají dokumenty znovu otevřít při spuštění aplikace, kterým směrem se pohybuje přejetí po tlačítku přehrávání a zda skrýt tlačítka předchozí a další. Android zde má také vestavěný prohlížeč souborů.

### Klávesnice a sluchátka

S klávesnicí fungují stejné zkratky jako na počítači pro otevírání knih, nedávné dokumenty, Najít, Přejít na, obsah, počet slov (na Androidu), informace o dokumentu, export a časovač spánku, přičemž na iOS se místo `Cmd` používá `Ctrl`. Stejně tak fungují jednopísmenné klávesy pro přesun po nadpisech, stránkách, odkazech a dalších prvcích a klávesa `Space` spouští a pozastavuje přehrávání. Klávesy pro záložky odpovídají také těm na počítači: `B` a `Shift+B` přejdou na další a předchozí záložku, `N` a `Shift+N` na další a předchozí poznámku, `Ctrl+Shift+B` přidá nebo odebere záložku, `Ctrl+Shift+N` přidá nebo upraví poznámku a `Ctrl+B` otevře seznam Záložky. Na iOS se jednopísmenné klávesy dostanou k aplikaci Paperback, jen když je vypnutá jednopísmenná rychlá navigace (Quick Nav) odečítače VoiceOver.

Na Androidu tlačítko na sluchátkách jedním stisknutím spustí nebo pozastaví přehrávání, dvěma stisknutími se posune vpřed a třemi se vrátí zpět.

## Podporované jazyky

Aplikace Paperback je přeložena do mnoha různých jazyků a stále přibývají další. Úplný seznam následuje níže.

Chcete-li se dozvědět, jak přispět, přečtěte si prosím našeho [průvodce překladem](translating.md).

* bosenština
* čeština
* nizozemština
* finština
* francouzština
* němčina
* maďarština
* japonština
* polština
* portugalština (Brazílie)
* ruština
* zjednodušená čínština
* srbština
* španělština
* ukrajinština
* vietnamština

## Poděkování

### Vývoj
* Quin Gillespie: hlavní vývojář a zakladatel projektu.
* Aryan Choudhary: hlavní přispěvatel.

### Dary
Následující lidé přispěli na vývoj Paperbacku darem v určité výši. Pokud přispějete darem, vaše jméno se zde automaticky nepřidá, uvádím pouze lidi, kteří chtějí, aby byl jejich dar zveřejněn.

Poznámka: Veřejného sponzora na GitHubu považuji za důvod k automatickému zařazení do tohoto seznamu.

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

## Seznam změn

### Verze 1.3

#### Přidáno

##### iOS
* Přepínač Poslech a Čtení pod kartami nahrazuje položky režimů v nabídce. Poslech zobrazuje kapitolu a delší úryvek s posuvníkem pro pohyb knihou a ovládací prvky lišty čtení vypadají jako tlačítka.
* Čtení zobrazuje obrázky z knihy s jejich popisy jako titulky.
* Vlastní barvy Paperbacku, teplá Papírová stránka a možnost výběru patkového fontu pro text knihy. Na iPadu mají řádky příjemnou šířku.
* Když není otevřená žádná kniha, Paperback vysvětlí, co umí, nabídne Otevřít knihu a nabídne Vyzkoušet ukázkovou knihu, která otevře ilustrovanou knihu Alenka v říši divů.

##### Skenování
* Možnost Uložit sken jako také uloží sken jako obrázky JPEG nebo jako PDF. Zachovají se pouze obrázky, nikoli rozpoznaný text.
* Ve Windows funguje Skenovat dokument s dokumentovými kamerami, například s přístrojem PEARL od společnosti Freedom Scientific. Každé stisknutí Skenovat následující stranu pořídí jeden snímek, který se pro OCR zesvětlí.

##### Číst nahlas
* Ve Windows se nahlas čtou i 32bitové hlasy. Syntezátory SAPI 4, například Microsoft Sam, Mary a Mike, TruVoice a IBM ViaVoice, mají po instalaci vlastní engine na kartě Zvuk v Nastavení a 32bitové hlasy SAPI 5 jsou uvedeny spolu s ostatními v části SAPI 5. Název každého hlasu SAPI 5 uvádí, zda jde o 32bitový, nebo 64bitový hlas, a zaškrtávací políčko skryje 32bitové hlasy, které mají i 64bitovou verzi. Pokud starý syntezátor spadne, kniha zůstane otevřená a čtení pokračuje.

##### Nové formáty
* Soubory japonského braillu z BES a z editorů, které jej zapisují (`.bes`, `.bet`), zpětně převedené do kany, včetně nadpisů, které přepisovatel označil.

##### Obecné
* Ve Windows a macOS se obrázky vykreslují přímo v textu, pod odstavcem, ke kterému patří.
* V macOS VoiceOver u odkazů v dokumentu říká „odkaz“ a vypisuje je v rotoru Odkazy a kliknutím na odkaz se přejde na jeho cíl, stejně jako klávesou `Enter`.
* Knihy pro Kindle zakoupené na Amazonu a knihy EPUB zamčené systémem Adobe, Apple nebo Readium LCP nyní hlásí, že jsou chráněné pomocí DRM, místo aby selhaly, jako by byly poškozené.
* Rozvržení stránky, které ponechává každý řádek zvlášť v původním pořadí PDF, bez hledání sloupců, takže tabulka, jejíž buňky se zalamují na více řádků, zachová každou buňku pohromadě. Najdete je na kartě Dokumenty v Nastavení a v Zobrazit > Rozvržení stránky a staré nastavení, které ponechávalo řádky zvlášť, se na ně nyní převádí. Totéž dělá `pb --layout drawn-lines`.
* Znovu otevřít s kódováním v nabídce Zobrazit a v Další možnosti v Androidu nastaví kódování znaků jednoho textového dokumentu, dokumentu HTML, Markdown nebo reStructuredText, jehož písmena vycházejí špatně. Totéž dělá `pb --encoding` a `pb --list-encodings` vypíše dostupná kódování.

#### Změněno
* Textové soubory ve starším kódování, například Windows-1250 nebo Windows-1251, se rozpoznávají častěji, pokud jsou v jazyce, na který je nastaven Paperback nebo váš systém.
* Zobrazení čtení má nový výchozí vzhled: zalamování řádků, větší font, tučné nadpisy, okraje a mezery mezi odstavci.
* Poté, co u aktualizace odpovíte Ne, se Paperback znovu zeptá až za 12 hodin, místo aby se ptal při každém spuštění. V záložce Obecné v Nastavení můžete zvolit 1 hodina, 1 den nebo příští spuštění. Vyhledat aktualizace stále kontroluje vždy.
* iOS: Další možnosti jsou seskupeny, Nedávné dokumenty jsou v Otevřít knihu, Zavřít všechny je v záložkách a Počet slov z nabídky zmizel. Informace o dokumentu stále zobrazují počet slov.
* iOS: rychlost a výška hlasu řeči v Nastavení i rychlost ve čtecím panelu jsou pro VoiceOver každá jedním nastavitelným ovládacím prvkem a posuvník průběhu hlásí pouze procenta.
* Linux: instalace klade stejné otázky jako instalátor pro Windows, Paperback se zobrazuje v nabídce Otevřít v aplikaci pro každý formát, který čte, a správci souborů nyní znají soubory braille, Info, OS/2 a Kindle.

#### Opraveno
* Čínské a japonské knihy počítají každý znak a každou kanu jako jedno slovo, takže jejich počty slov a doby čtení už nejsou výrazně příliš nízké.
* Zip s částmi audioknihy vytvořený na Macu už neuvádí skryté soubory Macu jako stopy a otevírá se mnohem rychleji.
* iOS: dlouhé odstavce se na iOS 27.2 čtou až do konce, místo aby se přeskočilo na další odstavec.
* iOS: na zamykací obrazovce se zobrazuje, jak daleko v audioknize jste a jak dlouhá je.
* iOS: knihy znovu otevřené při spuštění se v seznamu Nedávné dokumenty zobrazují jako otevřené, každá kniha je uvedena jen jednou a kniha ve vlastní složce Paperbacku se po přeinstalaci znovu najde.
* Linux: řádkování a mezery mezi odstavci fungují.
* Stránky PDF čtené podle sloupců: horní index, například 2 v O(n²), zůstane na svém řádku, místo aby se četl na samostatném řádku, a číslo stránky umístěné vedle posledního řádku textu se odstraní, místo aby se četlo uprostřed věty.

### Verze 1.2

#### Přidáno

##### Skenování
* Soubor > Skenovat dokument skenuje papír z plochého skeneru nebo skeneru s podavačem dokumentů, jednostranně i oboustranně, prostřednictvím vlastní podpory skenování v systému, včetně síťových skenerů. Paperback každý krok oznamuje nahlas, každou stránku hned po načtení přečte pomocí OCR, otočí stránky, které byly vloženy obráceně nebo na šířku, a sken otevře jako dokument, který můžete číst, prohledávat a exportovat.
* Skenovat znovu nahradí stránku, která se nepovedla, prázdné strany lze u oboustranných skenů vynechat a Uložit sken jako uloží sken i s textem na místo, které si zvolíte. Sken přerušený pádem aplikace se obnoví až po poslední úplnou stránku.

##### Číst nahlas
* Přečtěte libovolný dokument nahlas pomocí hlasů OneCore nebo SAPI 5 ve Windows a vlastních systémových hlasů v macOS. `Ctrl+Space` spouští a zastavuje čtení, klávesy pro posun přeskakují odstavce a klávesy pro rychlost a hlasitost fungují stejně jako u audioknih.
* Hlas, rychlost, výšku hlasu a pauzu mezi odstavci vyberete na kartě Zvuk v okně Nastavení, vyzkoušet je můžete tlačítkem s ukázkou a jednotlivé knize můžete přiřadit její vlastní hlas.
* Čtení začíná na pozici kurzoru, začne znovu, kamkoli kurzor přesunete, a při čtení přesouvá kurzor na každé vyslovené slovo.
* Slovník řeči, dostupný na kartě Zvuk v okně Nastavení, mění způsob, jakým se slova čtou nahlas: každé pravidlo nahrazuje slovo nebo vzorec, může odpovídat jen celým slovům nebo být regulárním výrazem a lze je zapínat a vypínat.

##### Braille
* Soubory Braille Ready Files (`.brf`) a knihy ve formátu PEF se otevírají zpětně přeložené do tisku v braillském kódu, který zvolíte v části Nastavení.
* Knihy eBraille (`.ebrl`) se otevírají v tisku, pokud jej obsahují, jinak se zpětně přeloží pomocí braillského kódu, který uvádějí.
* Braillské knihy NLS BARD, ze souboru zip nebo z jeho souboru `.bopf`, se otevírají jako jedna kniha ze všech svých svazků, v braillském kódu, který uvádí jejich balíček.
* Chcete-li číst braillské knihy na braillském řádku, nastavení na kartě Dokumenty v části Nastavení je ponechá v braillském písmu jako Unicode braille, takže odečítač obrazovky zobrazí braille od přepisovatele, místo aby tisk překládal zpět do braillu. Stejně funguje i `pb --keep-braille`.
* Braillské soubory zapsané v braillském ASCII jiné země, například norském, dánském, francouzském, španělském, slovenském, českém nebo maďarském, jsou rozpoznány.

##### Scribe for Documents
* Převádějte dokumenty pomocí služby Scribe for Documents od společnosti Pneuma Solutions, na Windows a macOS, přes Služby > Scribe > Převést dokument, a začněte číst již během toho, jak stránky přicházejí. Převod otevřeného dokumentu se zobrazí na jeho kartě.
* Přihlaste se ke službě Scribe na kartě Scribe v části Nastavení, kde také uvidíte, kolik stránek vám zbývá, a můžete nastavit výchozí hodnoty převodu pro svůj účet.
* Služby > Scribe > Moje dokumenty znovu otevře vaše dřívější převody, nebo je přesune do koše.

##### Nové formáty
* Dokumenty XPS a OpenXPS.
* Archivy RAR a komiksy RAR (`.cbr`).
* Příručky GNU Info, komprimované gzipem nebo rozdělené do více částí, včetně jejich nabídek, odkazů a rejstříku.
* Soubory nápovědy a knihy OS/2 (`.inf`, `.hlp`) včetně obrázků a odkazů.
* Knihy PalmDOC.
* Stránky `.shtml` a knihy EPUB, které nejsou zabalené do archivu zip, otevřené pomocí souboru `.opf`.
* Archiv zip s částmi MP3 nebo M4B se otevře jako jedna zvuková kniha.
* Soubory nápovědy Qt (`.qch`), dokumentace, kterou čtou Qt Assistant a Qt Creator, například dokumentace samotného Qt a CMake.
* Knihy QRead (`.qrd`), kopie každé otevřené knihy uložené programem QRead, které se poprvé otevřou na místě, kde jste přestali číst v QRead.

##### Audioknihy
* Přejít na čas (`Ctrl+J`) skočí na zadaný čas, například `1:23:45` nebo `+5:00`.
* `=` také oznámí, jak daleko jste v knize a jak dlouhá je, a `Shift+=` oznámí totéž pro kapitolu, také v nabídce Zvuk jako Announce Chapter Time.
* Přejít na procenta přehrává od zadaného místa, nikoli od začátku kapitoly, do které toto místo spadá.
* Tlačítka pro přehrávání, pozastavení a přeskakování na náhlavní soupravě ovládají knihu a přehrávání se přesune na nové výchozí výstupní zařízení, když se změní.

##### Obecné
* Nahlásit problém v nabídce Nápověda odešle hlášení o tom, co se pokazilo, a nabídne se při dalším spuštění poté, co se Paperback neočekávaně ukončí.
* `Shift+=` v textové knize oznámí, jak daleko jste v kapitole a kolik slov zbývá.
* Obrázky s prázdným popisem v knihách EPUB a HTML se zobrazí, pokud jsou dostatečně velké na to, aby byly obsahem, například naskenované dopisy a obrázky.
* K Vzorcům uvnitř odkazů a buněk tabulek lze přejít.
* Export do HTML zachovává citace, obrázky s popiskem, seznamy definic, poznámky na okraji, zalomení řádků, horní indexy a dolní indexy.
* Ve Windows čtečky obrazovky při čtení oznamují odkazy v dokumentu slovem „odkaz“ a kliknutím na odkaz se na něj přejde, stejně jako klávesou `Enter`.
* Nové nastavení rozložení stránek pro soubory PDF čtené ve špatném pořadí, na kartě Dokumenty v Nastavení a pro jeden dokument v Zobrazit > Rozvržení stránky: Podle sloupců najde sloupce podle toho, kde je text umístěn, místo aby se řídilo dokumentem, a dokáže zachovat každý řádek zvlášť. Nahrazuje nastavení, které zachovávalo řádky zvlášť. Totéž dělá `pb --layout`.

##### iOS a Android
* Přejít na má pro audioknihy režim Čas, na klávesnici iPadu s `Cmd+J`, a obrazovka přehrávání ukazuje, jak daleko jste se dostali a jak dlouhá kniha je.
* Každá kniha si pamatuje svou navigační jednotku.
* Zavřít všechny v nabídce Další možnosti zavře všechny otevřené dokumenty.
* Záložky a poznámky, z tlačítka v horní liště čtečky: podržte je nebo použijte akce odečítače obrazovky, abyste přidali poznámku nebo otevřeli seznam Záložky. Jsou to stejné záložky, které si uchovává desktopová verze, takže se přenášejí v souborech `.paperback` a klávesy pro záložky z desktopu fungují s klávesnicí.
* Klepnutím na průběh pod lištou čtení nahlas se přepne na průběh kapitoly: její název, pozice v procentech a zbývající slova, nebo její časy v audioknize.
* Nastavení rozvržení stránky pro PDF čtená ve špatném pořadí najdete v Nastavení a v nabídce Další možnosti pro jedno PDF nebo dokument XPS.
* Android má slovník řeči v Nastavení a obě aplikace nyní čtou svá pravidla úplně stejně jako desktopová verze. Pravidla uložená v iOS se přenesou při prvním spuštění.

##### pb
* pb je u většiny textových formátů dvakrát až čtyřikrát rychlejší a převádí najednou tolik dokumentů, kolik je procesorů, nebo tolik, kolik určí `--jobs`.
* `--braille-table` vybere kód braillské knihy, `--list-braille-tables` vypíše seznam kódů a `--version` oznámí, o kterou verzi pb jde.

#### Changed
* Nastavení je rozděleno do šesti karet, pro každý druh nastavení jedna.
* PDF, velké referenční příručky CHM a knihy MOBI se otevírají rychleji.
* Instalační program pro Windows se ptá na méně věcí: Paperback se zobrazuje v nabídce Otevřít v programu pro každý formát, který umí číst, a instalace nabízí nastavení jako výchozí aplikace jen pro knihy EPUB a soubory PDF. Zástupce v nabídce Start je nyní ve výchozím nastavení zapnutý.
* Instalační program pro Windows se otevře v jazyce zobrazení Windows, pokud je Paperback do tohoto jazyka přeložen, a pokud není, zeptá se, který jazyk použít.

#### Opraveno

##### Obecné
* Klávesové zkratky s interpunkcí fungují na každém rozložení klávesnice a přiřazují se podle umístění klávesy na americké klávesnici.
* Paperback už nezamrzá, když zkratka se `Shift` a interpunkcí otevře Nastavení, když se z příkazového řádku otevře soubor, který nelze přečíst, ani když výsledky OCR, soubor z jiné kopie nebo časovač vypnutí dorazí při otevřeném dialogu.
* Velmi hluboce vnořené dokumenty HTML a XML už nezpůsobují pád.
* Konfigurace, kterou se nepodaří načíst, se uloží jako soubor `.bad` místo přepsání a ukládání už ji nemůže nechat napůl zapsanou.
* Soubor > Ukončit uloží velikost okna a otevřenou kartu a odstraní ikonu v oznamovací oblasti.
* Paperback skrytý v oznamovací oblasti už nezaměstnává jádro procesoru a zavřené dialogy už nezůstávají v paměti.
* Když se za běhu Paperbacku otevře několik souborů, otevřou se všechny.
* Název dokumentu se oznámí při otevření, aniž by se předtím zavřel dialog.
* Číslo kapitoly položky obsahu se oznámí společně s jejím názvem.
* V systémech macOS a Linux se dokument, který je příliš dlouhý na načtení najednou, už nepřesune na svůj konec a neuloží tuto pozici jako pozici čtení.
* V systému macOS se přehrávání přesune na nové výchozí výstupní zařízení, například po odpojení sluchátek, místo aby ztichlo až do restartu Paperbacku.
* V systému macOS VoiceOver čte ovládací prvky každé skupiny v Nastavení uvnitř této skupiny, číselná pole, například Rychlost čtení, pojmenovává podle jejich popisků a už nečte název rozbalovací nabídky dvakrát.

##### Dokumenty
* Stránky, které používají tabulku pro své rozvržení, se čtou jako text, takže v nich fungují Najít, `Enter` i nadpisy.
* Seznamy slov, které znovu začínají číslování, se pokaždé číslují stejně, od své hodnoty restartu.
* Řádky tabulek OpenDocument uvnitř řádků záhlaví a skupin řádků se již nevynechávají.
* Vnořené seznamy v knihách DTBook zachovávají své úrovně.
* Poškozené soubory MOBI již nezpůsobují pád.
* Stránka manuálu, která přesměrovává na stránku, jež není nainstalována, uvádí, o kterou stránku jde.
* Textové soubory ve středoevropské nebo jiné národní znakové sadě a textové soubory DOS se otevírají se správnými znaky místo symbolů uvnitř slov.
* Položka obsahu, jejíž kotva leží uvnitř řádku s jejím názvem, například po iniciále, přejde na začátek tohoto řádku a její nadpis se čte tak, jak je řádek napsán.
* Export do formátu Markdown již nezapisuje prázdné značky tučného písma ani kurzívy.

##### iOS a Android
* iOS: Čtení nahlas se na iOS 27.3 už nezastaví po prvním odstavci.
* iOS: Zavřená stažená kniha zůstane zavřená.
* Android: Odkazy, obrázky a tabulky už nejsou po emoji na stejném řádku umístěny chybně.
* Odebrání otevřeného dokumentu z Nedávné dokumenty tento dokument zavře, stejně jako ve Windows.
* iOS: VoiceOver už v Nedávné dokumenty nenabízí Odebrat dvakrát a Velikost textu a Pauza mezi odstavci v Nastavení jsou nyní vždy jedním nastavitelným ovládacím prvkem.

##### Linux
* Sestavení pro Linux opět funguje na Ubuntu 24.04 a dalších systémech se stejnou knihovnou glibc.
* Soubor odeslaný do již spuštěné kopie se otevře okamžitě.

### Verze 1.1

#### Přidáno

##### Obecné
* Maďarský překlad a uživatelská příručka.
* Otevřete dokument z odkazu na všech platformách. `F5` ho stáhne znovu.
* `F5` znovu načte dokument.
* `Ctrl+1` až `Ctrl+9` přeskočí na prvních devět otevřených dokumentů.
* `Ctrl+Tab` a `Ctrl+Shift+Tab` přepínají mezi dokumenty v systémech macOS a Linux.
* Dialog Otevřít a Všechny dokumenty otevřou každý dokument, který vyberete, vždy na samostatné kartě.
* Uložte obrázek z kontextové nabídky.
* Exportujte záložky a poznámky jako text nebo HTML.
* Nastavení úrovně protokolování a toho, zda funkce Najít označí nalezenou shodu.
* Globální klávesou pro okno může být libovolná klávesa, nastavuje se na nové záložce Celosystémové v části Nastavit klávesové zkratky.
* Kopírování oznámí, kolik textu bylo zkopírováno, a text zůstane ve schránce i po zavření aplikace Paperback.
* Každá položka nabídky má v každém jazyce vlastní přístupovou klávesu.
* Nečitelný soubor zip se otevře jako seznam dokumentů, které obsahuje.

##### Nové formáty
* Word pro Windows 1 a 2, Word pro DOS, Word pro Mac 4 a 5 a unicodové verze Wordu 6 a 95.
* PowerPoint 95.
* FictionBook zabalený do archivu zip (`.fb2.zip`).
* Knihy DAISY 3, které jsou pouze DTBook v archivu zip, nebo pouze zvukové.

##### OCR
* OCR v Linuxu prostřednictvím Tesseractu.
* Rozpoznat aktuální stránku (`Ctrl+Shift+R`) znovu přečte stránku, na které se nacházíte, i když obsahuje text.
* `Enter` na obrázku přečte jeho text.
* Rozpoznaný text sleduje rozvržení stránky a je uložen v paměti, takže se naskenovaný dokument otevře rovnou s textem.
* Dávkové OCR umí znovu zpracovat stránky, které text obsahují, čte několik stránek najednou a zastaví se, když dokument zavřete.

##### Audioknihy
* Rychlosti až 4x všude, zapamatované napříč relacemi.
* Ovládání hlasitosti.

##### PDF dokumenty
* Nový engine pro PDF: rychlejší, využívá všechna jádra procesoru a nepotřebuje knihovnu pdfium.
* Nadpisy nalezené na stránkách bez značek a lepší názvy.
* Nastavení pro zachování opakujících se záhlaví a zápatí stránek.

##### Další dokumenty
* Word: číslované a odrážkové seznamy, poznámky pod čarou, vysvětlivky na konci dokumentu, komentáře, alternativní text obrázků, navigace po seznamech a vlastní stránky Wordu.
* OpenDocument: poznámky pod čarou a komentáře za textem.
* Názvy a autoři z metadat dokumentu ve formátech Word, PowerPoint, OpenDocument, RTF, Markdown a reStructuredText.
* Komiksy: název, autor textu, typy stránek a záložky ze souboru `ComicInfo.xml`.
* FB2: nadpisy, obsah a samostatné řádky veršů.
* Obrázky v knihách MOBI, KF8 a v komprimovaných knihách DAISY lze uložit a přečíst pomocí OCR.
* Matematika ohraničená dolary v Markdownu.
* Direktivy Sphinx v reStructuredText.
* Obrázky bez popisu se zobrazují jako [Obrázek].

##### iOS a Android
* Řádek Jazyk v Nastavení.
* Informace o dokumentu ukazují váš postup a u audioknihy počet souborů a celkovou dobu přehrávání.
* Textový režim se zapamatuje.
* Po hledání pomocí Najít se čtení nepřetržitě nezastaví.
* iOS: textový režim byl přepracován pro VoiceOver. Funkce Číst vše projde celou knihu, rotory dosáhnou na všechen obsah, seznamy a tabulky jsou skutečné seznamy a tabulky, tříprstým švihnutím se otáčejí stránky a tříprstým klepnutím se oznámí stránka a procento.
* iOS: hlas, rychlost a výška hlasu pro každou knihu v části Řeč pro tuto knihu.
* iOS: dokumenty chráněné heslem.
* iOS: sdílení zazipovaných knih DAISY a audioknih ve formátu MP3 do Paperback.
* iOS: časovač vypnutí zastaví audioknihy.
* iOS: slovenština a ukrajinština.
* Android: změny rychlosti a výšky hlasu se projeví u právě čteného odstavce a fungují s výchozím systémovým syntezátorem.
* Android: funguje na zařízeních x86_64.

##### macOS
* Univerzální aplikace, nativní na Intelu i na čipech Apple silicon.
* Nástroj pb je součástí aplikace.

##### pb
* Převádějte po stranách, celou složku, seznam souborů (`--files-from`) nebo odkaz.

#### Změněno
* Panel nabídek je přeorganizován do osmi nabídek.
* Stavový řádek zobrazuje „Průběh“ místo „Čtení“.
* Příkazy nabídek oznamují, co provedly, a nezanikají při zavírání nabídky.
* Aktualizace ukončí Paperback běžným způsobem a přenesou ho zpět do popředí.
* Obrovské textové soubory se otevírají s zlomkem paměti a limit 4 GB je pryč.
* Převod MOBI, Wordu a HTML, Najít vše a vyhledávání ve Všechny dokumenty jsou rychlejší.
* Spustitelný soubor pro Windows je o 3 MB menší.

#### Opraveno

##### Obecné
* Klávesové zkratky pro interpunkci na rozloženích klávesnice, které k nim vyžadují Shift; Klávesové zkratky upozorní na všechny, které vaše rozložení nedokáže napsat.
* Fokus se po `Win+D` vrací do dokumentu.
* Pády při otevírání záložek u nového dokumentu, ve funkci Najít vše a u některých poškozených souborů MOBI.
* Hledání pomocí regulárních výrazů vybere celou shodu.
* Stavový řádek u audioknihy už nepřepíná mezi průběhem zvuku a textu.
* Počet slov zahrnuje i text přečtený pomocí OCR.
* Skenované stránky už neoznamují svůj vlastní obrázek.
* Volba PATH v instalačním programu.
* Aktualizace v Linuxu najdou svá stažení a AppImage se aktualizuje jako AppImage.
* Řádek s komentářem v souborech Word a OpenDocument je přeložen.

##### Dokumenty
* Soubory Windows Write, které se otevíraly jako binární.
* PDF: text opakovaný na zlomech stránek ve značkovaných PDF, druhé sloupce čtené jako první, ztracené mezery a pomlčky na koncích řádků, text ve fontech Type 3 a vodicí tečky v obsahu.
* RTF: samotné konce řádků CR, seznamy s odrážkami tvořenými pomlčkami, text před prvním odstavcem, text s diakritikou a znaky CJK, text ztracený po escapovaném zpětném lomítku a RTF uložené jako `.doc`.
* Soubory Wordu a PowerPointu s poškozenými kontejnery, které Word přesto otevře.
* Text Wordu ve sledovaných změnách, polích a buňkách tabulek.
* Odkazy v PowerPointu, snímky bez textu a emoji.
* `<` a `&` v buňkách tabulek ve Wordu, PowerPointu a OpenDocument.
* OpenDocument soubory chráněné heslem z aktuálního LibreOffice.
* Soubory CHM v jejich kódové stránce a soubory HTML a DAISY v jejich deklarovaném kódování.
* Zazipované knihy DAISY, jejichž odkazy používají nesprávnou velikost písmen, a knihy DAISY 2.02, u kterých se četla jen první fráze sekce.
* Manuálové stránky, které přesměrovávají pomocí `.so`.
* Úvodní metadata (front matter) v Markdownu čtená jako text.

##### macOS
* Navigace na začátek řádku, aktivace klávesnicí a oznámení o kopírování.
* Příkaz kontextové nabídky VoiceOveru otevře kontextovou nabídku aplikace Paperback.
* Klávesové zkratky v nabídkách se již neoznamují místo toho, co daná položka dělá.

##### iOS a Android
* iOS: spuštění už není ukončeno systémem při obnovování velkých knih.
* iOS: aplikace se znovu otevře na záložce, kterou jste četli, zavření záložky už nepřečte předchozí knihu a Nedávné dokumenty si udržují své pořadí.
* iOS: zvukové knihy se už nerozbalují znovu při každém spuštění.
* iOS: pravidla regulárních výrazů ve slovníku řeči podporují `\1`.
* Android: čtení nahlas z dokumentů chráněných heslem.
* Android: Předchozí na začátku už znovu nečte první odstavec a textový režim už neskáče při posouvání.
* Android: nižší spotřeba baterie při čtení a při pozastavení.

### Verze 1.0

Verze 1.0 je první vydání na všech pěti platformách: Windows, macOS, Linux, iOS a Android, přičemž aplikace pro iOS a Android jsou dostupné v App Store a Google Play.

#### Přidáno

##### Obecné
* Podpora Linuxu ve formě AppImage nebo tar.gz s integrací do desktopu, takže se dokumenty otevírají přímo ze správce souborů.
* Začátek výběru označíte pomocí `Alt+F9`, vše od něj až po místo, kam jste se dostali, zkopírujete pomocí `Alt+F10` a zpět k označenému místu se vrátíte pomocí `Alt+Shift+F9`. Takto lze zkopírovat dlouhý úsek textu, aniž byste ho museli procházet výběrem pomocí kláves Shift a šipek. Všechny tři příkazy najdete v nabídce Nástroje > Select and copy.
* Zkratka `=` nyní oznamuje kromě procent také stránku, např. „15 %, stránka 30“, a u dokumentů bez čísel stránek zůstává beze změny.
* Okno O programu nyní zobrazuje licenci Paperbacku a všechny překladatele.
* Ukrajinský překlad.

##### Nové formáty
* Archivy komiksů (`.cbz`).
* Audioknihy M4B rozdělené na kapitoly.
* Manuálové stránky, `man` i BSD `mdoc`, komprimované gzipem i nekomprimované.
* Audioknihy MP3, rozdělené na kapitoly, pokud je soubor obsahuje.
* Dokumenty reStructuredText.
* Soubory Windows Write (`.wri`).
* Soubory WinHelp (`.hlp`).
* Dokumenty Word 6 a Word 95.

##### OCR
* Naskenované stránky PDF lze nyní rozpoznat pomocí OCR zabudovaného ve Windows a macOS. Stisknutím `Enter` na naskenované stránce ji rozpoznáte, nebo použijte Dávkové OCR (`Ctrl+Shift+O`) pro rozsah stránek.

##### Navigace
* Vzorce MathML v EPUB a HTML se pomocí MathCAT zobrazují jako AsciiMath. Pomocí `M` nebo `Shift+M` se mezi vzorci pohybujete, a stisknutím `Enter` nebo `Space` otevřete původní MathML v Zobrazení vzorce.
* Tlačítko Najít vše v dialogu Najít, které zobrazí seznam všech řádků s nalezenou shodou, takže můžete přeskočit přímo na ten, který potřebujete.
* Zobrazení Tabulky, Seznamy a Stránky v seznamu prvků (`F7`).
* Přejít na řádek, Přejít na stránku a Přejít na procenta nyní přijímají `+n` a `-n` pro posun relativně k vaší aktuální pozici.
* Knihy ve formátech EPUB, MOBI a CHM, které nemají vlastní nadpisy, nyní nabízejí navigaci po nadpisech podle obsahu.
* Knihy ve formátu KF8 (AZW3) nyní podporují navigaci po sekcích.
* Stránky EPUB, které obsahují pouze obrázek, nyní zobrazují řádek, takže na ně můžete přejít a nebudou se přeskakovat.

##### Zvukové knihy
* Ovládání rychlosti přehrávání, od poloviční rychlosti až po trojnásobnou. Použijte `Ctrl+Shift+.` a `Ctrl+Shift+,` nebo nabídku Nástroje.
* Záložky a poznámky v knihách obsahujících pouze zvuk si nyní pamatují přesný čas, ve kterém jste je vytvořili.
* Přechod na následující a předchozí pozici (`Alt+Left` a `Alt+Right`) nyní funguje i ve zvukových knihách.
* Průběh zvukové knihy se nyní měří podle její nahrávky, takže Přejít na procenta a stavový řádek odpovídají tomu, jak daleko skutečně jste.

##### Nedávné dokumenty
* Položka Vymazat nedávné dokumenty v podnabídce Nedávné dokumenty.

##### PDF dokumenty
* Nastavení, které ponechá každý řádek PDF samostatně, místo aby je spojovalo do odstavců.
* Obrázky a grafy v PDF se nyní oznamují.
* U PDF, které obsahují strukturu pro čtení, ale žádný z obrázků neoznačují, se nyní tyto obrázky oznamují, místo aby byly z knihy zcela vynechány.

##### Webové zobrazení
* Jakýkoli dokument lze nyní otevřít ve webovém zobrazení, nejen EPUB, HTML a Markdown.

##### Čitelnost
* Nadpisy se nyní vykreslují ve velikosti odpovídající jejich úrovni a obrázky i tabulky jsou odděleny od okolního textu.

##### pb
* `pb --list-formats` vypíše všechny formáty, které pb umí číst.
* pb nyní uvádí, který soubor se nepodařilo přečíst, a z jakého důvodu.

#### Opraveno

##### Obecné
* Kniha znovu otevřená při spuštění se nyní začne číst okamžitě, místo aby mlčela, dokud ji nezavřete a znovu neotevřete.
* Dokument, jehož soubor zmizel, lze nyní odstranit ze seznamu Všechny dokumenty, místo aby v něm zůstával, bez ohledu na to, kolikrát to potvrdíte.
* Opravena chyba způsobující pád při zavírání aplikace Paperback.
* Zavření aplikace Paperback nyní okno skryje okamžitě, místo aby zůstalo na obrazovce během ukládání.
* Velké knihy s minimálním formátováním se nyní otevírají zhruba za polovinu času.
* Zprávy vybrané z nabídky, například „Tento dokument neobsahuje žádný zvuk“, už čtečka obrazovky nepřerušuje dříve, než je uslyšíte.
* Otevření dokumentu už nenechává položku Znovu otevřít naposledy zavřený povolenou, když není co znovu otevřít.
* Paperback už neopakuje pokusy o otevření dokumentů v seznamu nedávných, které zmizely, a omezuje počet ukládaných nedávných dokumentů.
* Starý soubor nastavení INI se nyní po převedení do nového formátu smaže.
* Názvy dialogů pro font a barvy a nabídka Exportovat jako ve vietnamštině jsou nyní přeloženy.
* Aktualizace nyní přenese znovu spuštěné okno do popředí, místo aby zůstalo za všemi ostatními okny v seznamu `Alt+Tab`.
* Zalamování řádků se nyní u velkých dokumentů projeví okamžitě, místo aby se celý dokument načítal znovu.

##### Navigace
* `Alt+Left` nyní přejde zpět na místo, ze kterého jste skočili, a ne na starší pozici.
* Zvuky záložek se nyní přehrají jen tehdy, když přejdete přes záložku, nikoli když se ocitnete na řádku, na kterém se nachází.
* Zavření obsahu, seznamu prvků a dialogů Přejít na vás nyní přenese rovnou na řádek, na kterém skončíte, a nemusíte znovu poslouchat, jak odečítač čte celé okno.
* Přejít na řádek, Přejít na stránku a Přejít na procenta nyní odmítnou čísla mimo rozsah dokumentu, místo aby vás tiše přenesly někam jinam.
* NVDA již nepřeruší oznámení, když dokument nemá žádné stránky.
* Stisknutí tlačítka OK v obsahu bez pohybu nyní přejde na položku, která už byla vybraná.
* Obsah, seznam prvků a seznam záložek se již nezpomalují ani nezamrzají u knih s tisíci položek.
* Šipky nahoru a dolů si nyní pamatují svůj sloupec pro každý dokument zvlášť, místo aby ho přenášely při přepnutí karty.

##### Audioknihy
* Přehrávání zvuku nyní na macOS používá `Control+Space`, protože `Command+Space` patří Spotlightu.

##### Dokumenty PDF
* Opraveno čtení souborů PDF exportovaných z Apple Pages jako prostého textu, bez nadpisů a seznamů, se kterými byly napsány.
* Opraveno dělení odstavců a nadpisů v PDF na každém řádku i rozpadání slov na mezerách.
* Opraveno slučování číslovaných nadpisů v PDF do jednoho nadpisu.
* Opraveno otevírání prázdných souborů PDF, jejichž stromová struktura nevede k žádnému textu.
* Řádky sázené neproporcionálním písmem, například kód, se již nespojují do odstavců.
* Záhlaví a zápatí stránek se již nečtou na každé stránce u PDF bez značek.
* U souborů PDF, které označují záhlaví a zápatí stránek jako běžný text, se již na každé stránce neopakuje název a číslo stránky mezi dvěma odstavci.
* Soubory PDF nyní zobrazují svůj skutečný název namísto názvu souboru.

##### Knihy MOBI/AZW3
* Velké knihy MOBI již nezpůsobují nedostatek paměti a po 20 MB se už neukončují.
* Knihy MOBI a AZW3 se nyní otevírají mnohem rychleji.
* Opraveno mizení seznamu kapitol u knih MOBI.
* Opraven zkomolený text v místech, kde knihy MOBI přecházejí z jednoho záznamu na další.

##### Webové zobrazení
* Webové zobrazení už nenačítá celou obrovskou knihu najednou.
* Webové zobrazení nyní zobrazuje dokumenty celé, když je celé zobrazuje čtečka, a ne jen jejich část.

##### Další formáty
* Knihy FictionBook (.fb2) napsané v kódování windows-1251, což je většina z nich, se nyní otevřou, místo aby se nedaly vůbec přečíst.
* Knihy FictionBook, které používají jmenný prostor nebo entitu HTML, jež nikdy nedeklarovaly, se nyní otevřou a nejsou odmítnuty jako poškozené.
* Knihy ve starších kódováních se nyní otevírají mnohem rychleji.
* Opraveno otevírání některých čínských textových souborů jako nečitelného textu.
* Soubory OpenDocument chráněné heslem nyní vyžadují zadání hesla a nejsou hlášeny jako poškozené.
* Starší soubory PowerPoint chráněné heslem se nyní otevřou a starší snímky PowerPoint již neztrácejí svůj text.
* Textové soubory uložené s příponou `.rtf` se nyní otevřou jako text, místo aby skončily chybou.
* Řídicí slova RTF se již nezobrazují jako text.

#### iOS a Android

Aplikace pro iOS a Android otevřou všechny formáty, které zvládá desktopová verze, a nabízejí:

* Čtení nahlas s možností výběru hlasu, rychlosti a výšky hlasu; ovládání rychlosti řeči přímo na liště čtení; a volitelnou pauzu mezi odstavci.
* Přehrávání audioknih ve formátech DAISY, M4B a MP3, které pokračuje na pozadí i ze zamknuté obrazovky.
* Navigaci podle nadpisů, stránek, odkazů, tabulek, seznamů a dalších prvků z lišty čtení, a také obsah a funkci Najít.
* Časovač vypnutí, počet slov a export dokumentů, na iOS navíc slovník výslovnosti. Na iOS export probíhá přes nabídku sdílení, takže kniha může putovat do jiné aplikace nebo do Souborů, v jiném formátu nebo přesně tak, jak je.
* Možnosti velikosti textu, mezer a textu s vysokým kontrastem.
* Klávesové zkratky, které odpovídají desktopové verzi.

### Version 0.9.2
* Audioknihy už nenutí váš odečítač obrazovky číst řadu mezer, když přejdete do textového pole.
* Audioknihy nyní při procházení po sekcích oznamují název souboru.
* Audioknihy nyní hlásí svou skutečnou délku, místo aby tvrdily, že každý soubor v nich trvá 24 hodin.
* Zavření Webového zobrazení klávesou Escape už nevyvolá ladicí upozornění poté, co jste v něm následovali odkaz.
* Kopírování po použití Vybrat vše nyní zkopíruje celý dokument, a ne jen jeho aktuálně načtenou část.
* Najít nyní přeskočí rovnou na nalezený řádek, takže nemusíte čekat, až odečítač obrazovky znovu přečte celé okno, když se fokus vrátí do knihy.
* Opraveno otevírání souborů EPUB, které obsahují zbloudilý blok ZIP64 a které se odmítaly otevřít s chybou „Invalid local file header“.
* Opraveno vracení dlouhých dokumentů na začátek, když je odečítač obrazovky četl souvisle.
* Odkazy ve Webovém zobrazení nyní přejdou na sekci, na kterou ukazují, místo aby selhaly s chybou „File not found“.
* Automatické oznámení „Document reloaded“ už nepřeruší odečítač obrazovky uprostřed věty, ale počká, až dokončí, co právě říká.
* Karta Obecné v dialogu Nastavení nyní prochází své možnosti klávesou Tab v pořadí, v jakém jsou zobrazeny na obrazovce, přičemž kanál aktualizací následuje hned za možností vyhledávání aktualizací.
* Windows nyní v nabídce Otevřít v programu vždy zobrazí „Paperback“, místo úplného popisu programu.
* Počet slov a Informace o dokumentu nyní ukazují, kolik souborů audiokniha obsahuje a jak dlouhá je celkem.

### Verze 0.9.1
* Zvuky záložek a poznámek se nyní přehrávají i v macOS.
* Knihy DAISY nyní v macOS přehrávají zvuk, místo aby se otevřely a jejich časová osa se procházela v tichosti.
* Opraveno mizení kudrnatých uvozovek, em pomlček a podobných znaků z dokumentů RTF, kvůli kterému se okolní slova slévala dohromady.
* Opraveno vkládání nezpracovaných dat obrázků RTF do dokumentu ve formě změti znaků.
* Opraveno podmenu Nedávné dokumenty, které si ponechávalo zastaralé položky, dokud se něco jiného nepostaralo o jeho obnovení.
* Klávesové akcelerátory jsou zpět ve všech překladech, takže například ruské nabídky jsou opět přístupné z klávesnice.
* Velké dokumenty CHM se nyní otevírají až sedmkrát rychleji.
* Otevřené dokumenty jsou nyní registrovány ve Windows, takže se zobrazují v seznamu odkazů na hlavním panelu a v seznamu nedávných položek nabídky Start.
* Možnosti byly přejmenovány na Nastavení, v souladu s mobilními aplikacemi a v macOS i s konvencí platformy.
* Paperback si nyní mezi spuštěními pamatuje polohu, velikost a maximalizovaný stav okna.
* Množná čísla se nyní překládají, takže zprávy, které něco počítají, se čtou správně i v jazycích, které potřebují více než jeden tvar.
* Výběr souboru ncc.html knihy DAISY nyní otevře úplnou zvukovou knihu, nikoli jen její text.
* Názvy akcí v dialogu Nastavení klávesových zkratek lze nyní překládat.
* Název dokumentu je nyní v záhlaví okna na prvním místě, takže otevřené knihy lze rozlišit na hlavním panelu i v přepínači Alt+Tab.
* Dialog aktualizace je nyní přeložen.

### Verze 0.9.0

#### Přidáno

##### Obecné
* Nástroj příkazového řádku s názvem pb, který rychle převede libovolný z formátů podporovaných aplikací Paperback do HTML, Markdownu nebo prostého textu.
* Možnost znovu načíst dokumenty, které byly na disku změněny jinými programy.
* Možnost Zobrazit zdroj, která otevře zdroj dokumentu na nové kartě, což se hodí například při úpravách Markdownu.
* Text dokumentu je nyní stránkovaný, takže knihy s desítkami milionů slov se teď načtou během několika sekund. Pokud na cokoli divného narazíte, nahlaste to prosím.

##### Podpora platforem
* Podpora ARM64 Windows!
* Nativní podpora macOS!
* Přepínač celoobrazovkového režimu.

##### Dialog Všechny dokumenty
* Tlačítko pro vyhledání chybějících knih, které pouze změnily svou cestu.
* Filtr stavu a stavový řádek, díky nimž můžete filtrovat podle stavu dokumentu a vidět, kolik dokumentů je zobrazeno a vybráno.
* Zkratka `Ctrl+Shift+A` pro zrušení výběru všech dokumentů.

##### Možnosti a čitelnost
* Karta čitelnosti s následujícími možnostmi:
    * Zalamovat řádky (přesunuto z části Obecné);
    * Zobrazovat tabulky přímo v textu (novinka v tomto vydání, viz níže);
    * Font;
    * Barva pozadí;
    * Velikost řádkování;
    * Mezery mezi odstavci;
    * Mezery mezi písmeny;
    * Zarovnání textu.
* Položka nabídky pro zalamování řádků a k ní příslušná klávesová zkratka.
* Přepínač určující, jak se mají zobrazovat tabulky, a sjednocené zobrazení tabulek napříč dokumenty.

##### Navigace
* Podpora navigace podle kontejnerů.
* Možnost automaticky přesunout kurzor na začátek řádku při přechodu mezi řádky, podobně jako v režimu procházení ve čtečkách obrazovky.
* Klávesová zkratka rovnítko pro oznámení aktuální pozice v procentech v dokumentu.

##### Záložky
* Dočasné záložky: v každém dokumentu můžete mít jednu a zůstanou zachovány. Pomocí lomítka ji nastavíte a pomocí zpětného lomítka na ni skočíte.

##### Počet slov
* Odhadovaná doba čtení v dialogu Počet slov a také možnost nastavit si vlastní rychlost čtení, aby byl tento údaj skutečně užitečný.
* Pokud je při otevření dialogu Počet slov aktivní výběr, zobrazí se nyní také počet vybraných slov.

##### Klávesové zkratky
* Možnost přizpůsobit každou klávesovou zkratku v aplikaci pomocí jednoduchého dialogu.
* Nastavitelná klávesová zkratka pro obnovení okna aplikace Paperback ze systémové oblasti hlavního panelu.

##### Jazyky
* Nizozemština, finština a polština.

##### Export
* Rozšířili jsme položku nabídky Exportovat, takže nyní umožňuje export do formátů HTML a Markdown, nejen do prostého textu.

##### Aktualizátor
* Tlačítko pro zrušení v dialogu průběhu aktualizace.
* Aktualizátor nyní ověřuje, že stažený soubor nebyl pozměněn.

##### Webové zobrazení
* Webové zobrazení se nyní otevře na vaší aktuální pozici čtení.

##### Knihy DAISY
* Podpora knih DAISY 2.0.
* Podpora přehrávání zvuku DAISY 2.02.

##### Zvukové knihy
* Možnost přehrávat zvukové knihy; v současné době jsou podporovány zvuk DAISY (včetně DAISY zvuk + text) i archivy zip se zvukovými soubory.
* Klávesové zkratky a položky nabídky pro přehrávání či pozastavení vyprávění, posun vpřed a vzad a úpravu velikosti posunu.
* Možnosti pro synchronizaci kurzoru čtení s přehráváním zvuku, nastavení velikosti posunu ve zvuku a volbu, zda posun za konec kapitoly pokračuje do další kapitoly.

##### Dokumenty CHM
* Podpora seznamů, položek seznamů, obrázků a ilustrací.

##### PowerPoint
* Dokumenty PowerPoint nyní podporují tabulky.

#### Opraveno

##### Obecné
* Dokumenty zakódované ve starších kódováních CJK, jako jsou GBK, Big5 a Shift_JIS, se nyní zobrazí správně a ne jako změť nečitelných znaků.
* Opraveno: „Znovu otevřít naposledy zavřený“ se pokoušel znovu otevřít přibalený soubor readme.
* Opraveno: vybraná karta nezískala po restartu Paperback správně fokus.
* Opraveno zacházení Paperback se soubory na síťových discích ve Windows: po stisknutí možnosti zobrazit soubor ve složce se nyní fokus správně přesune na soubor na síťovém úložišti a cesty už neobsahují zvláštní znaky.
* Soubory .paperback se už při obnovování dokumentů nenačítají násilně; místo toho budete při jejich nalezení požádáni o potvrzení.
* Možnost otevřít nadřazenou složku nyní v průzkumníku vybere daný soubor.
* Otevření souboru readme nyní respektuje vámi zvolený jazyk.
* Uživatelské rozhraní Paperback se nyní správně škáluje na displejích s vysokým DPI.
* Při otevření nápovědy v Paperback se nyní správně aktualizuje nabídka a fokus se přesune na textové pole.
* Přechod na mnohem bezpečnější způsob IPC ve Windows.
* Při přepínání mezi kartami se nyní přečte název aktivního dokumentu.
* Snížena paměťová náročnost u velkých dokumentů díky zmenšení vnitřních indexových tabulek jednotlivých znaků na polovinu.

##### Dialog Všechny dokumenty
* Klávesa Escape nezavírala dialogy Informace o dokumentu a Všechny dokumenty.
* Záhlaví okna se neaktualizovalo po zavření dokumentu z dialogu Všechny dokumenty.
* Soubor Readme.html se již nebude přidávat do seznamu Všechny dokumenty, když se otevře pomocí `Shift+F1`.
* Odebrání dokumentů z dialogu Nedávné dokumenty nyní zavře také jejich aktivní kartu.
* Filtr vyhledávání se nyní po odebrání dokumentu zachová.

##### Navigace
* Navigace po stránkách v některých situacích oznamovala nesprávný text řádku.
* Přejít na řádek, Přejít na stránku a Přejít na procenta umísťovaly kurzor na nesprávnou pozici ve velkých dokumentech.
* Najít a Najít následující nerespektovaly načtené okno dokumentu ve velkých dokumentech.

##### Záložky
* Zvuky záložek a poznámek se nyní správně přehrávají výhradně tehdy, když přejdete na slovo, které nějakou obsahuje.

##### Čitelnost
* Použití Zalamování řádků vás přesune na začátek dokumentu.

##### Webové zobrazení
* Dialog webového zobrazení nešlo zvětšovat ani zmenšovat a otevíral se ve velmi malé počáteční velikosti.
* Obrázky se nyní v integrovaném webovém zobrazení správně zobrazují.

##### Aktualizátor
* Aktualizátor nyní správně zobrazuje obsah značek pro kód v Markdownu v poznámkách k vydání.

##### Knihy DAISY
* Knihy DAISY zobrazují ve stavovém řádku nesprávné informace.
* Načítání knih DAISY s chybnými deklaracemi kódování.

##### Dokumenty RTF
* Zpracování dokumentů RTF obsahujících nelatinské znaky.
* Skupiny `\pict` v RTF, takže data vložených obrázků už nepronikají do textu dokumentu.

##### Knihy Mobi/AZW3
* Kotvy filepos v knihách Mobi rozdělovaly značky HTML a vkládaly do textu knihy nesmyslné znaky.
* Odkazy ve starších knihách Mobi.
* Výrazně vylepšená analýza formátu AZW3.

##### Dokumenty Word
* Dokumenty Word s názvy stylů specifickými pro dané národní prostředí, u nichž se nadpisy nezobrazovaly správně.

##### Dokumenty HTML/XHTML
* Prvky dl, dt a dd nevytvářejí v dokumentech XHTML zalomení řádků.

##### Dokumenty PDF
* Paperback nyní u chybně označených PDF přechází na extrakci prostého textu.
* Dokumenty PDF, které v názvech nebo záložkách obsahují řídicí znaky, již při otevření nezpůsobí pád aplikace Paperback.

### Version 0.8.5
* Přidána podpora stránek v knihách EPUB.
* Přidána podpora šifrovaných dokumentů Microsoft Office. Aktuálně jsou podporovány starší formát Word, moderní formát Word a moderní formát PowerPoint; starší formát PowerPoint je plánován do budoucna.
* Přidána podpora starších dokumentů Microsoft Word!
* Přidána podpora starších prezentací PowerPoint!
* Přidána podpora knih ve formátech MOBI a AZW3!
* Přidána podpora označených souborů PDF (tagged PDF)!
* Přidána zkratka `ctrl+q` pro ukončení aplikace.
* Přidána podpora knih ve formátu ZIP z Bookshare (DAISY i Word)!
* Alternativní text vložených obrázků by se nyní měl zobrazovat správně.
* Dokumenty CHM nyní správně podporují navigaci pomocí interních odkazů.
* Opraveno přejít na stránku, které se mýlilo o 1.
* Opraveno nefunkční zavírání dialogu Otevřít jako klávesou Escape.
* Opraveno nezobrazování kontextové nabídky čtečky po kliknutí pravým tlačítkem nebo stisknutí klávesy Applications.
* Opraveno, že se při otevírání dokumentů z příkazového řádku někdy zaměřil nesprávný dokument.
* Soubory PDF obsahující pouze obrázky jsou opět rozpoznány a aplikace na jejich existenci upozorní.
* Mezi obrázky a figurami je nyní možné procházet pomocí `g`/`shift+g` a `f`/`shift+f`.
* Paperback nyní respektuje nastavení tmavého režimu vaší aplikace.
* Odstraněna podpora DAISY XML, protože již není potřeba.
* Ve stromu obsahu jsme se vrátili k nativní navigaci pomocí prvního písmene ve Win32.
* Dialog chyby při načítání nyní zobrazuje podrobnější chybová hlášení.
* Webové zobrazení se nyní otevře mnohem rychleji a plynuleji.

### Verze 0.8.2
* Přidána podpora stran pro dokumenty RTF!
* Opravena chyba, kdy se při otevření webového zobrazení v souborech EPUB obsahujících externí odkazy tyto odkazy automaticky aktivovaly.
* Opravena chyba, kdy parser RTF v ojedinělých případech nevložil mezeru mezi slova.
* Opraveno rozdělování odstavců do několika krátkých řádků v některých dokumentech PDF.
* Dokumenty PDF nyní mají základní podporu navigace pomocí odkazů a nadpisů!
* Tabulátory a konce řádků v RTF se nyní zobrazují přesně tak, jak jsou uvedeny v dokumentu.
* Návrat ke osvědčené knihovně pdfium pro zpracování PDF, díky čemuž je vykreslování PDF opět mnohem spolehlivější.

### Version 0.8.1
* Přidána zkratka `Ctrl+Shift+T` pro znovuotevření naposledy zavřeného dokumentu.
* Dialog Všechny dokumenty nyní podporuje výběr více dokumentů, které se otevřou najednou.
* Opraveno několik chyb v parseru RTF.
* Opraveno poškození cest k souborům obsahujícím znaky mimo ASCII (například bosenské š, č, ć, ž) při otevření souboru prostřednictvím druhé instance Paperback.
* Opraveno čtení textu z PDF ve špatném pořadí a nesprávné mezery kolem slov psaných s velkým písmenem.
* Opraveno pomalé načítání dokumentů při otevírání velkých souborů.
* Opravena lokalizace tlačítek Ano/Ne v potvrzovacích dialozích.

### Verze 0.8.0
* Přidány japonský, zjednodušený čínský a vietnamský překlad!
* Přidán automatický aktualizátor, který nyní nahradí aktuálně nainstalovanou verzi Paperbacku, místo aby pouze stáhl novou verzi!
* Přidána volitelná zvuková odezva při dosažení záložky nebo poznámky, děkujeme Andre Louisovi za zvuky!
* Přidána podpora dokumentů RTF!
* Přidána podpora dokumentů DAISY XML.
* Přidána podpora souborů Flat Open Document Text!
* Přidána podpora prezentací Flat Open Document!
* Přidána podpora oddělovačů pomocí kláves s a shift+s.
* Jakýkoli přesun o více než 300 znaků se nyní automaticky přidá do historie navigace.
* Opraveno obnovení okna Paperbacku ze systémové oblasti oznámení.
* Opraveno zobrazování surového textu místo vykresleného HTML u dokumentů Markdown ve Webovém zobrazení.
* Opraveno nesprávné vykreslování tabulek v souborech Markdown.
* Soubory PDF obsahující pouze obrázky vás nyní při pokusu o jejich načtení na tuto skutečnost upozorní.
* Správně vložen údaj o verzi do spustitelného souboru Paperbacku.
* Dialog možností byl pro snazší používání a orientaci rozdělen na karty.
* Pro zpracování PDF se nyní používá Hayro, což přináší větší spolehlivost, rychlost a méně knihoven DLL.
* Celá aplikace byla přepsána do jazyka Rust. Nový kód je bezpečnější, načítá dokumenty rychleji a lépe se udržuje i rozšiřuje.
* Kontextová nabídka textového ovládacího prvku nyní obsahuje akce specifické pro čtečku místo obecných položek, jako je vyjmout a vložit.

### Version 0.7.0
* Přidána podpora tabulek pro dokumenty založené na HTML a XHTML! Mezi tabulkami se pohybujete pomocí `T` a `Shift+T` a stisknutím `Enter` zobrazíte tabulku ve webovém zobrazení.
* Přidána základní funkce webového vykreslování! Stisknutím `Ctrl+Shift+V` otevřete aktuální část dokumentu ve webovém vykreslovači, což se hodí pro obsah, jako je složité formátování nebo ukázky kódu.
* Přidán ruský překlad, děkujeme Ruslanu Gulmagomedovovi!
* Do dialogu Všechny dokumenty bylo přidáno tlačítko Smazat všechny.
* Kontrola aktualizací nyní při dostupnosti nové verze zobrazuje poznámky k vydání.
* Opraveno obnovení okna ze systémové oblasti.
* Opraveny překlady tlačítek Ano/Ne v potvrzovacích dialozích.
* Opraveno načítání konfigurace při spuštění jako správce.
* Opraveno zpracování komentářů v dokumentech XML a HTML.
* Opraveno zpracování obsahu v knihách Epub 2.
* Opraveno přecházení na další položku se stejným písmenem v obsahu.
* Opraveno nesprávné skrývání dialogu hledání při použití tlačítek další/předchozí.
* Opraveno, že vás obsah v souborech epub občas přenesl na špatnou položku.
* Opraveny různé problémy se zpracováním prázdných znaků v XML, HTML a značkách pre.
* Opravena chyba o jedna v navigaci po odkazech.
* Opraveno, že některé knihy měly na koncích řádků přebytečné mezery.
* Opraveny různé chyby parseru.
* Položky nabídky související se záložkami a seznam prvků jsou nyní správně zakázány, když není otevřen žádný dokument.
* Vylepšeno zpracování seznamů v různých formátech dokumentů.
* Vylepšen postup překladu pro přispěvatele.
* Mnoho vnitřních úprav kódu, při nichž byla převážná část aplikační logiky přesunuta z C++ do Rustu pro lepší výkon a snazší údržbu.

### Version 0.6.1
* Přidána podpora PDF chráněných heslem!
* Přidána velmi základní funkce přechodu na předchozí/následující pozici. Pokud stisknete enter na interním odkazu a kurzor se přesune, tato pozice se nyní zapamatuje a lze se na ni vrátit pomocí `alt+left/right` (šipek).
* Přidán seznam prvků! Zatím zobrazuje pouze strom všech nadpisů v dokumentu nebo seznam odkazů, ale do budoucna se počítá s jeho rozšířením.
* Přidána možnost spouštět Paperback ve výchozím nastavení maximalizovaný.
* Opraveny odkazy v některých dokumentech EPUB, které nefungovaly správně.
* Opraveno zpracování obsahu (TOC) v dokumentech EPUB obsahujících relativní cesty.
* Opraveno, že některé dokumenty EPUB nezobrazovaly název nebo autora.
* Opraveno nesprávné zobrazování názvů některých kapitol EPUB v dialogu obsahu.
* Opraveno, že nebylo možné použít mezerník k aktivaci tlačítek OK/Zrušit v dialogu obsahu.
* Vylepšeno zpracování nadpisů v dokumentech Word.
* Nyní uslyšíte hlasovou zpětnou vazbu, pokud je seznam nedávných dokumentů prázdný, když se pokusíte zobrazit tento dialog.

### Verze 0.6.0
* Do dialogu Možnosti byla přidána nová volba, která zobrazí nabídku Přejít na ve mnohem kompaktnější podobě; ve výchozím stavu je zaškrtnutá.
* Přidána volba, díky níž se navigace podle strukturálních prvků zalamuje.
* Do nabídky Nástroje byla přidána volba pro otevření složky, v níž se nachází aktuálně vybraný dokument.
* Přidán poměrně jednoduchý, ale velmi účinný systém aktualizací.
* Přidána základní funkce časovače vypnutí, dostupná pomocí `Ctrl+Shift+S`.
* Přidána podpora čtení e-knih FB2!
* Přidána podpora čtení prezentací OpenDocument!
* Přidána podpora čtení textových souborů OpenDocument!
* Záložky nyní mohou označovat celý řádek, nebo jen určený text. Pokud při vytváření záložky nemáte nic vybráno, chování je stejné jako před verzí 0.6 a označí se celý řádek. Pokud ale vyberete nějaký text, do záložky se zahrne pouze tento text.
* K záložkám lze nyní připojit volitelné textové poznámky! Mezi záložkami s poznámkami se pohybujete pomocí `N` a `Shift+N`, nebo můžete pomocí zvláštních klávesových zkratek zobrazit dialog záložek se všemi záložkami, pouze s poznámkami, nebo pouze se záložkami bez poznámek.
* Záložky v dialogu záložek už nebudou mít otravnou předponu „záložka x“.
* E-knihy EPUB obsahující HTML obsah vydávající se za XML se nyní zpracují správně.
* Opraveno načítání velkých dokumentů Markdown.
* Opraveno aktivování tlačítka OK stisknutím mezerníku ve stromovém zobrazení obsahu.
* Opraveno zpracování bílých znaků na začátku značek pre v dokumentech HTML i XHTML.
* Opraveno, že textové pole občas nezískalo zpět fokus po návratu do okna Paperback.
* Opraveno, že textové pole v dialogu Přejít na procenta neaktualizovalo hodnotu posuvníku.
* Opraveno vykreslování vlastních ID HTML v dokumentech Markdown.
* HTML uvnitř bloků kódu v Markdownu se nyní vykresluje správně.
* Pokud načítáte knihu pomocí parametru příkazového řádku, zatímco již běží jiná instance Paperback, už se nezobrazí chyba, když načtení dokumentu potrvá déle než 5 vteřin.
* Pokud spouštíte Paperback jako správce, konfigurace se nyní správně načítá a ukládá.
* Záložku nyní můžete smazat přímo z dialogu záložek.
* Nyní je možné importovat a exportovat záložky a pozici čtení pro konkrétní dokument. Vygenerovaný soubor se jmenuje podle daného souboru a má příponu `.paperback`. Pokud se takový soubor při načítání dokumentu nachází ve stejné složce, načte se automaticky. Jinak jej můžete importovat ručně pomocí položky v nabídce Nástroje.
* Odkazy uvnitř dokumentů jsou nyní plně podporovány! Pomocí `k` a `Shift+K` se pohybujete vpřed a vzad mezi nimi a klávesou `Enter` nějaký otevřete či aktivujete.
* Mnoho vnitřních úprav, díky nimž je aplikace rychlejší a binární soubor menší.
* Obsah Markdown se nyní před vykreslením předzpracovává, aby odpovídal specifikaci CommonMark.
* Navigace podle seznamů a jejich položek je nyní plně podporována! Pomocí `L` a `Shift+L` se pohybujete po samotných seznamech a pomocí `I` a `Shift+I` po položkách seznamů.
* Klávesa Delete na numerické klávesnici nyní kromě běžné klávesy Delete odstraňuje dokumenty z panelu karet.
* Paperback se nyní může volitelně minimalizovat do oznamovací oblasti systému! Tato volba je ve výchozím stavu vypnutá, ale po jejím zapnutí minimalizace ze systémové nabídky umístí Paperback do oznamovací oblasti, odkud jej obnovíte kliknutím na vytvořenou ikonu.
* Paperback je nyní plně přeložitelný! Seznam podporovaných jazyků je zatím poměrně malý, ale neustále roste!
* Paperback má nyní oficiální web na adrese [paperback.dev](https://paperback.dev)!
* Dokumenty PPTX nyní zobrazí základní obsah se všemi snímky.
* Úplná cesta k otevřenému dokumentu se nyní zobrazuje v dialogu Informace o dokumentu.
* Instalační program nyní obsahuje volbu pro zobrazení souboru readme v prohlížeči po dokončení instalace.
* Seznam nedávných dokumentů byl výrazně rozšířen! Místo pouhých posledních 10 otevřených dokumentů nyní zobrazí nastavitelný počet, přičemž ostatní kdy otevřené dokumenty jsou dostupné prostřednictvím malého dialogu.
* Různá drobná vylepšení čteček napříč celou aplikací, včetně vkládání prázdného řádku mezi snímky v prezentacích PPTX, opravy zpracování nových řádků uvnitř odstavců ve wordovských dokumentech a přidání odrážek k položkám seznamů.

### Version 0.5.0
* Přidána podpora dokumentů Microsoft Word!
* Přidána podpora prezentací PowerPoint!
* Opraveno, že některé položky nabídky nebyly zakázané, když nebyl otevřený žádný dokument.
* Opravena orientace posuvníku Přejít na procenta.
* Opraven obsah v knihách Epub s URL-kódovanými cestami k souborům a/nebo ID fragmentů.
* Opraveno podivné odstraňování bílých znaků z nadpisů XHTML.
* Opraveno zpracování bílých znaků uvnitř vnořených značek pre v dokumentech HTML.
* Dokumenty HTML a Markdown nyní podporují funkci obsahu! Když načtete dokument HTML/Markdown, Paperback si z struktury nadpisů ve vašem dokumentu vytvoří vlastní obsah a zobrazí vám ho v dialogu `ctrl+t`.
* Dokumenty HTML nyní budou mít jako název to, co je nastaveno ve značce title, pokud existuje. Jinak budou nadále používat název souboru bez přípony.
* Přešli jsme z UniversalSpeech na používání živé oblasti (live region) pro hlášení řeči. To znamená, že společně s programem již nejsou distribuovány žádné knihovny DLL čteček obrazovky a bude podporováno více čteček obrazovky, například Microsoft Narrator.
* Přešli jsme na jiné knihovny pro práci se soubory zip, aby bylo možné otevřít širší škálu knih ve formátu epub.
* Dialog, který se vás ptá, zda chcete dokument otevřít jako prostý text, byl kompletně přepracován a nyní vám umožňuje otevřít dokument jako prostý text, HTML nebo Markdown.
* Dialog Přejít na procenta nyní obsahuje textové pole, do kterého můžete ručně zadat procento, na které chcete skočit.
* Parser HTML nyní rozpozná dd, dt a dl jako prvky seznamu.
* Obsah v knihách Epub bude opět zachován přesně.
* Při odstraňování prázdných řádků se nyní bere v úvahu unicodová nezlomitelná mezera.
* Už se vás nebude ptát, jak chcete otevřít nerozpoznaný soubor, při každém jeho načtení, ale pouze poprvé.

### Version 0.4.1
* Do instalátoru byla přidána volitelná ikona v nabídce Start.
* Obsah by měl být nyní v některých případech přehlednější, například pokud mají podřazená a nadřazená položka stejný text na stejné pozici, uvidíte nyní pouze nadřazenou položku.
* Opraven obsah v některých dokumentech CHM.
* Opraven obsah v knihách ve formátu Epub 3, které obsahují absolutní cesty.
* Dokumenty CHM by nyní měly zobrazovat svůj název podle nastavení v souboru metadat.

### Version 0.4.0
* Přidána podpora souborů CHM!
* Přidána podpora záložek! Záložek můžete mít libovolně mnoho napříč libovolným počtem dokumentů. Mezi nimi můžete skákat dopředu a dozadu pomocí b a shift+b, jednu nastavit pomocí control+shift+b a dialog pro přechod na konkrétní záložku vyvolat pomocí control+b.
* Vedle přenosného souboru zip byl přidán instalátor! Instalátor nainstaluje Paperback do adresáře Program Files a automaticky za vás nastaví přidružení souborů.
* Textové soubory s BOM by se nyní měly dekódovat správně a BOM se již nebude zobrazovat ani na začátku textu.
* Do stavového řádku bylo přidáno mnohem více informací. Nově zobrazuje aktuální řádek, znak a procento přečteného textu.
* Komentáře HTML a obsah značek script a style se již nebudou zobrazovat ve výstupu textu.
* Pokud Paperbacku v příkazovém řádku předáte relativní cestu, nově ji správně vyhodnotí.
* Přesun na zadané procento nyní obsluhuje samostatný dialog s posuvníkem, který je dostupný pomocí control+shift+g.
* Dokumenty bez známého názvu nebo autora budou mít nyní vždy výchozí hodnotu.
* Logika ukládání pozice je nyní mnohem chytřejší a zapisuje na disk, jen když je to nezbytně nutné.
* Dokument, na kterém jste byli při zavření Paperbacku, si aplikace nyní pamatuje i po svém restartu.
* Vstup do dialogů Přejít na řádek a Přejít na stránku by se nyní měl důkladněji ošetřovat.
* Opravena navigace v obsahu u knih EPUB 3 s relativními cestami v manifestu.

### Verze 0.3.0
* Opravena obsah (table of contents) v knihách EPUB s manifesty kódovanými pomocí URL.
* Opravena navigace podle nadpisů v dokumentech HTML obsahujících vícebajtové znaky Unicode.
* Opraveno vysoké vytížení procesoru u dokumentů s dlouhými názvy, způsobené regresí ve wxWidgets.
* Opraveno načítání textových souborů UTF-8.
* Opraveno chybné umístění kurzoru při použití vnořených položek obsahu v knihách EPUB.
* Opraveno zhroucení aplikace při ukončení v určitých případech.
* V dialogu Možnosti přibylo zaškrtávací políčko pro zapnutí nebo vypnutí zalamování řádků!
* Nyní je možné přispět na vývoj Paperbacku, a to buď novou položkou Přispět v nabídce Nápověda, nebo odkazem pro sponzorování projektu ve spodní části hlavní stránky repozitáře na GitHubu.
* Dokumenty Markdown nyní vždy budou mít název a Paperback by nyní měl být schopen načíst prakticky jakýkoli soubor Markdown.
* Dokumenty PDF nyní vždy budou mít název, i když chybí metadata.
* Knihovna pro PDF byla nahrazena knihovnou používanou v Chromiu, což vede ke znatelně spolehlivějšímu zpracování PDF ve všech ohledech.
* Nyní může být spuštěna pouze jedna instance Paperbacku. Spuštění souboru paperback.exe s názvem souboru, když už je Paperback spuštěn, otevře daný dokument v již běžící instanci.
* Nyní můžete dokument v ovládacím prvku s kartami zavřít stisknutím klávesy Delete.

### Version 0.2.1
* Do popisku stránky v dialogu Přejít na stránku bylo přidáno celkové číslo stránek.
* Mezi obsahem dokumentu a seznamem otevřených dokumentů se nyní můžete přepínat klávesou Tab.
* Opraveno otevírání nedávných dokumentů při použití klávesových zkratek pro nadpisy, pokud jste jich měli dostatek.
* Paperback nyní z textového výstupu odstraní nepotřebné měkké spojovníky.
* Opraveno, že vás navigace po nadpisech občas umístila na nesprávný znak.

### Version 0.2.0
* Přidána podpora dokumentů Markdown!
* Přidána podpora dokumentů PDF, včetně možnosti procházet mezi stránkami!
* Přidány klávesové zkratky pro navigaci podle nadpisů v obsahu HTML, včetně knih EPUB a dokumentů Markdown. Tyto zkratky byly navrženy tak, aby fungovaly podobně jako ve čtečce obrazovky.
* Opraveno načítání knih EPUB s názvy souborů kódovanými pomocí URL v jejich manifestech.
* Opraveno načítání knih EPUB 3 s vloženým XHTML.
* Pokud dokument nepodporuje obsah nebo sekce, je nyní vyslovena zpráva, místo aby byly položky nabídky zakázány.
* Přidána nabídka Nedávné dokumenty! Aktuálně ukládá posledních 10 otevřených dokumentů a stisknutím klávesy Enter na některém z nich se otevře ke čtení.
* Zcela přepsán dialog Najít, takže se mnohem snáze používá, a přibyla také historie posledních 25 hledání a podpora regulárních výrazů!
* Dříve otevřené dokumenty si aplikace nyní pamatuje i po restartu. To lze nastavit pomocí nové položky Možnosti v nabídce Nástroje.
* Přidána zkratka Shift+F1 pro otevření souboru readme přímo v aplikaci Paperback.

### Verze 0.1.0
* První vydání.
