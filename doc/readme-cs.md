<!-- machine-translated from doc/readme.md (source-hash: d86cceecefa7505d; sections: dac496c9,e2725f20,105e592c,0866bac8,7e568c6e,022141e0,b7f93f8c,899c0816,b17aa0a9,0136544f,2671102b,7e5b8f6f,6c77e381,cc45f088,9e2ee66c,19306b0d,173d3ab6,2d4a0ff2,8de6fa85,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback - verze 1.3

## Úvod

Paperback otevírá e-knihy, dokumenty a audioknihy ve více než třiceti formátech. Každý dokument dostane vlastní kartu a všechny je procházíte, vyhledáváte v nich a přidáváte do nich záložky stejnými příkazy. Paperback vám také umí číst nahlas a umí naskenovat papír a převést ho na text. Plně spolupracuje se čtečkami obrazovky, a pokud čtete zrakem, můžete změnit písmo, barvy i rozestupy.

Vytvořil jsem ho, protože jsem pro všechno, co čtu, potřeboval jinou aplikaci. Na vysoké škole mi profesoři posílali soubory PowerPointu a Wordu, moje PDF se otevírala ve webovém prohlížeči a mé vlastní knihy byly většinou ve formátu EPUB, který vyžadoval ještě další aplikaci. Jsem nevidomý, takže jsem se pokaždé musel učit i jinou sadu příkazů. Jednoho léta jsem si sedl, že na pár dní zkusím naprogramovat něco lepšího, a vyrostla z toho čtečka, kterou jsem chtěl. Pokud se vám v ní nějaká kniha neotevře správně, [pošlete mi ji](https://paperback.dev/support) a já to opravím.

## Začínáme

### Instalace Paperbacku

Paperback si stáhněte z [paperback.dev/downloads](https://paperback.dev/downloads). Je zdarma pro Windows 10 a novější, macOS 15 a novější a většinu systémů Linux.

* Ve Windows spusťte instalační program. Zeptá se, zda má být Paperback vaší výchozí aplikací pro knihy EPUB a soubory PDF. Pokud vás Windows upozorní, že aplikaci nezná, zvolte „Další informace“ a poté „Přesto spustit“.
* V macOS otevřete soubor `.dmg` a přetáhněte Paperback do složky Aplikace.
* V Linuxu stáhněte soubor AppImage, nastavte mu oprávnění ke spuštění a spusťte ho. Poprvé se zeptá na totéž jako instalační program pro Windows.

K dispozici je také přenosná verze, kterou můžete mít na USB disku. Ve Windows rozbalte soubor `.zip`, v Linuxu soubor `.tar.gz` a spusťte Paperback z této složky. Nastavení, pozice čtení i záložky se ukládají přímo tam. Nedávejte ji do složky Program Files, protože do ní Paperback nemůže nic ukládat.

### Otevření první knihy

Stiskněte `Ctrl+O`, vyberte soubor a začněte číst pomocí šipek nebo příkazu čtečky obrazovky pro plynulé čtení. Na Macu všude, kde tento průvodce uvádí `Cmd`, používejte `Ctrl`, pokud není uvedeno jinak.

Paperback si vždy pamatuje, kde jste skončili, a při příštím spuštění znovu otevře vše, co jste měli otevřené. Pokud byste raději začínali s prázdným oknem, vypněte na kartě Obecné v Nastavení možnost „Restore previously opened documents on startup“.

Otevřených dokumentů můžete mít, kolik chcete, každý na své vlastní kartě. Mezi nimi se přepínáte pomocí `Ctrl+Tab` a `Ctrl+R` zobrazí seznam všech dokumentů, které jste kdy otevřeli.

### Deset kláves, které se naučit jako první

Mnoho klávesových zkratek v aplikaci Paperback tvoří jednotlivá písmena, stejně jako ty, které váš odečítač obrazovky používá na webových stránkách. Těchto deset kláves vám postačí pro většinu knih, ostatní jsou uvedeny v části [Klávesové zkratky](#keyboard-shortcuts):

* `Ctrl+T` otevře obsah.
* `H` přejde na další nadpis.
* `]` přejde na další oddíl, což je ve většině e-knih další kapitola.
* `K` přejde na další odkaz a `Enter` ho otevře.
* `Alt+Left` (`Cmd+[` v systému macOS) vás vrátí na místo, kde jste byli před následováním odkazu nebo skokem jinam.
* `Ctrl+F` vyhledá text a `F3` (`Cmd+G` v systému macOS) hledá znovu.
* `=` vám oznámí, jak daleko jste v knize.
* `Ctrl+Shift+B` nastaví záložku.
* `Ctrl+Space` (`Control+Space` v systému macOS) přečte knihu nahlas, nebo ji přehraje, pokud jde o audioknihu.
* `Ctrl+F4` (`Cmd+W` v systému macOS) zavře knihu.

Chcete-li se pohybovat opačným směrem, přidejte k písmenu klávesu `Shift`. U oddílů je to `[`.

Pokud uslyšíte něco jako „Žádné nadpisy.“, kniha žádné nemá. Mnoho knih je bez nadpisů.

Každou zkratku v aplikaci Paperback můžete změnit pomocí volby Nastavit klávesové zkratky na záložce Obecné v Nastavení.

## Jak se zorientovat

### Pohyb podle písmen

Tato písmena přejdou na další prvek daného druhu a s klávesou `Shift` na předchozí:

* `H` pro nadpisy, nebo `1` až `6` pro nadpisy dané úrovně.
* `K` pro odkazy.
* `P` pro stránky.
* `L` pro seznamy a `I` pro položky v seznamu.
* `T` pro tabulky.
* `G` pro obrázky a `F` pro obrázky s popisky.
* `M` pro vzorce.
* `S` pro oddělovače.

`]` a `[` přejdou na další a předchozí oddíl. V seznamu nebo tabulce vás `,` přenese za její konec a `Shift+,` na její začátek.

Paperback se zastaví u posledního prvku každého druhu. Pokud chcete, aby začal znovu od začátku dokumentu, zapněte možnost „Cyklická rychlá navigace“ na kartě Čtení v Nastavení.

### Odkazy, tabulky a vzorce

`Enter` přejde na odkaz a tabulku nebo vzorec otevře ve vlastním okně, kde fungují příkazy vašeho odečítače obrazovky pro práci s tabulkami a matematikou. Webové odkazy se otevřou ve vašem prohlížeči.

`Alt+Left` (`Cmd+[` v macOS) vás po následování odkazu vrátí zpět a `Alt+Right` (`Cmd+]` v macOS) vás posune znovu vpřed.

### Obsah a seznam prvků

`Ctrl+T` otevře obsah na kapitole, ve které se právě nacházíte. Dokumenty HTML a Markdown žádný obsah nemají, proto ho Paperback vytvoří z jejich nadpisů.

`F7` zobrazí seznam všech nadpisů, odkazů, stránek, tabulek nebo seznamů v dokumentu. Co se má zobrazit, vyberete v nabídce Zobrazit. Je to nejrychlejší způsob, jak najít odkaz, když si pamatujete jen to, co říkal.

### Přechod na stránku, řádek nebo procento

* `Ctrl+P` přejde na stránku.
* `Ctrl+G` (`Cmd+L` v macOS) přejde na řádek.
* `Ctrl+Shift+G` (`Cmd+Shift+L` v macOS) přejde na procento.

Čísla stránek se přebírají z dokumentu, takže spousta elektronických knih žádná nemá.

### Najít

`Ctrl+F` otevře Najít a `F3` a `Shift+F3` (`Cmd+G` a `Cmd+Shift+G` v macOS) přejdou na další a předchozí shodu, aniž by se dialog znovu otevíral. Stisknutím šipky dolů v poli pro vyhledávání zobrazíte své dřívější hledané výrazy.

Najít vše vypíše každý řádek, na kterém se nachází shoda. Vyberte jeden a stisknutím `Enter` na něj přejděte.

Můžete rozlišovat velká a malá písmena, hledat celá slova nebo použít regulární výraz. Paperback nalezený text vybere. Pokud byste raději, aby se na něj pouze přesunul kurzor, vypněte na kartě Čtení v Nastavení možnost „Zvýraznit nalezený text“.

### Výběr a kopírování

Fungují všechny obvyklé klávesy pro výběr a `F6` při každém stisknutí vybere více: slovo, poté větu, řádek, odstavec, stránku a celý dokument. `Shift+F6` se vrátí o krok zpět a `Ctrl+F6` přečte vybraný text.

U delší pasáže stiskněte `Alt+F9` (`Cmd+F9` v macOS) na jejím začátku, přejděte na její konec a stisknutím `Alt+F10` (`Cmd+F10` v macOS) zkopírujte vše mezi tím.

## Záložky a poznámky

### Nastavení záložky

Stisknutím `Ctrl+Shift+B` vložíte záložku na místo, kde se právě nacházíte. Pokud nejprve vyberete nějaký text, záložka bude zahrnovat pouze tento text. V audioknize bez textu si záložka zapamatuje přesný čas.

Chcete-li záložku odstranit, stiskejte `B` nebo `Shift+B`, dokud na ni nenarazíte, a poté znovu stiskněte `Ctrl+Shift+B`. Pokud byla vytvořena na vybraném textu, smažte ji ze seznamu záložek.

### Přidání poznámky

`Ctrl+Shift+N` nastaví záložku s připojenou poznámkou. Pokud už na místě, kde se nacházíte, záložka je, přidá poznámku k ní, nebo vám umožní upravit poznámku, kterou už má. `Ctrl+Shift+W` (`Control+Shift+W` na macOS) otevře poznámku ve vlastním okně, což se hodí u dlouhých poznámek.

### Jak se k nim vrátit

`B` a `Shift+B` se pohybují mezi vašimi záložkami, `N` a `Shift+N` mezi záložkami s poznámkami. Paperback přečte nejdřív poznámku a potom řádek, na kterém se nachází.

`Ctrl+B` zobrazí seznam všech, počínaje tou, která je vám nejblíž. Stisknutím `Enter` na ni přejdete, stisknutím `Delete` ji smažete. Odtud můžete také upravovat poznámky. `Ctrl+Alt+B` otevře stejný seznam, ve kterém budou jen běžné záložky, a `Ctrl+Alt+M` jen poznámky.

Když se přesunete na záložku, přehraje se zvuk, a pro poznámku se přehraje jiný. Ve Windows se může zvuk přehrát také vždy, když je kdekoli ve slově, řádku nebo odstavci, na který jste se přesunuli, nějaká záložka. Tohle chování změníte, nebo zvuky vypnete, pomocí volby „Zvuky záložek a poznámek“ na kartě Zvuk v Nastavení.

### Dočasné záložky

Někdy si chcete jen něco zkontrolovat, aniž byste ztratili své místo, a skutečná záložka se zdá zbytečná. Stisknutím `/` nastavíte dočasnou záložku, můžete se libovolně daleko vydat jinam a poté stisknutím `\` se vrátíte přesně zpět. Na každý dokument máte jednu a zůstane zachována i po restartování Paperback.

### Export a import

`Ctrl+Shift+E` uloží vaše záložky, poznámky a pozici čtení do souboru `.paperback` a `Ctrl+Shift+I` takový soubor importuje. Mobilní aplikace používají stejné soubory. Pokud je takový soubor vedle knihy a má stejný název, Paperback vám při otevření knihy nabídne jeho import. Import nahradí záložky, které už v dané knize máte.

`Ctrl+Alt+E` uloží vaše záložky a poznámky jako textový soubor nebo soubor HTML, který si můžete přečíst nebo někomu poslat.

## Poslech

Paperback vám umí přečíst jakýkoli dokument nahlas a také přehrává audioknihy. Klávesa `Ctrl+Space` (na macOS `Control+Space`) spouští i zastavuje obojí.

### Čtení nahlas

Stiskněte `Ctrl+Space` a Paperback začne číst od kurzoru. Funguje to ve Windows a macOS, ale na Linuxu zatím ne.

Kurzor sleduje čtení, a pokud jím pohnete, čtení pokračuje od nového místa. Uprostřed věty můžete stisknout `H` nebo použít Najít a prostě dál poslouchat.

* `'` přeskočí na další odstavec a `;` se vrátí o jeden zpět.
* `Ctrl+Shift+.` čte rychleji a `Ctrl+Shift+,` čte pomaleji.
* `Ctrl+'` zvýší hlasitost a `Ctrl+;` ji sníží.

Ve Windows fungují také tlačítka pro přehrání, pozastavení a přeskočení na headsetu nebo klávesnici. Čtení se zastaví, když přepnete na jiný dokument.

### Výběr hlasu

Hlasy najdete ve skupině Číst nahlas na kartě Zvuk v Nastavení, spolu s jejich rychlostí a výškou. Tlačítkem Přehrát ukázku si můžete poslechnout, co jste vybrali. Za každý odstavec můžete také přidat pauzu až do délky jedné vteřiny.

V systému Windows je k dispozici také seznam motorů:

* OneCore je výchozí a obsahuje hlasy, které jsou součástí systému Windows.
* SAPI 5 obsahuje většinu hlasů, které jste si koupili nebo nainstalovali sami, včetně starých 32bitových. Pokud máte stejný hlas ve 32bitové i 64bitové verzi, můžete 32bitový skrýt.
* SAPI 4 obsahuje velmi staré syntetizéry, například Microsoft Sam. Zobrazí se pouze v případě, že je máte nainstalované.

Chcete-li knize přiřadit její vlastní hlas, otevřete Nastavení přímo v dané knize, vyberte hlas a zaškrtněte „Use this voice, rate and pitch for this book only“.

### Slovník řeči

Pokud hlas neustále vyslovuje nějaké slovo špatně, můžete to opravit pomocí funkce Slovník řeči na kartě Zvuk v Nastavení. Vyberte Přidat, do pole Vzorek napište slovo a do pole Náhrada napište, jak má znít. Velká písmena se musí shodovat. Pokud necháte náhradu prázdnou, slovo se přeskočí.

Pravidlo může platit pro všechny hlasy nebo jen pro některé z nich. Když je zaškrtnuto „Match whole words only“, pravidlo pro „Ann“ se nedotkne slova „Annual“.

Fungují i regulární výrazy. Nastavte „Platí pro“ na „Celé odstavce“ a poté zaškrtněte „Regulární výraz“. V náhradě je `\1` to, co odpovídá první skupině.

### Audioknihy

Paperback přehrává soubory M4B, MP3, FLAC, Ogg, Opus, WAV a AIFF, knihy DAISY a archivy zip se soubory MP3 nebo M4B. Zapamatuje si přesný čas, kde jste skončili.

* `'` a `;` přeskočí vpřed a zpět o 10 vteřin. `Shift+'` a `Shift+;` to změní na libovolnou hodnotu od 5 vteřin do jedné hodiny.
* `Ctrl+Shift+.` a `Ctrl+Shift+,` mění rychlost, od 0,5x do 4x. Platí stejně pro všechny vaše audioknihy.
* `Ctrl+'` a `Ctrl+;` mění hlasitost, od 10 % do 200 %. Každá kniha má svou vlastní.
* `Ctrl+J` přejde na zadaný čas, například `1:23:45`. Můžete také zadat `+5:00` pro skok o pět minut vpřed, nebo `-5:00` pro skok zpět. V některých knihách DAISY to nefunguje, protože neuvádějí délku svých nahrávek.
* `=` vám řekne, jak daleko v knize jste, a `Shift+=`, jak daleko v kapitole.

Některé knihy DAISY obsahují kromě nahrávky i celý text. V nich kurzor sleduje vyprávění a přechod na nadpis přesune nahrávku na dané místo. Toto chování můžete vypnout volbou „Sync caret to audio playback“ na kartě Zvuk v Nastavení.

Pokud se přeskakování zastaví na konci kapitoly, zapněte na stejné kartě volbu „Seeking past the end of a chapter continues into the next“.

### Časovač vypnutí

`Ctrl+Shift+S` nastaví časovač vypnutí. Jakmile čas vyprší, Paperback uloží vaši pozici a zavře se. Dalším stisknutím `Ctrl+Shift+S` časovač zrušíte. Stavový řádek ukazuje, kolik času zbývá.

## Skenování a OCR

OCR převádí obrázek textu na text, který si můžete přečíst. Paperback používá OCR zabudované ve Windows a macOS, které čte jazyky přidané v nastavení vašeho systému. V Linuxu nainstalujte Tesseract a jeho jazykové balíčky ze správce balíčků.

### Skenované soubory PDF

Některé soubory PDF jsou pouze obrázky stránek. Paperback na každé z nich zobrazí text „[Image only. Press enter to OCR.]“ a stisknutím `Enter` se daná stránka přečte.

Chcete-li přečíst všechny najednou, stiskněte `Ctrl+Shift+O` pro Dávkové OCR a zvolte Spustit OCR. Místo toho můžete zadat rozsah stránek. Stránky, které už text obsahují, se přeskočí, pokud nezaškrtnete „Include text pages too“. Zastavíte ho opětovným stisknutím `Ctrl+Shift+O`.

Některé soubory PDF obsahují nesmyslný text, obvykle kvůli špatnému OCR, které provedl někdo jiný. `Ctrl+Shift+R` znovu přečte stránku, na které se nacházíte, a nahradí dosavadní text. Funguje to i u komiksů.

Paperback rozpoznaný text ukládá, takže je stále k dispozici, když dokument příště otevřete.

### Text v obrázcích

Stiskněte `Enter` na obrázku a přečtete si text, který obsahuje. Pokud je obrázek zároveň odkazem, `Enter` následuje odkaz a příkaz pro přečtení textu najdete v kontextové nabídce (`Shift+F10`). Stejná nabídka umožňuje uložit obrázek do souboru.

### Skenování papíru

Soubor > Skenovat dokument naskenuje papír vaším skenerem a otevře ho jako dokument. Paperback nahlas oznamuje každý krok a okno samotného skeneru se nikdy neotevře.

Měl by fungovat jakýkoli skener, který funguje v aplikaci pro skenování ve vašem systému, včetně síťových. V Linuxu nainstalujte `sane-utils` a pro síťové skenery také `sane-airscan`.

Při prvním použití Paperback vyhledá skenery a zobrazí jejich seznam. Poté používá ten, který jste použili naposledy. Najít další skenery hledá znovu. Můžete zvolit:

* Zdroj: plochý skener, nebo jedna či obě strany každého listu v podavači dokumentů.
* Barva: stupně šedi, nebo barevně. OCR čte obojí stejně dobře a soubory ve stupních šedi jsou třikrát menší.
* Rozlišení: pro OCR je nejlepší 300 DPI.
* Přeskakovat prázdné stránky: je určeno pro podavač dokumentů a zpočátku je vypnuto. Stránka jen s nepatrným podpisem může vypadat jako prázdná.

Paperback si tato nastavení pamatuje pro každý skener zvlášť.

### Použití ploché desky

Položte stránku lícem dolů na sklo a zvolte Skenovat. Paperback ji přečte, otevře jako dokument a oznámí, co získal, například „Stránka 1: 245 slov.“ Fokus se poté přesune na Skenovat následující stranu pod textem. Položte další stránku a stiskněte `Enter`, nebo stisknutím `Shift+Tab` si přečtěte, co už máte naskenováno.

Pokud stránka vypadá prázdně, je pravděpodobně otočená špatnou stranou nahoru. Otočte ji a zvolte Skenovat znovu, nebo zvolte Přeskočit, pokud ji chcete vynechat. Pokud má stránka velmi málo textu nebo text přesahuje okraj, pravděpodobně není položená rovně a Paperback i v takovém případě nabídne Skenovat znovu.

### Použití podavače dokumentů

Vložte stránky a zvolte Skenovat. Dokument se otevře, jakmile je přečtena první stránka, a můžete začít číst, zatímco se skenují ostatní. Nové stránky se přidávají na konec a nepřesouvají vás jinam. Když je podavač prázdný, Paperback oznámí, kolik stránek naskenoval a u kterých se vyskytly problémy. Chcete-li přidat další, vložte je, stisknutím `Tab` přejděte na Skenovat další pod textem a stiskněte `Enter`. Zastavit je na stejném místě, zatímco se stránky skenují.

Stránky, které byly vzhůru nohama nebo na šířku, se otočí správným směrem, a to jak z plochého skeneru, tak z podavače.

Když je zapnuto „Přeskakovat prázdné stránky“, stránka s inkoustem se vždy zachová, i když ji OCR nedokáže přečíst. Fotografie a ručně psaný text zůstanou zachovány. Bez této volby se prázdné stránky zachovají a Paperback vám oznámí, které to byly.

Sken nelze uložit ani zavřít, dokud není přečtena jeho poslední stránka.

### Přidání stránek později

Každý dokument, který jste naskenovali pomocí Paperback, má pod textem tlačítko Skenovat další, i když jste ho uložili a znovu otevřeli. Tímto způsobem můžete mít celou hromadu pošty v jednom dokumentu. Stránky přidané do uloženého skenu se ukládají, jakmile se naskenují.

Soubor > Skenovat další stránky dělá totéž odkudkoli v dokumentu. Nemá žádnou zkratku, dokud mu ji nepřiřadíte pomocí Nastavit klávesové zkratky na kartě Obecné v Nastavení.

### Uložení skenu

Soubor > Uložit sken jako, nebo Uložit pod textem, uloží archiv komiksu (`.cbz`) se stránkami, včetně jejich textu. Paperback ho otevře na libovolném počítači bez nutnosti znovu spouštět OCR a ostatní čtečky komiksů zobrazí stránky.

Můžete také uložit PDF nebo JPEG z každé stránky, abyste je mohli vytisknout nebo někomu poslat. Tyto soubory obsahují pouze obrázky a nikoli text, takže Paperback sken stále považuje za neuložený. Chcete-li získat pouze text, použijte Soubor > Exportovat.

Paperback se zeptá, než zavře sken, který jste neuložili. Pokud ukončíte program s otevřeným skenem nebo Paperback spadne, sken tam bude i při dalším spuštění.

## Braillské knihy

Paperback otevírá soubory BRF, PEF, eBraille a BES i braillské knihy z BARD a převádí je zpět na tisk. Fungují s hlasovým výstupem, funkcí Najít i se vším ostatním, stejně jako jakákoli jiná kniha.

Anglické soubory BRF neuvádějí, zda jsou v EBAE, nebo v UEB, proto to Paperback odvodí z textu. Pokud se u některé knihy spletne, vyberte správný kód v nabídce Zobrazit > Braillský kód. Pro ostatní jazyky vyberte kód v části „Braille code of BRF and PEF books“ na kartě Dokumenty v Nastavení. Knihy eBraille a BARD uvádějí, v jakém kódu jsou.

Japonské knihy se vracejí v podobě kany, protože braille kanji nezaznamenává.

Pokud čtete na braillském řádku, zapněte na kartě Dokumenty volbu „Keep braille books in braille, for reading on a braille display“. Potom dostanete braille tak, jak byl napsán.

## Změna vzhledu knih

Všechno to najdete na kartě Vzhled v Nastavení:

* Font s jeho velikostí a barvou. Vybrat font otevře systémové okno pro výběr fontu.
* Barva pozadí. Použít barvu papíru nastaví teplou téměř bílou, nebo teplou téměř černou, pokud je váš text světlý.
* Zalamování řádků, které můžete také zapnout a vypnout pomocí `Ctrl+Alt+W`.
* Omezit délku řádku omezí řádky zhruba na zvolený počet znaků, od 20 do 200. Vyžaduje zapnuté zalamování řádků. Čtečka obrazovky čte i tyto kratší řádky.
* Řádkování, mezery mezi odstavci a mezery mezi písmeny.
* Zarovnání textu.

`F11` (`Control+Cmd+F` v macOS) přepíná režim celé obrazovky.

## Změna způsobu čtení dokumentů

### PDF, které se čtou v nesprávném pořadí

PDF může ukládat text v libovolném pořadí a některé soubory vloží druhý sloupec doprostřed prvního. Otevřete Zobrazit > Rozložení stránek a vyzkoušejte tyto možnosti:

* Automaticky se řídí pořadím, které udává PDF, a spojuje jeho řádky do odstavců. Toto je výchozí nastavení.
* Podle sloupců toto pořadí ignoruje a sloupce určí podle toho, kde se text nachází na stránce.
* Podle sloupců, každý řádek zvlášť dělá totéž, ale řádky nespojuje. Hodí se pro poezii a kód.
* Každý řádek zvlášť, v pořadí dokumentu se řídí pořadím PDF a řádky nespojuje.

Paperback si vaši volbu pro daný dokument pamatuje. Chcete-li ji změnit pro všechny dokumenty, použijte kartu Dokumenty v Nastavení. Soubory XPS fungují stejným způsobem.

Paperback také odstraňuje záhlaví a zápatí, která se opakují na každé stránce. Pokud tím zmizí něco, co jste chtěli zachovat, vypněte na kartě Dokumenty možnost „Odstranit opakovaná záhlaví a zápatí stránek“.

### Textové soubory plné nesprávných znaků

Starý textový soubor nemusí uvádět, jaké kódování znaků používá, a Paperback občas odhadne špatně. Správné kódování vyberte v nabídce Zobrazit > Znovu otevřít s kódováním a Paperback si ho pro daný soubor zapamatuje. Funguje to pro prostý text, HTML, Markdown a reStructuredText.

### Prázdné řádky v textových souborech

Pokud soubor TXT nebo RTF obsahuje několik prázdných řádků za sebou, Paperback zobrazí jen jeden. Chcete-li prázdné řádky odstranit úplně, zapněte na záložce Dokumenty volbu „Odstranit prázdné řádky z dokumentů TXT a RTF“. U knih, jejichž řádky jsou zalomeny na pevnou šířku, například u knih z Project Gutenberg, volbu ponechte vypnutou, protože odstavec tam končí právě prázdným řádkem.

### Matematika

Volba „Zobrazit matematiku jako“ na kartě Dokumenty v Nastavení určuje, jak se vzorce zapisují v textu: AsciiMath (`x^2 + 1/2`), prostými slovy, Nemethovou braillovou soustavou nebo Unified English Braille. Čtení nahlas je vždy vyslovuje slovy. Klávesa `Enter` na vzorci jej otevře pro vlastní matematické příkazy vašeho odečítače obrazovky.

Paperback čte text mezi znaky dolaru v Markdownu jako matematiku. Pokud ve svých souborech používáte znaky dolaru pro ceny, vypněte to na stejné kartě.

### Odkazy, obrázky a tabulky

Tyto volby najdete také na kartě Dokumenty:

* „Označovat odkazy v textu“ způsobuje, že čtečka obrazovky řekne „odkaz“. Ve Windows a macOS je tato volba ve výchozím stavu zapnutá.
* „Skrýt obrázky a ilustrace“ odstraní z textu obrázky a jejich popisy. Skenované stránky a komiksy si své obrázky ponechají.
* „Vykreslovat tabulky přímo v textu“ vloží text tabulky přímo do dokumentu. Když tuto volbu vypnete, místo toho se zobrazí odkaz na každou tabulku.

### Knihy s více verzemi

Některé knihy ve formátu EPUB obsahují více verzí téhož textu, například originál a překlad. `F8` přejde na další verzi a `Shift+F8` na předchozí. Zůstanete na místě, kde jste četli, a Paperback oznámí, o kterou verzi jde.

`Ctrl+F8` (`Cmd+F8` v systému macOS) zobrazí seznam verzí. Zrušte zde zaškrtnutí některé z nich a `F8` ji v této knize přeskočí.

Paperback otevře knihu ve verzi označené pro váš jazyk, jinak v první verzi. Jakmile si verzi vyberete, bude knihu otevírat vždy v ní.

### Soubory, které se mění, a soubory z webu

Pokud se soubor změní, zatímco je otevřený, Paperback jej znovu načte a zachová vaši pozici. Tuto funkci můžete vypnout na kartě Obecné v Nastavení a stisknutím `F5` soubor znovu načtete sami.

`Ctrl+L` (`Cmd+Option+O` v systému macOS) otevře dokument z webového odkazu. `F5` jej stáhne znovu. Při spuštění Paperback znovu stáhne ty dokumenty, které jste měli otevřené, pokud měly 2 MB nebo méně.

### Původní dokument

`Ctrl+Shift+V` otevře to, co právě čtete, ve Webovém zobrazení, tedy v malém okně prohlížeče. `Escape` ho zavře. `Ctrl+U` otevře zdroj dokumentu na nové kartě.

## Export

`Ctrl+E` exportuje dokument jako prostý text. Soubor > Exportovat nabízí také HTML a Markdown, které zachovají nadpisy, odkazy a seznamy. Nástroje > Exportovat výběr exportuje pouze text, který jste vybrali, v kterémkoli ze tří formátů.

Chcete-li převést větší počet souborů najednou, použijte [pb](#pb-the-command-line-tool).

## Scribe for Documents

Scribe for Documents je online služba společnosti Pneuma Solutions pro zpřístupňování dokumentů. Čte naskenované stránky a popisuje obrázky. Potřebujete účet a každá převedená stránka spotřebuje jednu z vašich stránek ve službě Scribe. Paperback s ní spolupracuje ve Windows a macOS.

### Přihlašování

Na kartě Scribe v části Nastavení zvolte Přihlásit se, přihlaste se v prohlížeči a vraťte se do Paperbacku. Karta poté zobrazí, kolik stránek vám zbývá, a obsahuje nastavení vašeho účtu pro nové převody, například jazyk, hlas a brailleovu tabulku. Toto nastavení se sdílí s webem Scribe.

### Převod dokumentu

Služby > Scribe > Převést dokument převede otevřený dokument nebo jiný, který si vyberete. Paperback vám před zahájením sdělí, kolik stránek se spotřebuje. Pokud jich nemáte dostatek, Scribe převede bezplatný náhled prvních několika stránek.

Číst můžete začít už během převodu zbytku. U PDF se ve stavovém řádku zobrazuje, kolik je hotovo.

### Vaše dokumenty Scribe

Služby > Scribe > Moje dokumenty zobrazuje vše, co je ve vašem účtu. Dokument můžete otevřít, přesunout do koše nebo ho uložit jako EPUB, Word, PDF, HTML, braille, DAISY, MP3 či MOBI. Vytvoření souboru může chvíli trvat. Pokud akci zrušíte, Scribe na dokumentu dál pracuje a když znovu zvolíte Uložit jako, naváže na již hotovou práci.

Převedený dokument zůstává ve vašem účtu Scribe a Paperback si jeho kopii neuchovává. Pokud si chcete zachovat své místo v dokumentu a záložky, uložte ho jako soubor. Dokumenty v koši Scribe po 7 dnech trvale smaže.

## iPhone, iPad a Android

Paperback je dostupný v App Store pro iPhone a iPad (iOS 17 a novější) a v Google Play pro Android (7 a novější). Otevírá stejné formáty jako na počítači.

### Otevření knihy

Klepněte na Otevřít knihu, nebo otevřete soubor z jiné aplikace a vyberte Paperback. Pokud nemáte po ruce žádnou knihu, Vyzkoušet ukázkovou knihu otevře ilustrovanou knihu *Alenka v říši divů*.

Dlouze stiskněte Otevřít knihu, nebo použijte její akce pro odečítač obrazovky, a importujte či exportujte soubory `.paperback`. Na iOS je tam také Nedávné dokumenty a Android má příkaz pro otevření webového odkazu.

Android má také vlastní prohlížeč souborů, který můžete zapnout v Nastavení. Vyžaduje oprávnění Přístup ke všem souborům a velké soubory otevírá bez jejich předchozího kopírování.

### Poslech a čtení

Přepínač pod kartami nabízí dvě možnosti. V režimu Číst čtete text pomocí odečítače obrazovky nebo zrakem. V režimu Poslech vám Paperback text čte a pokračuje na pozadí i při zamknuté obrazovce. Audioknihy přehrávají ve volbě Poslech vlastní nahrávku.

Poslech zobrazuje kapitolu, ve které se nacházíte, a posuvník Průběh knihy, který se posouvá knihou po jednom procentu. V systému Android volba Show Chapter Progress navíc ukazuje, jak daleko jste v rámci kapitoly.

### Čtecí panel

Panel ve spodní části obrazovky obsahuje:

* Jednotku, po které se pohybujete, například odstavec, nadpis nebo stránku. Přejetím nahoru nebo dolů po ní ji změníte.
* Předchozí, přehrát a další.
* Rychlost řeči. Přejetím nahoru nebo dolů ji změníte.

Pohybovat se můžete také přejetím nahoru nebo dolů po tlačítku přehrávání. Pokud to děláte pořád, zapněte v Nastavení možnost „Hide previous and next buttons“. Možnost „Swipe up moves forward“ mění směr přejetí.

### Záložky a poznámky

Tlačítko záložky nahoře přidá záložku k vašemu odstavci, nebo záložku, kterou odstavec má, odstraní. V audioknize bez textu si zapamatuje přesný čas. Dlouhým stisknutím tlačítka, nebo pomocí jeho akcí čtečky obrazovky, napíšete poznámku nebo otevřete seznam záložek.

V režimu Čtení má každý odstavec akce čtečky obrazovky pro svou záložku a poznámku. V iOS obsahuje rotor VoiceOveru také Záložky. V režimu Poslech se poznámka k odstavci zobrazuje pod ním a klepnutím na ni ji upravíte.

Přejetím po záložce v seznamu v iOS, nebo jejím dlouhým stisknutím v Androidu, upravíte její poznámku nebo ji smažete. Stejné věci zvládnou i akce čtečky obrazovky.

Jakmile kniha obsahuje záložky, můžete se mezi nimi pohybovat na liště čtení.

### Verze knihy

Můžete přepínat mezi verzemi knihy, která jich má více. Zůstanete na místě, které jste četli.

* Chcete-li vybírat ze seznamu, zvolte v nabídce Další možnosti položku Verze. Klepnutím na Upravit tam verzi vypnete. Švihnutí a přejetí ji pak v této knize přeskočí, ale stále ji můžete vybrat ze seznamu.
* V režimu Poslech je verze těsně nad posuvníkem Průběh knihy. Přejetím nahoru nebo dolů po ní ji změníte, nebo dvojitým klepnutím otevřete seznam.
* V režimu Číst v systému iOS švihněte třemi prsty doleva pro další verzi a doprava pro předchozí. VoiceOver oznámí, o kterou verzi jde.

### Další možnosti

Tato nabídka obsahuje všechno ostatní:

* Obsah se otevře u kapitoly, kterou právě čtete.
* Verze zobrazí seznam verzí knihy, která jich má více.
* Seznam prvků zobrazí nadpisy nebo odkazy dokumentu.
* Najít funguje stejně jako v počítači. Po vyhledávání v části Poslech se také můžete pohybovat po shodách na liště čtení. Paperback se po přečtení shody zastaví, pokud v části Nastavení nevypnete možnost „Stop reading after search matches“.
* Přejít na přeskočí na řádek, stránku nebo procento.
* Nedávné dokumenty zobrazí vše, co jste otevřeli. Pokud jste soubor přesunuli, najdete ho znovu pomocí tlačítka Dohledat.
* Informace o dokumentu obsahují název, autora, váš postup a počty slov.
* Exportovat uloží dokument jako prostý text, HTML nebo Markdown.
* Časovač spánku zastaví čtení po zvolené době. Když ho otevřete znovu, uvidíte, kolik času zbývá, nebo ho můžete zrušit.
* Řeč pro tuto knihu, v systému iOS, přiřadí této knize vlastní hlas, rychlost nebo výšku hlasu.
* Znovu otevřít s kódováním, v systému Android, opraví textové soubory se špatnými znaky.

Chcete-li v systému iOS zavřít všechny dokumenty, dlouze stiskněte libovolný panel. V systému Android je Zavřít všechny v této nabídce.

### Nastavení v telefonech

Hlasy, rychlost řeči, výška hlasu, pauza mezi odstavci a slovník výslovnosti se nacházejí v části převod textu na řeč. Android tam nabízí i výběr řečového modulu.

Část Čitelnost obsahuje velikost textu, mezery, zarovnání, patkové písmo, text s vysokým kontrastem a Papírovou stránku, tedy teplé pozadí, které je zpočátku zapnuté. V systému iOS lze navíc nastavit světlý nebo tmavý vzhled.

Můžete také změnit rozvržení stránek u souborů PDF, způsob zápisu matematiky a to, zda se mají skrýt obrázky. Fungují stejně jako [v počítači](#changing-how-documents-are-read).

### Klávesnice a sluchátka s mikrofonem

Pokud připojíte klávesnici, písmena pro pohyb v dokumentu a zkratky pro záložky, Najít, Přejít na, obsah a časovač spánku jsou stejné jako na počítači. Na iOS místo `Cmd` používejte `Ctrl`. `Space` spouští přehrávání a pozastavuje ho. `F8` a `Shift+F8` přejdou na další a předchozí verzi knihy a v systému Android `Ctrl+F8` zobrazí seznam verzí. Na iOS fungují jednotlivá písmena jen tehdy, když je vypnutá jednopísmenná Rychlá navigace VoiceOveru.

Na Androidu stiskněte tlačítko na sluchátkách jednou pro přehrání nebo pozastavení, dvakrát pro přechod vpřed a třikrát pro přechod zpět.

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

## Klávesové zkratky

Všechny je můžete změnit pomocí Nastavit klávesové zkratky na kartě Obecné v Nastavení. Na Macu používejte místo `Cmd` klávesu `Ctrl`, pokud není uvedena jiná klávesa.

Interpunkce je pojmenována podle kláves na americké klávesnici. Na jiném rozložení stiskněte klávesu na stejném místě. Například na maďarské klávesnici funguje klávesa s popiskem `é` jako `;`.

Jedna zkratka funguje z libovolného programu ve Windows a Linuxu: `Ctrl+Alt+P` zobrazí nebo skryje Paperback. Můžete ji změnit na kartě Celosystémové v části Nastavit klávesové zkratky.

### Soubor

* `Ctrl+O`: Otevře dokument.
* `Ctrl+L` (`Cmd+Option+O` na macOS): Otevře dokument z webového odkazu.
* `Ctrl+F4` (`Cmd+W` na macOS): Zavře dokument.
* `Ctrl+Shift+F4` (`Cmd+Shift+W` na macOS): Zavře všechny dokumenty.
* `Ctrl+Shift+T`: Znovu otevře poslední zavřený dokument.
* `Ctrl+R`: Zobrazí seznam všech dokumentů, které jste otevřeli.
* `Ctrl+Shift+C`: Zobrazí soubor ve složce.
* `Ctrl+E`: Exportuje do prostého textu.
* `Ctrl+Shift+E`: Exportuje záložky, poznámky a pozici čtení do souboru `.paperback`.
* `Ctrl+Shift+I`: Importuje soubor `.paperback`.
* `Ctrl+Alt+E`: Exportuje záložky a poznámky jako text nebo HTML.
* `Ctrl+Q`: Ukončit.

Skenovat dokument, Uložit sken jako a export do HTML a Markdownu nemají žádné zkratky, dokud jim nějaké nepřiřadíte.

### Úpravy

* `Ctrl+F`: Najít.
* `F3` (`Cmd+G` na macOS): Najít následující.
* `Shift+F3` (`Cmd+Shift+G` na macOS): Najít Předchozí.
* `F6`: Rozšířit výběr: slovo, věta, řádek, odstavec, stránka, poté celý dokument. macOS a Linux řádek přeskakují.
* `Shift+F6`: Zmenšit výběr.
* `Ctrl+F6`: Přečíst vybraný text.
* `Alt+F9` (`Cmd+F9` na macOS): Označit začátek výběru.
* `Alt+F10` (`Cmd+F10` na macOS): Zkopírovat od značky ke kurzoru.
* `Alt+Shift+F9` (`Cmd+Shift+F9` na macOS): Přejít zpět na značku.

### Zobrazení

* `F5`: Znovu načte dokument.
* `F8` / `Shift+F8`: Další nebo předchozí verze knihy, která jich obsahuje více.
* `Ctrl+F8` (`Cmd+F8` v macOS): Zobrazí seznam verzí knihy.
* `Ctrl+Alt+W`: Zapne nebo vypne zalamování řádků.
* `F11` (`Control+Cmd+F` v macOS): Celá obrazovka.
* `Ctrl+Shift+V`: Otevřít ve webovém zobrazení.
* `Ctrl+U`: Zobrazí zdrojový kód.

### Přejít

Přidáním klávesy `Shift` k písmenům a číslicím přejdete na předchozí položku.

* `Ctrl+T`: Obsah.
* `F7`: Seznam prvků.
* `Ctrl+G` (`Cmd+L` na macOS): Přejít na řádek.
* `Ctrl+Shift+G` (`Cmd+Shift+L` na macOS): Přejít na procento.
* `Ctrl+P`: Přejít na stránku.
* `=`: Oznámí, jak daleko v dokumentu jste, a stránku nebo čas.
* `Alt+Left` (`Cmd+[` na macOS): Zpět.
* `Alt+Right` (`Cmd+]` na macOS): Vpřed.
* `[` a `]`: Předchozí a další oddíl.
* `H`: Další nadpis.
* `1` až `6`: Další nadpis dané úrovně.
* `P`: Další stránka.
* `K`: Další odkaz.
* `L`: Další seznam.
* `I`: Další položka seznamu.
* `T`: Další tabulka.
* `G`: Další obrázek.
* `F`: Další obrázek s popiskem.
* `M`: Další vzorec.
* `S`: Další oddělovač.
* `,`: Přejde za konec seznamu nebo tabulky. `Shift+,` přejde na jeho začátek.

### Záložky

* `Ctrl+Shift+B`: Přidá nebo odebere záložku.
* `Ctrl+Shift+N`: Přidá nebo upraví poznámku.
* `Ctrl+Shift+W` (`Control+Shift+W` v macOS): Přečte poznámku v samostatném okně.
* `B` a `Shift+B`: Další a předchozí záložka.
* `N` a `Shift+N`: Další a předchozí poznámka.
* `Ctrl+B`: Zobrazí seznam záložek a poznámek.
* `Ctrl+Alt+B`: Zobrazí seznam pouze záložek.
* `Ctrl+Alt+M`: Zobrazí seznam pouze poznámek.
* `/`: Nastaví dočasnou záložku.
* `\`: Přejde na dočasnou záložku.

### Zvuk

* `Ctrl+Space` (`Control+Space` na macOS): Přehrát nebo pozastavit.
* `'` a `;`: Přeskočit vpřed a zpět.
* `Shift+'` a `Shift+;`: Přeskočit při každém stisku o více nebo méně.
* `Ctrl+Shift+.` a `Ctrl+Shift+,`: Rychleji a pomaleji.
* `Ctrl+'` a `Ctrl+;`: Hlasitěji a tišeji.
* `Ctrl+J`: Přejít na určitý čas v audioknize.
* `Shift+=`: Oznámí, jak daleko v kapitole jste a kolik jí zbývá.

### Nástroje a nápověda

* `Ctrl+W` (`Control+W` na macOS): Počet slov a doba čtení, pro výběr, pokud nějaký existuje.
* `Ctrl+I`: Informace o dokumentu.
* `Ctrl+Shift+O`: Dávkové OCR.
* `Ctrl+Shift+R`: Rozpoznat aktuální stránku pomocí OCR.
* `Ctrl+Shift+S`: Nastavit nebo zrušit časovač spánku.
* `Ctrl+,`: Nastavení.
* `F1`: Otevřít tuto příručku v prohlížeči.
* `Shift+F1`: Otevřít tuto příručku v Paperbacku.
* `Ctrl+Shift+U`: Zkontroluje dostupnost aktualizací.
* `Ctrl+D`: Přispět.
* `Ctrl+F1`: O Paperbacku.

### Panely a dokument

* `Ctrl+Tab` a `Ctrl+Shift+Tab`: Další a předchozí dokument.
* `Ctrl+1` až `Ctrl+9`: Přejde na jeden z prvních devíti dokumentů.
* `Delete` na řádku s panely: Zavře daný dokument.
* `Enter` nebo `Space`: Otevře odkaz, tabulku nebo vzorec.
* `Enter` na naskenované stránce nebo na obrázku: Přečte jejich text pomocí OCR.
* `Shift+F10`: Otevře kontextovou nabídku.

## Nastavení

Stisknutím `Ctrl+,` otevřete Nastavení. V systému macOS se změny projeví okamžitě, jakmile je provedete. Všude jinde se použijí až po stisknutí tlačítka OK.

### Obecné

* „Obnovit dříve otevřené dokumenty při spuštění" je ze začátku zapnuto.
* „Automaticky znovu načítat změněné dokumenty" je ze začátku zapnuto.
* „Počet nedávných dokumentů k zobrazení" určuje, kolik jich je v nabídce Nedávné dokumenty. Položka Zobrazit všechny v této nabídce vždy obsahuje všechny.
* „Spouštět v maximalizovaném okně" otevře okno Paperback v plné velikosti.
* „Minimalizovat do systémové lišty" je určeno pro Windows.
* „Při spuštění zkontrolovat dostupnost aktualizací" a také jak dlouho počkat, než se program zeptá znovu, pokud odmítnete.
* „Jazyk" je jazyk, ve kterém je samotný Paperback.
* Nastavit klávesové zkratky.

### Čtení

* „Show compact Go menu“ umístí příkazy pro nadpisy, odkazy a podobně do podnabídek. Pokud ji vypnete, budou všechny v jedné dlouhé nabídce.
* „Cyklická rychlá navigace“ začne znovu od opačného konce, když už nejsou žádné další nadpisy, odkazy a podobně.
* „Move to start of line“ umístí kurzor na začátek každého řádku, na který se přesunete šipkami. Je určeno pro Windows.
* „Zvýraznit nalezený text“ vybere to, co funkce Najít najde.
* „Expand selection from original cursor position“ způsobí, že každé stisknutí `F6` začne od místa, kde byl kurzor, a ne od toho, co je již vybráno.
* „Reading speed (words per minute)“ slouží k výpočtu doby čtení v dialogu Počet slov.

### Zvuk

Kapitola [Poslech](#listening) popisuje hlasy a slovník řeči.

* „Zvuky záložek a poznámek“ určuje, kdy se přehrají.
* „Sync caret to audio playback“ posouvá kurzor společně s předčítáním.
* „Interval přetáčení“ určuje, o kolik přeskočí `'` a `;` v audioknihách.
* „Seeking past the end of a chapter continues into the next“.

### Vzhled a dokumenty

Viz [Změna vzhledu knih](#changing-how-books-look), [Změna způsobu čtení dokumentů](#changing-how-documents-are-read) a [Brailleovy knihy](#braille-books).

### Scribe

Viz [Scribe pro dokumenty](#scribe-for-documents). Tato karta je dostupná ve Windows a macOS.

### Pokročilé

* „Kanál aktualizací“ může být Stabilní nebo Vývojový. Vývojový kanál vám dodá každou změnu hned, jakmile ji udělám, včetně chyb.
* „Úroveň logování“ určuje, kolik informací Paperback zapisuje do protokolu. Nechte ji na hodnotě Debug, protože právě to mi pomáhá opravit problém, který nahlásíte.

## pb, nástroj příkazové řádky

`pb` převede jakýkoli dokument, který Paperback dokáže otevřít, na prostý text, HTML nebo Markdown. Je součástí Paperbacku. Ve Windows ho instalační program může přidat do vaší proměnné `PATH`. V Linuxu to udělá dialog nastavení.

Takto zobrazíte knihu jako text:

```
pb book.epub
```

Takto převedete všechny soubory PDF ve složce na Markdown a výsledky uložíte do složky s názvem `out`:

```
pb *.pdf --format markdown --output-dir out
```

Toto jsou volby, které budete nejspíš potřebovat nejčastěji. Další najdete v `pb --help`:

* `-f` nebo `--format`: `text`, `html` nebo `markdown`.
* `-o` nebo `--output`: Soubor, do kterého se má zapsat, pro jeden dokument.
* `--output-dir`: Složka, do které se má zapisovat, pro více dokumentů.
* `--force`: Nahradí soubory, které již existují.
* `--files-from`: Převede dokumenty uvedené v souboru.
* `--pages`, `--lines` nebo `--percent`: Převede jen část, například `--pages 5-10,55`.
* `--ocr-image-pages`: Přečte naskenované stránky pomocí OCR.
* `--layout`: Jak číst stránky PDF: `automatic`, `columns`, `lines` nebo `drawn-lines`.
* `--metadata`: Zobrazí název, autora a podobně.
* `--password`: Heslo dokumentu.
* `--no-prompt`: Nikdy se nezastavovat s dotazem na heslo. Je to určeno pro skripty.
* `--list-formats`: Vypíše všechny formáty, které `pb` umí číst.

Můžete zadat i webové odkazy. Odkaz, který obsahuje `?` nebo `&`, dejte do uvozovek.

## Když se něco pokazí

### Nahlášení problému

V nabídce Nápověda vyberte Nahlásit problém a popište, co jste dělali, když k problému došlo. Paperback odešle svůj protokol, pokud nezrušíte zaškrtnutí možnosti „Přiložit protokol“, a tlačítko Náhled vám ukáže všechno, co se odešle. Pokud chcete dostat odpověď, doplňte svou e-mailovou adresu. Když Paperback spadne, nabídne vám při dalším spuštění, že problém nahlásí.

Můžete mi také napsat přes [stránku podpory](https://paperback.dev/support). Pokud je problém v konkrétní knize, pošlete mi ji, pokud je to možné.

### JAWS a braillské řádky

Pokud používáte JAWS s braillským řádkem, můžete zjistit, že se dlouhé odstavce při posunu dopředu ořezávají. Týká se to i příkazu, který čte aktuální odstavec. Jde o chybu v tom, jak JAWS pracuje s textovým ovládacím prvkem RICHEDIT50W, nikoli o chybu v samotné aplikaci Paperback. Oprava se navíc objevila až po poměrně dlouhé době, vzhledem k tomu, jak nadšeně společnost Vispero reaguje na problémy se softwarem s otevřeným zdrojovým kódem.

Řešení přišlo z diskusní skupiny JAWS po měsících čekání. Upravte soubor `paperback.jcf` a nastavte volbu „Braille Presentation and Panning“ na „Always use DOM if available“. Zapněte také volbu „Pan Text by Paragraph“, jinak váš řádek zůstane stále na stejném odstavci.

### JAWS nehlásí zprávy aplikace Paperback

Pokud JAWS neřekne nic, když v dokumentu bez nadpisů stisknete `H`, stiskněte při otevřeném Paperbacku `Insert+6`, čímž se dostanete do Settings Center. Vyhledejte „notification“ a zaškrtněte „Enable accessible notification events“. Toto nastavení se změní pouze pro Paperback.

### Soubor se nepodaří otevřít

* Pokud Paperback nepozná, o jaký typ souboru jde, zeptá se, jak jej chcete otevřít.
* Pokud je dokument chráněn heslem, Paperback si o něj řekne.
* Paperback nedokáže otevřít knihy s DRM, mezi které patří většina knih pro Kindle.

### Aktualizace

Paperback kontroluje aktualizace při spuštění. Pokud některou odmítnete, počká 12 hodin, než se znovu zeptá. Toto chování můžete změnit nebo úplně vypnout na kartě Obecné v Nastavení. Příkaz Nápověda > Vyhledat aktualizace vždy aktualizace zkontroluje.

## Podporované jazyky

Paperback je dostupný v angličtině a v níže uvedených jazycích. Pokud chcete přidat svůj jazyk nebo některý z nich vylepšit, přečtěte si [průvodce překladem](https://paperback.dev/translations).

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
