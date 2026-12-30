# Paperback - wersja 1.3

## Wprowadzenie

Paperback to czytnik e-booków, dokumentów i audiobooków. Książki EPUB, pliki PDF, dokumenty Worda i inne pliki można otwierać jednocześnie na osobnych kartach. Do poruszania się po nich, wyszukiwania i dodawania zakładek służą te same polecenia. Paperback może też czytać dokumenty na głos.

Z Paperbacka można w pełni korzystać za pomocą czytnika ekranu. Program nie jest jednak przeznaczony wyłącznie dla osób niewidomych: można dostosować krój i rozmiar pisma, kolory oraz odstępy do własnych potrzeb.

## Wymagania systemowe

Paperback działa w systemie Windows 10 lub nowszym, w macOS 15 lub nowszym (na komputerach z procesorami Intel i Apple Silicon) oraz w większości dystrybucji Linuksa. Na iPhonie i iPadzie wymaga wersji 17 lub nowszej systemu iOS lub iPadOS, a na urządzeniach z Androidem wersji 7 lub nowszej. Aplikacje mobilne są dostępne w App Store i Google Play.

## Funkcje

* Nie trzeba instalować dodatkowego oprogramowania, żeby zacząć czytać.
* Nawet na starszym komputerze duże książki otwierają się w mgnieniu oka.
* Można otworzyć dowolną liczbę dokumentów na osobnych kartach.
* Zapisuje dokładną pozycję czytania w każdym otwieranym dokumencie.
* Opcjonalnie zapamiętuje dokumenty otwarte przy zamknięciu programu i przywraca je przy następnym uruchomieniu.
* Zawiera funkcje nawigacji podobne do tych znanych z trybu przeglądania stron internetowych w wielu czytnikach ekranu, aby szybko i łatwo poruszać się po dokumentach.
* Zawiera rozbudowany dialog Znajdź, między innymi z historią i obsługą wyrażeń regularnych.
* Może działać w pełni przenośnie albo zostać zainstalowany z automatycznym skojarzeniem typów plików.
* Otwiera ponad dwadzieścia formatów wymienionych w rozdziale „Aktualnie obsługiwane typy plików”.
* Układa książkę z myślą o czytaniu wzrokiem: obrazy pozostają na swoich miejscach, wokół nagłówków są odstępy, a tło może mieć kolor papieru. W Ustawieniach, w karcie Wygląd, możesz ograniczyć długość wiersza i podać przybliżoną liczbę znaków. Czytnik ekranu czyta wtedy tekst wierszami o tej długości.
* Czyta dokumenty na głos wybranym głosem i w wybranym tempie.
* Odtwarza audiobooki z regulacją szybkości i zakładkami zapamiętującymi dokładną pozycję w nagraniu.
* Odczytuje zeskanowane strony PDF za pomocą OCR wbudowanego w Windows i macOS albo programu Tesseract w systemie Linux.
* Pozwala dodawać zakładki i notatki, aby zaznaczać miejsca i do nich wracać.
* Umożliwia zmianę każdego skrótu klawiszowego.
* Otwiera dokumenty bezpośrednio z odnośników HTTP i HTTPS. Pobiera je ponownie przy ponownym otwarciu lub po naciśnięciu `F5`, zachowując pozycję czytania i zakładki. Przy przywracaniu wcześniej otwartych dokumentów ponownie pobiera z odnośników te dokumenty, które przy ostatnim pobraniu miały nie więcej niż 2 MB.
* Zawiera `pb`, narzędzie wiersza poleceń, które przekształca dowolny obsługiwany dokument na HTML, Markdown lub zwykły tekst. Przyjmuje wiele dokumentów naraz i samodzielnie rozwija wzorce nazw plików, takie jak `*.pdf`, dzięki czemu to samo polecenie działa także w systemie Windows. Może zapisać w folderze osobny plik dla każdego dokumentu, przekształcając kilka dokumentów równolegle (opcja `--jobs` określa ich liczbę). Opcja `--files-from` pozwala też wczytać listę dokumentów z pliku lub ze standardowego wejścia. Można również przekształcać dokumenty bezpośrednio z odnośników HTTP i HTTPS.
* Skanuje papierowe dokumenty z szyby skanera lub podajnika, odczytuje komunikaty o kolejnych etapach i rozpoznaje tekst za pomocą OCR.
* W systemach Windows i macOS konwertuje dokumenty za pomocą usługi Scribe for Documents firmy Pneuma Solutions. Można zacząć czytać, zanim dotrą wszystkie strony.

## Zgodność z czytnikami ekranu

Paperback dobrze współpracuje ze wszystkimi głównymi czytnikami ekranu. Istnieją jednak dwa znane problemy dotyczące użytkowników JAWS.

### JAWS i linijki brajlowskie

Jeśli używasz JAWS z linijką brajlowską, możesz zauważyć, że długie akapity są ucinane przy przesuwaniu w przód klawiszami nawigacji linijki. Dotyczy to również polecenia odczytu bieżącego akapitu. To błąd w obsłudze kontrolki tekstowej RICHEDIT50W po stronie JAWS, a nie w samym Paperbacku. Na rozwiązanie trzeba było długo czekać, przy znanej opieszałości firmy Vispero w odpowiadaniu na zgłoszenia dotyczące otwartego oprogramowania.

Obejście, które po miesiącach oczekiwania wyszło w końcu na grupie dyskusyjnej JAWS, polega na edycji pliku `paperback.jcf` i ustawieniu opcji „Braille Presentation and Panning” na „Always use DOM if available”. Warto też włączyć „Pan Text by Paragraph”, bo inaczej linijka pozostanie na aktywnym akapicie, zamiast przesuwać się dalej. Przy obu ustawieniach przesuwanie linijki powinno działać poprawnie.

Nazwy tych opcji podano po angielsku, bo w takiej postaci występują w pliku konfiguracyjnym. Polska wersja JAWS ma odpowiadające im etykiety przetłumaczone, więc w okienku ustawień będą brzmiały inaczej.

### JAWS i komunikaty Paperbacka

Paperback przekazuje komunikaty takie jak „Brak stron.” czy „Ten dokument nie zawiera dźwięku.” jako powiadomienia dostępności. Dzięki temu czytnik ekranu może je wypowiedzieć, przerywając to, co właśnie czyta. JAWS reaguje na te powiadomienia tylko wtedy, gdy dla danej aplikacji włączona jest opcja „Enable accessible notification events”. Na niektórych komputerach jest ona wyłączona.

