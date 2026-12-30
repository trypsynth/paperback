<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,32398ebd); please review and edit as needed -->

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

[Seznam změn](https://paperback.dev/changelog-cs.html) uvádí novinky v každé verzi.