Jeśli JAWS milczy po naciśnięciu klawisza, który powinien wywołać komunikat, przejdź do okna Paperbacka i otwórz Centrum ustawień (`Insert+6`). W angielskiej wersji JAWS wyszukaj „notification” i zaznacz „Enable accessible notification events”. W polskiej wersji JAWS ta opcja nosi nazwę „Włącz ogłaszanie pojawiania się dostępnych powiadomień”; szukaj słowa „powiadomień” i włącz tę opcję. Ustawienie zostanie zapisane w pliku `paperback.jcf`, więc będzie dotyczyć tylko Paperbacka.

## Aktualnie obsługiwane typy plików

Paperback obsługuje następujące formaty i rozszerzenia:

* Pliki audio (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`). Jeśli plik FLAC, Ogg lub Opus zawiera podział na rozdziały, Paperback go zachowuje.
* Książki brajlowskie BARD z National Library Service, których wszystkie tomy są odczytywane jako jedna książka, przekształcane z brajla na tekst z użyciem kodu brajlowskiego wskazanego w pakiecie (archiwum `.zip` pobrane z BARD lub plik `.bopf` po jego rozpakowaniu)
* Pliki BRF (Braille Ready Files), pliki `.brl` z programów Duxbury i MicroBraille oraz książki PEF (Portable Embosser Format), przekształcane z brajla na zwykły tekst przy użyciu wybranej tablicy brajlowskiej (`.brf`, `.pef`). Jeśli w Ustawieniach wybrano EBAE lub UEB, Paperback może rozpoznać w książce drugi z tych standardów i użyć go zamiast wybranego. Plik nie podaje tej informacji. Aby ręcznie ustawić standard dla jednej książki, w menu Widok wybierz Zapis brajlowski.
* Pliki japońskiego brajla z programu BES i innych edytorów zapisujących w tym formacie (`.bes`, `.bet`). Translator japońskiego brajla [MOMO](https://github.com/ji6czd/momo) przekształca je na zapis w kanie. Znaków kanji nie da się odtworzyć, bo zapis brajlowski zachowuje tylko ich wymowę. Wiersze oznaczone przez osobę przygotowującą zapis brajlowski jako nagłówki są też nagłówkami w Paperbacku i tworzą spis treści.
* Archiwa komiksów (`.cbz`, `.cbr`)
* Pliki pomocy CHM (`.chm`)
* Książki DAISY (`.opf`, `.zip`)
* Książki eBraille, odczytywane jako zwykły tekst, jeśli go zawierają, a w przeciwnym razie przekształcane z brajla na tekst z użyciem wskazanego w nich kodu brajlowskiego (`.ebrl` lub plik `.opf` książki niespakowanej do archiwum ZIP)
* Książki EPUB (`.epub` lub plik `.opf` książki niespakowanej do archiwum ZIP)
* E-booki FB2 (`.fb2`)
* Podręczniki GNU Info (`.info`, niespakowane lub spakowane gzipem; podręczniki podzielone na części można otworzyć z dowolnej z nich)
* Dokumenty HTML (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Książki Kurzweil 1000 (`.kes`), wraz z odnośnikami i notatkami tekstowymi. Zakładki z książki tworzą jej spis treści.
* Dokumenty Markdown (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Dokumenty Microsoft Word (`.docx`, `.docm`, `.doc`)
* Strony podręcznika systemowego, zarówno `man`, jak i `mdoc` z BSD (`.1` do `.9`, `.man`, `.roff` oraz każdy z nich spakowany gzipem)
* Audiobooki M4B (`.m4b`)
* Książki MOBI/Kindle (`.mobi`, `.azw`, `.azw3`)
* Audiobooki MP3 (`.mp3`)
* Prezentacje OpenDocument (`.odp`, `.fodp`)
* Pliki tekstowe OpenDocument (`.odt`, `.fodt`)
* Pliki pomocy i książki systemu OS/2 wraz z ilustracjami (`.inf`, `.hlp`)
* Dokumenty PDF (`.pdf`)
* Pliki pomocy Qt, czyli dokumentacja odczytywana przez Qt Assistant i Qt Creator, na przykład dokumentacja Qt i CMake (`.qch`)
* Książki QRead, czyli kopie książek zapisane przez QRead (`.qrd`)
* Prezentacje PowerPoint (`.pptx`, `.pptm`, `.ppt`)
* Archiwa RAR z książkami, otwierane tak samo jak archiwa ZIP; jeśli archiwum zawiera kilka książek, można wybrać jedną z listy (`.rar`)
* Dokumenty reStructuredText (`.rst`, `.rest`)
* Dokumenty RTF (`.rtf`)
* Dokumenty Windows Write (`.wri`)
* Pliki WinHelp (`.hlp`)
* Dokumenty XPS i OpenXPS (`.xps`, `.oxps`)
* Pliki zwykłego tekstu i dzienników (`.txt`, `.log`)

## Skanowanie dokumentów

Polecenie **Plik > Skanuj dokument...** skanuje papierowy dokument i otwiera go do czytania, przeszukiwania i eksportu. Paperback korzysta z funkcji skanowania systemu: Windows Image Acquisition w Windows, Image Capture w macOS oraz SANE w Linuksie. Działa też ze skanerami sieciowymi, które obsługuje systemowa aplikacja do skanowania. Nie trzeba instalować dodatkowych sterowników. Zamiast otwierać okno oprogramowania skanera, Paperback odczytuje komunikaty o kolejnych etapach.

### Wybór skanera

Za pierwszym razem Paperback wyszukuje skanery i pokazuje ich listę. Może to potrwać kilka sekund. Później proponuje ostatnio używany skaner: wystarczy wybrać polecenie skanowania i nacisnąć `Enter`. Aby wybrać inne urządzenie, w oknie **Skanuj dokument** wybierz **Szukaj innych skanerów...**.

W oknie **Skanuj dokument** dostępne są następujące ustawienia:

* **Źródło:** **Szyba skanera**, **Podajnik dokumentów, jednostronnie** lub **Podajnik dokumentów, dwustronnie**. Lista zawiera źródła obsługiwane przez skaner.
* **Kolor:** domyślna **Skala szarości** lub **Kolor**. OCR równie dobrze odczytuje tekst w skali szarości, a strony zajmują wtedy jedną trzecią miejsca.
* **Rozdzielczość:** domyślnie 300 DPI, czyli rozdzielczość, przy której OCR działa najlepiej. Jeśli skaner nie obsługuje wybranej rozdzielczości, Paperback o tym informuje.
* **Pomijaj puste strony:** opcja podajnika dokumentów, domyślnie wyłączona. Jej działanie opisano niżej.

Paperback zapamiętuje te ustawienia osobno dla każdego skanera.

### Skanowanie z szyby

Połóż kartkę na szybie tekstem do dołu i wybierz **Skanuj**. Paperback zeskanuje stronę, rozpozna tekst za pomocą OCR, otworzy dokument i poda numer strony oraz liczbę rozpoznanych słów, na przykład „Strona 1: 245 słów.” W językach, w których zapis nie oddziela słów spacjami, takich jak chiński, japoński czy tajski, zamiast słów policzy znaki. Połóż następną kartkę na szybie i naciśnij `Enter`, aby ją zeskanować, lub `Escape`, aby zakończyć. Po zakończeniu znajdziesz się na pierwszej stronie dokumentu.

### Skanowanie z podajnika dokumentów

Włóż kartki do podajnika i wybierz **Skanuj**. Paperback zeskanuje cały stos, odczyta komunikat o pierwszej stronie po rozpoznaniu jej tekstu, a potem co kilka sekund poda liczbę zeskanowanych stron. Dzięki temu komunikaty nie opóźniają się względem pracy podajnika. Domyślnie strony są zachowywane, także gdy wyglądają na puste. Przy skanowaniu jednostronnym Paperback informuje, że strona wygląda na pustą, bo kartka mogła być ułożona niewłaściwą stroną. Gdy w podajniku skończą się kartki, Paperback poda liczbę zeskanowanych stron, a potem uwagi o poszczególnych stronach, na przykład obróconych, pustych lub ułożonych krzywo. Aby dodać strony do tego samego dokumentu, włóż kolejne kartki i naciśnij `Enter`. Aby zakończyć, naciśnij `Escape`. Jeśli naciśniesz `Escape`, gdy podajnik jeszcze pracuje, Paperback poprosi o potwierdzenie zatrzymania skanowania.

Opcja **Podajnik dokumentów, dwustronnie** skanuje obie strony każdej kartki i domyślnie zachowuje je obie.

Po włączeniu opcji **Pomijaj puste strony** Paperback nie dodaje pustych stron do dokumentu. Jeśli stos jest zadrukowany tylko z jednej strony, przy skanowaniu dwustronnym zostaną tylko zadrukowane strony, niezależnie od tego, którą stroną włożono kartki. Strona jest uznawana za pustą, jeśli nic na niej nie ma lub jeśli widać jedynie nadruk przebijający z drugiej strony cienkiego papieru. Strona ze zdjęciem, pismem odręcznym, tabelą z liczbami lub tekstem w języku, którego OCR nie rozpoznaje przy bieżących ustawieniach, zostanie zachowana. Paperback odnotuje, że nie znaleziono tekstu. Opcja jest domyślnie wyłączona, bo strona z samym słabo widocznym podpisem też może wyglądać na pustą. Na koniec skanowania dwustronnego z włączoną opcją Paperback podsumuje wynik, na przykład „5 kartek, 7 stron, pominięto 3 puste strony.” Jeśli na kilku stronach z rzędu coś jest, ale nie udało się rozpoznać tekstu, Paperback zwróci uwagę, że język OCR może nie odpowiadać językowi dokumentu.

Dokument otwiera się po odczytaniu pierwszej strony. Kolejne strony pojawiają się w miarę rozpoznawania tekstu, więc można już czytać dokument, kiedy skaner nadal pracuje. Gdy okno **Skanowanie** jest otwarte, treść dokumentu jest aktualizowana mniej więcej co sekundę. Jeśli zamkniesz to okno, zanim OCR skończy pracę, pozostałe strony zostaną dodane razem, żeby tekst pod kursorem nie zmieniał się w trakcie czytania. Wtedy Paperback poda ostateczną liczbę stron. Do tego czasu nie można zapisać skanu ani zamknąć jego karty. Jeśli spróbujesz zamknąć Paperbacka, program poprosi o potwierdzenie: strony już dodane pozostaną, ale te czekające na rozpoznanie przepadną.

Jeśli strony nie da się zapisać, na przykład z powodu braku miejsca na dysku, Paperback zatrzyma skanowanie i wyjaśni dlaczego. Wcześniej zapisane strony zostaną zachowane.

### Gdy strona wymaga uwagi

Paperback informuje, gdy ze stroną jest coś nie tak:

* Stronę obróconą do góry nogami lub na bok Paperback ustawia automatycznie we właściwym położeniu i krótko o tym informuje, na przykład „Strona 3 była do góry nogami. Obrócono ją.” Nie trzeba nic robić.
* Pusta strona zwykle oznacza, że kartkę ułożono niewłaściwą stroną. Przy skanowaniu z szyby Paperback czeka na decyzję: odwróć kartkę i wybierz **Skanuj ponownie** lub wybierz **Pomiń**, aby nie dodawać strony. Przy skanowaniu z podajnika puste strony są zachowywane, a w trybie jednostronnym Paperback informuje, że wyglądają na puste. Jeśli włączysz **Pomijaj puste strony**, program ich nie doda i uwzględni je w podsumowaniu.
* Mało tekstu lub tekst dochodzący do krawędzi skanu może oznaczać, że kartka leży krzywo. Paperback powie o tym, ale nie zatrzyma skanowania. Przy skanowaniu z szyby obok przycisku **Skanuj następną stronę** pojawi się **Skanuj ponownie**. Popraw ułożenie kartki i wybierz **Skanuj ponownie**, aby zastąpić tę stronę, albo naciśnij `Enter`, aby przejść do następnej. Przy skanowaniu z podajnika Paperback wskaże, której strony dotyczy uwaga.

### Zapisywanie skanu

Paperback przechowuje skan w toku w podfolderze `scans` folderu ustawień. Aby go zachować, wybierz **Plik > Zapisz skan jako...** i wskaż miejsce zapisu. Paperback zapisuje obrazy stron w archiwum komiksów (`.cbz`), które można otworzyć w nim samym lub w innych czytnikach komiksów. W archiwum obok obrazów jest też rozpoznany tekst, dlatego przy ponownym otwarciu skanu w Paperbacku, również na innym komputerze, OCR nie musi go rozpoznawać od nowa. Inne czytniki komiksów po prostu pomijają ten tekst. Po zapisaniu w Paperbacku otwarta jest zapisana kopia.

Aby wysłać lub wydrukować skan, wybierz inny typ pliku w oknie **Zapisz skan jako**:

* **Obrazy JPEG (\*.jpg)**: każda strona trafia do osobnego pliku. Przy jednej stronie plik otrzymuje podaną nazwę, a przy kilku do nazwy każdego pliku dopisywany jest numer strony, na przykład `Paragon 1.jpg` i `Paragon 2.jpg`.
* **Dokumenty PDF (\*.pdf)**: wszystkie strony trafiają do jednego pliku i zachowują swoje wymiary na papierze.

JPEG i PDF zawierają tylko obrazy stron, bez rozpoznanego tekstu. Po takim zapisie skan pozostaje otwarty i nadal jest traktowany jako niezapisany. Jeśli wybierzesz JPEG lub PDF w odpowiedzi na pytanie o zapis przed zamknięciem niezapisanego skanu, Paperback zamknie i usunie skan roboczy po pomyślnym zapisaniu plików.

Gdy zamykasz niezapisany skan, Paperback pyta, czy zapisać go przed zamknięciem. Jeśli wybierzesz **Nie zapisuj**, skan zostanie usunięty.

Paperback nie usuwa skanów bez Twojej decyzji. Jeśli przy zamknięciu programu skan był otwarty i włączono ponowne otwieranie dokumentów, Paperback spróbuje otworzyć go przy następnym uruchomieniu. Jeśli skan nie zostanie przywrócony, program poda liczbę znalezionych niezapisanych skanów z poprzedniej sesji. Możesz wybrać **Otwórz**, **Usuń...** (Paperback poprosi o potwierdzenie) lub **Zachowaj na później**, aby pytanie pojawiło się przy następnym uruchomieniu. Jeśli Paperback zamknął się niespodziewanie podczas dodawania strony, przy następnym uruchomieniu naprawi skan, zachowa wszystkie strony zapisane w całości i poinformuje o odzyskaniu.

Aby zapisać tylko tekst, z podmenu **Plik > Eksport** wybierz **Eksportuj do zwykłego tekstu...** lub **Eksportuj do Markdown...**. Aby ponownie rozpoznać tekst na stronie, wybierz **Rozpoznaj bieżącą stronę** (`Ctrl+Shift+R`).

W Linuksie do skanowania potrzebny jest SANE. Zainstaluj pakiet `sane-utils` za pomocą menedżera pakietów, a do skanerów sieciowych także `sane-airscan`. Paperback poinformuje, jeśli nie ma SANE.

## Skróty klawiszowe

Paperback został zaprojektowany przede wszystkim do pracy z klawiaturą. Poniżej znajdują się aktualne skróty.

Podane skróty dotyczą systemu Windows. Tam, gdzie macOS używa innych, odpowiednik podano w nawiasie. Wynika to głównie z tego, że skróty Ctrl+G, Ctrl+W oraz Alt+Strzałka w lewo i w prawo są w tym systemie zajęte przez inne konwencje systemowe lub aplikacyjne.

W tej instrukcji skróty ze znakami interpunkcyjnymi podano według amerykańskiego układu klawiatury. Jeśli używasz innego układu, naciśnij klawisz w tym samym miejscu, niezależnie od jego oznaczenia. Na przykład na klawiaturze węgierskiej klawisz `é` odpowiada klawiszowi `;`, a `á` klawiszowi `'`. Aby więc użyć skrótu `Ctrl+'`, naciśnij Ctrl i `á`. W systemach Windows i macOS menu pokazują oznaczenia klawiszy zgodne z bieżącym układem klawiatury. W systemie Windows te same oznaczenia znajdziesz też w oknie **Dostosuj skróty klawiszowe**.

### Menu Plik

* `Ctrl+O`: Otwórz dokument.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Otwórz dokument z odnośnika internetowego.
* Polecenia **Skanuj dokument...** i **Zapisz skan jako...** nie mają domyślnych skrótów. Możesz je przypisać w oknie **Dostosuj skróty klawiszowe**.
* `Ctrl+F4` (macOS: `Cmd+W`): Zamknij bieżący dokument.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Zamknij wszystkie otwarte dokumenty.
* `Ctrl+Shift+T`: Otwórz ponownie ostatnio zamknięty dokument.
* `Ctrl+R`: Pokaż dialog Wszystkie dokumenty (z menu Ostatnie dokumenty).
* `Ctrl+Shift+C`: Otwórz folder zawierający.
* `Ctrl+Shift+E`: Eksportuj dane dokumentu (`.paperback`).
* `Ctrl+Alt+E`: Eksportuj zakładki i notatki do czytelnego pliku tekstowego lub HTML.
* `Ctrl+Shift+I`: Importuj dane dokumentu (`.paperback`).
* `Ctrl+E`: Eksportuj bieżący dokument do zwykłego tekstu.
* `Ctrl+Q`: Zakończ (tylko Windows; w systemie macOS znajduje się w menu aplikacji).

### Menu Edycja

* `Ctrl+F`: Pokaż dialog Znajdź.
* `F3` (macOS: `Cmd+G`): Znajdź następne.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Znajdź poprzednie.
* `Alt+F9` (macOS: `Cmd+F9`): Ustaw początek zaznaczenia, aby później skopiować za jednym razem tekst od tego miejsca do pozycji, do której przejdziesz.
* `Alt+F10` (macOS: `Cmd+F10`): Skopiuj tekst od ustawionego początku zaznaczenia do bieżącej pozycji.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Wróć do początku zaznaczenia, nie usuwając jego znacznika.
* `F6`: Rozszerz zaznaczenie do kolejnego poziomu: słowo, zdanie, wiersz, akapit, strona, cały dokument. Na macOS i Linuksie etap zaznaczania wiersza jest pomijany, bo dałby ten sam wynik co zaznaczenie akapitu.
* `Shift+F6`: Zmniejsz zaznaczenie o jeden poziom, przywracając jego poprzednie granice.
* `Ctrl+F6` (macOS: `Cmd+F6`): Odczytaj zaznaczony tekst. Jeśli zaznaczono jedną lub więcej pełnych stron albo cały dokument, Paperback podaje tylko zakres zaznaczenia, np. informuje, że zaznaczono stronę, 2 strony albo cały dokument.

### Menu Widok

* `F5`: Przeładuj bieżący dokument z dysku lub pobierz go ponownie, jeśli otwarto go z odnośnika. Działa niezależnie od tego, czy opcja „Automatycznie przeładowuj zmienione dokumenty” jest włączona w Ustawieniach.
* `Ctrl+Alt+W`: Przełącz zawijanie wierszy.
* `F11` (macOS: `Control+Cmd+F`, czyli Control+Command+F): Przełącz tryb pełnoekranowy.
* `Ctrl+Shift+V`: Otwórz bieżącą treść w Widoku WWW.
* `Ctrl+U`: Wyświetl źródło dokumentu w nowej karcie.

Jeśli w pliku tekstowym lub w dokumencie HTML, Markdown albo reStructuredText znaki wyświetlają się niepoprawnie, wybierz **Widok > Otwórz ponownie z wybranym kodowaniem** i wskaż kodowanie użyte przy zapisie pliku. Paperback wczyta dokument ponownie i zapamięta dla niego wybrane kodowanie. Aby przywrócić automatyczne rozpoznawanie kodowania, wybierz **Rozpoznaj automatycznie**.

### Menu Przejdź

* `Ctrl+T`: Pokaż Spis treści.
* `F7`: Pokaż Listę elementów.
* `Ctrl+G` (macOS: `Cmd+L`): Przejdź do wiersza.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Przejdź do procentu.
* `Ctrl+P`: Przejdź do strony (gdy jest obsługiwana przez bieżący dokument).
* `=`: Odczytaj bieżącą pozycję procentową i numer strony, na przykład „15%, strona 30”. W dokumentach bez numerów stron numer strony jest pomijany. W audiobooku po tych informacjach podawane są bieżąca pozycja czasowa i długość całego nagrania, na przykład „15%, 1:02:03 z 10:30:00”.
* `Alt+Strzałka w lewo` (macOS: `Cmd+[`): Przejdź wstecz w historii nawigacji.
* `Alt+Strzałka w prawo` (macOS: `Cmd+]`): Przejdź do przodu w historii nawigacji.
* `[`: Poprzednia sekcja.
* `]`: Następna sekcja.
* `Shift+H`: Poprzedni nagłówek.
* `H`: Następny nagłówek.
* `Shift+1` do `Shift+6`: Poprzedni nagłówek poziomu 1-6.
* `1` do `6`: Następny nagłówek poziomu 1-6.
* `Shift+P`: Poprzednia strona.
* `P`: Następna strona.
* `Shift+K`: Poprzedni odnośnik.
* `K`: Następny odnośnik.
* `Shift+G`: Poprzedni obraz.
* `G`: Następny obraz.
* `Shift+F`: Poprzedni rysunek.
* `F`: Następny rysunek.
* `Shift+T`: Poprzednia tabela.
* `T`: Następna tabela.
* `Shift+M`: Poprzedni wzór.
* `M`: Następny wzór.
* `Shift+S`: Poprzedni separator.
* `S`: Następny separator.
* `Shift+L`: Poprzednia lista.
* `L`: Następna lista.
* `Shift+I`: Poprzedni element listy.
* `I`: Następny element listy.
* `Shift+,`: Przejdź na początek bieżącego kontenera (listy lub tabeli).
* `,`: Przejdź poza koniec bieżącego kontenera (listy lub tabeli).

### Menu Zakładki

* `Ctrl+Shift+B`: Przełącz zakładkę przy bieżącym zaznaczeniu lub kursorze.
* `Ctrl+Shift+N`: Dodaj lub edytuj notatkę do zakładki przy bieżącym zaznaczeniu lub kursorze.
* `Shift+B`: Poprzednia zakładka.
* `B`: Następna zakładka.
* `Shift+N`: Poprzednia notatka.
* `N`: Następna notatka.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, czyli fizyczny klawisz Control, a nie Cmd): Wyświetl tekst notatki w bieżącej pozycji.
* `Ctrl+B`: Przejdź do wszystkich zakładek i notatek.
* `Ctrl+Alt+B`: Przejdź tylko do zakładek.
* `Ctrl+Alt+M`: Przejdź tylko do notatek.
* `/`: Ustaw zakładkę tymczasową.
* `\`: Przejdź do zakładki tymczasowej.

### Menu Dźwięk

* `Ctrl+Spacja` (macOS: `Control+Spacja`, czyli fizyczny klawisz Control, ponieważ Cmd+Spacja otwiera Spotlight): Odtwórz lub wstrzymaj narrację dźwiękową.
* `Ctrl+J`: Przejdź do wskazanego czasu w nagraniu. Wpisz czas w postaci `1:23:45`, `23:45` lub liczbę sekund, na przykład `45`. Aby przesunąć się względem bieżącej pozycji, poprzedź czas znakiem `+` lub `-`, na przykład `+5:00`. Okno dialogowe pokazuje bieżącą pozycję i długość całego nagrania.
* `Shift+=`: Odczytaj bieżącą pozycję w rozdziale i ile zostało do końca, na przykład „Rozdział 3, 4:10 z 12:00, pozostało 7:50”. W książce bez nagrania odczytywane są procentowa pozycja w rozdziale i liczba pozostałych w nim słów, na przykład „Rozdział 3, 42%, pozostało 1850 słów”.
* `'`: Przewiń narrację dźwiękową w przód.
* `;`: Przewiń narrację dźwiękową w tył.
* `Shift+'`: Zwiększ skok przewijania dźwięku.
* `Shift+;`: Zmniejsz skok przewijania dźwięku.
* `Ctrl+Shift+.`: Zwiększ szybkość odtwarzania narracji dźwiękowej.
* `Ctrl+Shift+,`: Zmniejsz szybkość odtwarzania narracji dźwiękowej.
* `Ctrl+'`: Zwiększ głośność narracji dźwiękowej.
* `Ctrl+;`: Zmniejsz głośność narracji dźwiękowej.

### Menu Narzędzia

* `Ctrl+W` (macOS: `Control+W`, czyli fizyczny klawisz Control, a nie Cmd): Pokaż liczbę słów w bieżącym dokumencie.
* `Ctrl+I`: Pokaż informacje o dokumencie.
* `Ctrl+Shift+O`: Rozpoznaj tekst na wybranym zakresie zeskanowanych stron PDF za pomocą OCR.
* `Ctrl+Shift+R`: Rozpoznaj za pomocą OCR stronę PDF lub stronę komiksu, na której znajduje się kursor. Dotychczasowy tekst tej strony zostanie zastąpiony.
* `Ctrl+Shift+S`: Przełącz Wyłącznik czasowy.
* `Ctrl+,`: Otwórz Ustawienia (w systemie macOS: w menu aplikacji).

### Menu Pomoc

* `Ctrl+F1`: Pokaż dialog O programie Paperback.
* `F1`: Wyświetl pomoc w domyślnej przeglądarce.
* `Shift+F1`: Wyświetl pomoc w Paperbacku.
* `Ctrl+Shift+U`: Sprawdź aktualizacje.
* `Ctrl+D`: Otwórz stronę wsparcia w domyślnej przeglądarce.

### Dodatkowe klawisze w widoku dokumentu

* `Delete` / `Delete na klawiaturze numerycznej` na kontrolce kart: zamknij kartę wybranego dokumentu.
* `Ctrl+1` do `Ctrl+9` (macOS: `Cmd+1` do `Cmd+9`) w tekście dokumentu lub na kontrolce kart: przejdź do jednego z pierwszych dziewięciu otwartych dokumentów, w kolejności ich otwarcia.
* `Ctrl+Tab` i `Ctrl+Shift+Tab`: przejdź do następnego lub poprzedniego otwartego dokumentu. Po ostatnim dokumencie przejdziesz do pierwszego, a przed pierwszym do ostatniego.
* `Enter` albo `Spacja` w tekście dokumentu: otwórz odnośnik, Widok tabeli lub Widok wzoru pod kursorem.
* `Enter` na zeskanowanej stronie PDF: rozpoznaj tekst na stronie za pomocą OCR.
* `Enter` na obrazie, który nie jest odnośnikiem: pokaż tekst rozpoznany na obrazie w osobnym widoku. Widok zamkniesz klawiszem `Escape`. Ani obraz, ani tekst dokumentu się nie zmieniają.
* `Shift+F10` albo klawisz menu aplikacji w tekście dokumentu: otwórz menu kontekstowe. Na obrazie w dokumencie PDF, EPUB, HTML, Markdown, CHM, FB2 lub w komiksie menu pozwala także zapisać obraz do pliku, a w systemach Windows i macOS odczytać tekst z obrazu. W ten sposób odczytasz tekst z obrazu, który jest jednocześnie odnośnikiem.

## Aktualizacje

Paperback sprawdza aktualizacje przy uruchomieniu, chyba że wyłączysz opcję **Sprawdzaj aktualizacje przy uruchomieniu** na karcie **Ogólne** w oknie **Ustawienia**. Gdy odmówisz zainstalowania aktualizacji, domyślnie program zapyta o nią ponownie przy pierwszym uruchomieniu po upływie 12 godzin. Na tej samej karcie, na liście **Po odrzuceniu aktualizacji zapytaj ponownie:**, możesz wybrać **Po 1 godzinie**, **Po 1 dniu** lub **Przy następnym uruchomieniu Paperbacka**. Polecenie **Sprawdź aktualizacje** w menu **Pomoc** sprawdza dostępność aktualizacji od razu, niezależnie od tego ustawienia.

## Scribe for Documents

Scribe for Documents to usługa internetowa firmy Pneuma Solutions, która zwiększa dostępność dokumentów: rozpoznaje tekst na zeskanowanych stronach i opisuje obrazy. W systemach Windows i macOS Paperback może wysłać dokument do Scribe i otworzyć wynik konwersji do czytania. Potrzebujesz konta w Scribe. Każda strona konwertowanego dokumentu wykorzystuje jedną stronę z limitu na koncie.

* **Logowanie:** na karcie **Scribe** w **Ustawieniach** wybierz **Zaloguj się...**, aby otworzyć przeglądarkę. Zaloguj się w niej i wróć do Paperbacka. Na karcie zobaczysz informacje o koncie i liczbę pozostałych stron. Przycisk **Zarządzaj kontem...** otwiera konto w witrynie Scribe. Paperback przechowuje dane logowania w Menedżerze poświadczeń w Windows lub w Pęku kluczy w macOS. Przycisk **Wyloguj się** usuwa te dane.
* **Domyślne ustawienia konwersji:** na karcie **Scribe** ustawisz też domyślne opcje nowych konwersji dla swojego konta: język i dialekt, głos, jego płeć i tempo mowy oraz tablicę brajlowską i liczbę znaków brajlowskich w wierszu. Z tych samych ustawień korzystają witryna i aplikacje Scribe. Wybierz **OK**, aby je zapisać.
* **Usługi > Scribe > Przekonwertuj dokument...** konwertuje otwarty dokument lub inny wskazany plik. Przed rozpoczęciem Paperback podaje, ile stron wykorzysta konwersja i ile jeszcze pozostało na koncie. Jeśli limit nie wystarczy, Scribe przygotuje bezpłatny podgląd pierwszych stron. Strony pojawiają się w miarę przesyłania przez Scribe, więc możesz zacząć czytać przed zakończeniem konwersji. Podczas konwersji całego pliku PDF pasek stanu pokazuje postęp w procentach. Wynik konwersji otwartego dokumentu pojawia się na jego karcie.
* **Usługi > Scribe > Moje dokumenty...** wyświetla dokumenty zapisane na koncie Scribe. Każdy z nich możesz ponownie otworzyć, zapisać w pliku lub przenieść do kosza. Po 7 dniach Scribe trwale usuwa dokument z kosza. Przycisk **Zapisz jako...** pozwala zapisać dokument jako książkę w formacie EPUB, dokument programu Word, plik PDF, stronę internetową, plik brajlowski, książkę mówioną w formacie DAISY, nagranie MP3 lub książkę w formacie MOBI. Przygotowanie pliku może trochę potrwać. Anulowanie zapisu nie przerywa konwersji w Scribe. Gdy ponownie wybierzesz **Zapisz jako...** i wskażesz ten sam format, Paperback pobierze gotowy plik lub poczeka, aż Scribe go przygotuje. Po zapisaniu pliku Paperback zapyta, czy go otworzyć.

Wynik konwersji pozostaje na koncie Scribe. Paperback nie zapisuje automatycznie jego kopii. Jeśli chcesz zachować pozycję czytania i zakładki, zapisz dokument na dysku i czytaj zapisaną kopię.

## iOS i Android

Aplikacje na iOS i Androida korzystają z tego samego silnika odczytu co wersja komputerowa, więc otwierają te same formaty i tak samo zapamiętują pozycję czytania. Zaprojektowano je do pracy z VoiceOver w iOS i TalkBackiem w Androidzie.

### Otwieranie dokumentów

* Użyj przycisku Otwórz książkę albo otwórz dokument w aplikacji Pliki lub innej aplikacji i wybierz Paperback.
* Gdy żaden dokument nie jest otwarty, wybierz Otwórz przykładową książkę. Otworzy się dołączona do aplikacji *Alicja w Krainie Czarów* z ilustracjami. W iOS książka zostaje zapisana w folderze Paperbacka w aplikacji Pliki. Możesz ją stamtąd usunąć.
* W Androidzie możesz zamiast tego włączyć w Ustawieniach wbudowaną przeglądarkę plików. Wymaga ona uprawnienia do dostępu do wszystkich plików i otwiera duże pliki od razu, bez wcześniejszego kopiowania.
* Przytrzymaj przycisk Otwórz książkę lub użyj dostępnych dla niego akcji czytnika ekranu, aby zaimportować lub wyeksportować dane dokumentu (`.paperback`). Są to te same pliki, których używa wersja komputerowa. W iOS możesz w ten sposób także otworzyć Ostatnie dokumenty, a w Androidzie dokument z odnośnika za pomocą polecenia Otwórz z adresu URL.

### Czytanie i słuchanie

W obu aplikacjach dokument można czytać na dwa sposoby. W trybie tekstowym czytasz tekst za pomocą czytnika ekranu. W trybie mowy Paperback czyta tekst głosem wybranym w Ustawieniach. Odczyt działa również w tle i z ekranu blokady. Pod kartami znajdziesz przełącznik Tryb czytania. Wybierz Słuchaj, aby przejść do trybu mowy, lub Czytaj, aby przejść do trybu tekstowego.

Audiobooki, na przykład w formatach DAISY, M4B i MP3, zamiast syntezy mowy odtwarzają własne nagranie.

W trybie mowy u góry ekranu widać nazwę bieżącego rozdziału, a suwak Postęp w książce pokazuje pozycję w całej książce. Przesuń po nim palcem w górę lub w dół albo przeciągnij go, aby poruszać się po książce co jeden procent. W audiobooku w ten sposób przewijasz nagranie. W Androidzie użyj przycisku „Pokaż postęp w rozdziale” pod suwakiem. Jeśli Paperback może obliczyć postęp, zobaczysz nazwę rozdziału, procent przeczytanej treści i liczbę słów do końca, na przykład „Rozdział 3, 42%, pozostało 1850 słów”. Gdy Paperback mierzy postęp na podstawie nagrania, pokazuje czas, na przykład „Rozdział 3, 4:10 z 12:00, pozostało 7:50”. Stuknij informację o postępie w rozdziale, aby ją ukryć.

### Pasek czytania

Na pasku u dołu ekranu znajdują się, od lewej do prawej:

* Jednostka nawigacji, na przykład akapit, nagłówek, strona lub odnośnik. Zmienisz ją, przesuwając po niej palcem w górę lub w dół.
* Przyciski przejścia wstecz, odtwarzania i przejścia dalej. Przyciski wstecz i dalej przenoszą o wybraną jednostkę.
* Tempo mowy. Przesunięcie po tym elemencie palcem w górę lub w dół zmienia szybkość, z jaką Paperback czyta tekst.

Możesz też przesuwać palcem w górę lub w dół po przycisku odtwarzania, aby poruszać się o wybraną jednostkę, bez sięgania do przycisków nawigacji. Jeśli korzystasz tylko z tych gestów, ustawienie Ukryj przyciski nawigacji przed czytnikiem ekranu sprawia, że czytnik ekranu pomija te przyciski. Ustawienie Przesunięcie w górę przenosi do przodu określa kierunek działania gestu.

### Zakładki i notatki

Przycisk Zakładka u góry ekranu pozwala zaznaczyć miejsce w dokumencie. Stuknij go, aby dodać zakładkę, i stuknij ponownie, aby ją usunąć. Jeśli w tym miejscu jest już zakładka, czytnik ekranu sygnalizuje, że przycisk jest zaznaczony. Usunięcie zakładki z notatką wymaga potwierdzenia.

* W trybie mowy zakładka wskazuje początek czytanego akapitu. Po powrocie do niej odczyt zacznie się od początku tego akapitu. W trybie tekstowym zakładka trafia do bieżącego akapitu.
* W audiobooku bez tekstu, na przykład w formacie MP3, zakładka zapamiętuje dokładny czas nagrania, tak jak w wersji komputerowej.
* Przytrzymaj przycisk Zakładka lub użyj akcji tego przycisku dostępnych w czytniku ekranu, aby dodać albo edytować notatkę lub otworzyć listę Zakładki. Jeśli odtwarzanie jest w toku, zatrzyma się na czas edycji i wznowi po zamknięciu notatki.
* W trybie mowy notatka jest wyświetlana pod akapitem, którego dotyczy. Stuknij ją, aby ją edytować.
* W trybie tekstowym każdy akapit ma akcje czytnika ekranu do dodawania lub usuwania zakładki oraz dodawania lub edytowania notatki. W iOS VoiceOver po treści oznaczonego akapitu odczytuje „Zakładka” albo „Notatka:” i jej treść. Pozycja Zakładki na pokrętle VoiceOver pozwala przechodzić między oznaczonymi akapitami.
* Polecenie **Zakładki** w menu Więcej opcji otwiera listę zakładek i notatek. Do jej filtrowania służą opcje Wszystko, Zakładki i Notatki. Lista otwiera się na pozycji najbliższej bieżącemu miejscu w dokumencie. Wybierz pozycję, aby do niej przejść. Aby edytować notatkę lub usunąć zakładkę, przesuń palcem po pozycji na liście w iOS, przytrzymaj ją w Androidzie lub użyj akcji czytnika ekranu.
* Gdy dokument ma zakładki, na pasku czytania pojawia się jednostka nawigacji Zakładka. Przyciski wstecz i dalej przenoszą wtedy między zakładkami, jeśli wybierzesz tę jednostkę.

Zakładki i notatki możesz przenosić między aplikacjami mobilnymi a wersją komputerową. Wyeksportuj dane dokumentu do pliku `.paperback` i zaimportuj go w drugiej aplikacji.

### Więcej opcji

Menu Więcej opcji zawiera pozostałe funkcje. Polecenia dotyczące otwartej książki podzielono na grupy Nawigacja i Ta książka. Niektóre funkcje działają nieco inaczej w każdej z aplikacji.

* **Czytaj na głos (Android, po wybraniu Czytaj):** uruchamia odczyt bez zmiany trybu. Aby go wstrzymać, wybierz Wstrzymaj czytanie na głos.
* **Spis treści:** lista rozdziałów książki, otwierana na aktualnie czytanym rozdziale. Wybierz rozdział, aby od razu do niego przejść. Pozycje z podrozdziałami można rozwijać i zwijać za pomocą akcji czytnika ekranu.
* **Zakładki:** zakładki i notatki w tym dokumencie, opisane powyżej.
* **Elementy:** lista nagłówków lub odnośników w dokumencie. W iOS wybierz rodzaj elementów w polu Typ, a w Androidzie przełącz kartę. Następnie wybierz element, aby do niego przejść.
* **Znajdź:** wpisz szukany tekst albo wybierz wcześniejsze wyszukiwanie z Historii wyszukiwania. Określ, czy uwzględniać wielkość liter, czy szukać tylko całych słów i czy używać wyrażenia regularnego. Przyciski Znajdź poprzednie i Znajdź następne przenoszą do dopasowania i podają jego położenie. Ekran Znajdź pozostaje otwarty, aby można było kontynuować wyszukiwanie. W trybie mowy Znajdź pojawia się też jako jednostka nawigacji na pasku czytania, co pozwala przechodzić między dopasowaniami także z tego paska. Opcja **Zatrzymuj czytanie po akapicie z dopasowaniem**, dostępna w Ustawieniach w sekcji Synteza mowy, jest domyślnie włączona i zatrzymuje odczyt po akapicie zawierającym dopasowanie. Wyłącz ją, aby kontynuować czytanie od znalezionego miejsca. Przyciski Znajdź poprzednie i Znajdź następne na pasku czytania nadal pozwalają przechodzić między dopasowaniami.
* **Przejdź do:** przenosi do wybranego wiersza, strony lub pozycji wyrażonej procentowo. Rodzaj pozycji wybiera się w polu Tryb.
* **Ostatnie dokumenty:** lista wszystkich otwieranych dokumentów. W iOS otworzysz ją po przytrzymaniu przycisku Otwórz książkę. Gdy nie ma otwartego dokumentu, kilka ostatnich pozycji znajdziesz też na ekranie głównym. Na pełnej liście przy każdym dokumencie podany jest stan: obecnie otwarty, zamknięty lub brak pliku. Każdy dokument ma dwie akcje czytnika ekranu: Usuń usuwa go z listy, a Zlokalizuj pozwala wskazać plik po jego przeniesieniu. Polecenie Wyczyść listę ostatnich dokumentów opróżnia listę, ale nie usuwa samych dokumentów.
* **Zamknij wszystkie** (w iOS przy co najmniej dwóch otwartych kartach przytrzymaj dowolną z nich lub użyj akcji czytnika ekranu na tej karcie)**:** zamyka wszystkie otwarte dokumenty.
* **Otwórz ponownie z wybranym kodowaniem (Android, w plikach tekstowych oraz dokumentach HTML, Markdown i reStructuredText):** jeśli znaki wyświetlają się niepoprawnie, wybierz właściwe kodowanie. Paperback wczyta dokument ponownie i zapamięta dla niego wybrane kodowanie.
* **Informacje o dokumencie:** tytuł, autor, nazwa pliku, postęp czytania oraz liczba słów, wierszy i znaków. W przypadku audiobooka podawana jest też liczba plików, a jeśli Paperback potrafi to ustalić, również całkowity i średni czas ich trwania.
* **Eksport (Eksport dokumentu w iOS, Eksportuj jako w Androidzie):** zapisuje dokument jako zwykły tekst, HTML lub Markdown.
* **Wyłącznik czasowy:** zatrzymuje czytanie po 5, 10, 15, 30, 45 lub 60 minutach albo po podanym przez Ciebie czasie. Otwórz go ponownie, gdy jest włączony, aby sprawdzić pozostały czas lub go anulować.
* **Pomoc:** otwiera ten dokument.
* **Ustawienia:**
    * **Synteza mowy:** głos, tempo mowy i wysokość głosu, przycisk Odtwórz próbkę do ich odsłuchania oraz przerwa między akapitami. W Androidzie można też wybrać silnik syntezy mowy. W iOS znajduje się tu również Słownik mowy: reguły zmieniające wymowę słów dla wszystkich lub wybranych głosów.
    * **Czytelność:** rozmiar tekstu, odstępy między wierszami i akapitami, wyrównanie, wysoki kontrast tekstu i czcionka szeryfowa. Domyślnie włączona opcja Papierowe tło nadaje stronie ciepły odcień. W iOS możesz też wybrać jasny lub ciemny wygląd. Przy domyślnych ustawieniach obie aplikacje wyświetlają ilustracje z książki po wybraniu opcji Czytaj, a czytnik ekranu nadal odczytuje ich opisy.
    * **Zachowanie:** ponowne otwieranie dokumentów przy uruchamianiu aplikacji, kierunek nawigacji po przesunięciu palcem po przycisku odtwarzania oraz ukrywanie przycisków nawigacji przed czytnikiem ekranu. W Androidzie znajduje się tu również ustawienie wbudowanej przeglądarki plików.

### Klawiatury i zestawy słuchawkowe

Po podłączeniu klawiatury działają skróty z wersji komputerowej do otwierania książek, ostatnich dokumentów, wyszukiwania, przechodzenia do wskazanej pozycji, spisu treści, liczby słów (w Androidzie), informacji o dokumencie, eksportu i wyłącznika czasowego. W iOS używa się `Cmd` zamiast `Ctrl`. Działają też pojedyncze litery do przechodzenia między nagłówkami, stronami, odnośnikami i pozostałymi elementami, a `Spacja` uruchamia i wstrzymuje odtwarzanie. Skróty zakładek też odpowiadają wersji komputerowej: `B` i `Shift+B` przenoszą do następnej i poprzedniej zakładki, a `N` i `Shift+N` do następnej i poprzedniej notatki. `Ctrl+Shift+B` dodaje lub usuwa zakładkę, `Ctrl+Shift+N` dodaje lub edytuje notatkę, a `Ctrl+B` otwiera listę Zakładki. W tych trzech skrótach w iOS naciśnij `Cmd` zamiast `Ctrl`. W iOS pojedyncze litery docierają do Paperbacka tylko wtedy, gdy nawigacja pojedynczymi literami VoiceOver (Quick Nav) jest wyłączona.

W Androidzie jedno naciśnięcie przycisku zestawu słuchawkowego uruchamia lub wstrzymuje odtwarzanie, dwa przenoszą do przodu, a trzy do tyłu.

## Obsługiwane języki

Paperback jest tłumaczony na wiele języków, a kolejne są stale dodawane. Pełna lista znajduje się poniżej.

Aby dowiedzieć się, jak pomóc w tłumaczeniu, przeczytaj [Przewodnik po tłumaczeniach](translating.md).

* Bośniacki
* Chiński uproszczony
* Czeski
* Fiński
* Francuski
* Hiszpański
* Holenderski
* Japoński
* Niemiecki
* Polski
* Portugalski (Brazylia)
* Rosyjski
* Serbski
* Ukraiński
* Węgierski
* Wietnamski

## Podziękowania
### Tworzenie programu
* Quin Gillespie: główny programista i założyciel projektu.
* Aryan Choudhary: główny współtwórca.

### Darowizny
Poniższe osoby przekazały jakąkolwiek darowiznę na rozwój Paperbacka. Jeśli przekażesz darowiznę, Twoje imię i nazwisko nie zostanie tu dodane automatycznie. Dodaję tylko osoby, które chcą, aby ich wsparcie było publiczne.

Uwaga: publiczne sponsorowanie w GitHub traktuję jako podstawę do automatycznego dodania do tej listy.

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

## Lista zmian

[Lista zmian](https://paperback.dev/changelog-pl.html) zawiera nowości z każdej wersji.
