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

### Wersja 1.3

#### Dodano

##### iOS
* Zamiast poleceń w menu do zmiany trybu czytania służy teraz przełącznik Słuchaj / Czytaj pod kartami. Po wybraniu opcji Słuchaj widać nazwę rozdziału, większy fragment tekstu i suwak do poruszania się po książce. Elementy sterujące na pasku czytania wyglądają teraz jak przyciski.
* Po wybraniu opcji Czytaj widać ilustracje z książki, a pod nimi ich opisy.
* Paperback ma własne kolory. Opcja Papierowe tło nadaje stronie ciepły odcień. Do czytania książek można wybrać czcionkę szeryfową. Na iPadzie wiersze mają wygodną do czytania długość.
* Gdy żadna książka nie jest otwarta, Paperback wyjaśnia, do czego służy, i wyświetla przyciski Otwórz książkę oraz Otwórz przykładową książkę. Drugi z nich otwiera „Alicję w Krainie Czarów” z ilustracjami.

##### Skanowanie
* Polecenie Zapisz skan jako... pozwala też zapisać skan w postaci obrazów JPEG lub pliku PDF. W obu przypadkach zapisywane są tylko obrazy, bez rozpoznanego tekstu.
* W systemie Windows polecenie Skanuj dokument... obsługuje kamery do dokumentów, takie jak PEARL firmy Freedom Scientific. Po każdym naciśnięciu przycisku Skanuj następną stronę kamera robi jedno zdjęcie. Paperback rozjaśnia je przed rozpoznaniem tekstu.

##### Czytanie na głos
* W systemie Windows można teraz czytać na głos także przy użyciu głosów 32-bitowych. Po zainstalowaniu środowiska SAPI 4 na karcie Dźwięk w Ustawieniach pojawia się osobny silnik SAPI 4, obsługujący m.in. głosy Microsoft Sam, Mary i Mike oraz syntezatory TruVoice i IBM ViaVoice. Głosy 32-bitowe SAPI 5 są dostępne razem z pozostałymi głosami SAPI 5. Przy nazwie głosu SAPI 5 zainstalowanego dla wszystkich użytkowników podano, czy jest to wersja 32-bitowa, czy 64-bitowa. Głosy zainstalowane tylko dla bieżącego użytkownika pojawiają się na liście raz, bez oznaczenia wersji. Po zaznaczeniu pola wyboru z listy znikną tylko te głosy 32-bitowe, które masz też w wersji 64-bitowej. Jeśli starszy syntezator ulegnie awarii, książka pozostanie otwarta. Paperback pominie akapit, którego nie udało się odczytać, i spróbuje czytać dalej.

##### Nowe formaty
* Pliki japońskiego brajla z programu BES i innych edytorów zapisujących w tym formacie (`.bes`, `.bet`). Paperback przekształca tekst na zapis w kanie i zachowuje nagłówki oznaczone przez osobę przygotowującą zapis brajlowski.

##### Ogólne
* W systemach Windows i macOS obrazy są wyświetlane w tekście pod akapitami, do których należą.
* W macOS VoiceOver rozpoznaje odnośniki w dokumencie jako łącza i wymienia je na liście łączy na pokrętle. Kliknięcie odnośnika otwiera go tak samo jak naciśnięcie klawisza `Enter`.
* Przy próbie otwarcia książki Kindle kupionej w sklepie Amazon lub książki EPUB z zabezpieczeniem Adobe, Apple lub Readium LCP Paperback informuje o ochronie DRM. Wcześniej komunikat sugerował uszkodzenie pliku.
* Nowy układ stron PDF i XPS zachowuje kolejność zapisaną w dokumencie oraz podział na wiersze. W PDF nie wykrywa kolumn, dzięki czemu kolejne wiersze tej samej komórki tabeli pozostają razem. Opcję znajdziesz na karcie Dokumenty w Ustawieniach oraz w menu Widok > Układ strony. Paperback przenosi do tego trybu dotychczasowe ustawienie wyłączające scalanie wierszy. W wierszu poleceń ten sam układ wybiera `pb --layout drawn-lines`.
* Polecenie **Otwórz ponownie z wybranym kodowaniem** pozwala wskazać kodowanie znaków dla konkretnego pliku tekstowego lub dokumentu HTML, Markdown albo reStructuredText. Paperback wczyta dokument ponownie bez zmiany zawartości pliku. Polecenie znajdziesz w menu Widok, a na Androidzie w menu Więcej opcji. W wierszu poleceń `pb --encoding` pozwala wskazać kodowanie przy wczytywaniu pliku, a `pb --list-encodings` wypisuje nazwy dostępnych kodowań.

#### Zmieniono
* Paperback częściej poprawnie rozpoznaje starsze kodowania plików tekstowych, np. Windows-1250 i Windows-1251, gdy tekst jest w języku ustawionym w aplikacji. Jeśli Paperback działa po angielsku, przy rozpoznawaniu kodowania bierze pod uwagę język systemu.
* W widoku czytania domyślnie włączono zawijanie wierszy, powiększono czcionkę, pogrubiono nagłówki oraz dodano marginesy i odstępy między akapitami.
* Gdy odmówisz zainstalowania aktualizacji, Paperback domyślnie zapyta o nią ponownie po 12 godzinach, a nie przy każdym uruchomieniu. Na karcie Ogólne w oknie Ustawienia możesz wybrać inny termin: po godzinie, po jednym dniu lub przy następnym uruchomieniu. Polecenie Sprawdź aktualizacje zawsze działa od razu.
* iOS: polecenia w menu Więcej opcji podzielono na grupy. Ostatnie dokumenty są teraz dostępne po przytrzymaniu przycisku Otwórz książkę, a polecenie Zamknij wszystkie przeniesiono na karty. Z menu usunięto polecenie Liczba słów. Liczbę słów nadal można sprawdzić w oknie Informacje o dokumencie.
* iOS: VoiceOver udostępnia teraz każde z trzech ustawień jako pojedynczy element, którego wartość można zmieniać. Dotyczy to tempa mowy i wysokości głosu w Ustawieniach oraz szybkości odtwarzania na pasku czytania. Suwak postępu podaje sam procent, a w audiobookach także czas, jeśli jest dostępny.
* Linux: instalator zadaje te same pytania co w systemie Windows. Dla każdego obsługiwanego formatu Paperback pojawia się w menu Otwórz za pomocą. Menedżery plików rozpoznają teraz pliki brajlowskie oraz pliki w formatach Info, OS/2 i Kindle.

#### Naprawiono
* W książkach po chińsku i japońsku Paperback liczy każdy znak pisma chińskiego i każdy znak kany jako osobne słowo. Dzięki temu nie zaniża już tak bardzo liczby słów ani czasu czytania.
* Archiwum ZIP z częściami audiobooka utworzone na Macu otwiera się znacznie szybciej. Ukryte pliki systemu macOS nie pojawiają się już na liście ścieżek.
* iOS: w systemie iOS 27.2 Paperback czyta długie akapity do końca, zamiast przedwcześnie przechodzić do następnego akapitu.
* iOS: na ekranie blokady widać bieżącą pozycję w audiobooku i całkowity czas nagrania.
* iOS: na liście Ostatnie dokumenty książki ponownie otwarte przy uruchomieniu aplikacji są oznaczone jako otwarte. Każda książka pojawia się na liście tylko raz. Po ponownej instalacji Paperback odnajduje książki ze swojego folderu.
* Linux: działają ustawienia odstępów między wierszami i akapitami.
* Przy czytaniu stron PDF według kolumn znak w indeksie górnym, np. 2 w O(n²), pozostaje w swoim wierszu. Gdy włączone jest usuwanie powtarzających się nagłówków i stopek, Paperback może teraz rozpoznać numer strony obok ostatniego wiersza tekstu jako stopkę i pominąć go zamiast odczytywać w środku zdania.

### Wersja 1.2

#### Dodano

##### Skanowanie
* Polecenie **Plik > Skanuj dokument...** korzysta z systemowej obsługi skanerów, także sieciowych. Skanuje z szyby lub podajnika, jednostronnie lub dwustronnie. Paperback odczytuje komunikaty o kolejnych etapach, rozpoznaje tekst za pomocą OCR, koryguje obrót stron i otwiera skan do czytania, przeszukiwania i eksportu.
* Przycisk **Skanuj ponownie** pozwala zastąpić źle zeskanowaną stronę. Przy skanowaniu dwustronnym można pominąć puste strony. Polecenie **Zapisz skan jako...** zapisuje skan wraz z rozpoznanym tekstem w wybranym miejscu. Jeśli awaria przerwie skanowanie, Paperback odzyska wszystkie strony zapisane w całości.

##### Czytanie na głos
* Każdy dokument można czytać na głos przy użyciu głosów OneCore lub SAPI 5 w systemie Windows oraz głosów systemowych w macOS. `Ctrl+Spacja` uruchamia i zatrzymuje odczyt. Klawisze przewijania przenoszą między akapitami, a klawisze zmiany szybkości i głośności działają tak samo jak w audiobookach.
* Na karcie Dźwięk w Ustawieniach można wybrać głos, tempo, wysokość głosu i przerwę między akapitami oraz wypróbować ustawienia przyciskiem Odtwórz próbkę. Można też wybrać osobny głos dla danej książki.
* Odczyt zaczyna się od kursora tekstowego i rozpoczyna się w nowym miejscu po jego przesunięciu. Podczas odczytu kursor przechodzi do każdego wypowiadanego słowa.
* Słownik mowy na karcie Dźwięk w Ustawieniach pozwala zmienić sposób odczytywania słów. Każda reguła zastępuje słowo lub wzorzec, może uwzględniać tylko całe słowa albo używać wyrażenia regularnego. Reguły można włączać i wyłączać.

##### Brajl
* Pliki BRF (Braille Ready Files, `.brf`) i książki PEF są przekształcane z brajla na zwykły tekst przy użyciu tablicy brajlowskiej wybranej w Ustawieniach.
* Książki eBraille (`.ebrl`) są odczytywane jako zwykły tekst, jeśli go zawierają, a w przeciwnym razie przekształcane z brajla na tekst z użyciem wskazanego w nich kodu brajlowskiego.
* Książki brajlowskie BARD z National Library Service, otwierane z archiwum ZIP albo pliku `.bopf`, są odczytywane jako jedna książka obejmująca wszystkie tomy, z użyciem kodu brajlowskiego wskazanego w pakiecie.
* Jeśli czytasz na linijce brajlowskiej, włącz „Zachowuj zapis brajlowski książek do czytania na linijce brajlowskiej” na karcie Dokumenty w Ustawieniach. Paperback zachowa oryginalny zapis jako znaki brajlowskie Unicode, więc czytnik ekranu wyświetli go na linijce, zamiast ponownie tłumaczyć tekst na brajla. To samo robi polecenie `pb --keep-braille`.
* Paperback rozpoznaje pliki zapisane w różnych krajowych odmianach brajlowskiego ASCII, między innymi norweskiej, duńskiej, francuskiej, hiszpańskiej, słowackiej, czeskiej i węgierskiej.

##### Scribe for Documents
* W Windows i macOS wybierz **Usługi > Scribe > Przekonwertuj dokument...**, aby przekonwertować dokument za pomocą Scribe for Documents firmy Pneuma Solutions. Czytanie można zacząć, zanim dotrą wszystkie strony. Wynik konwersji otwartego dokumentu pojawia się na jego karcie.
* Na karcie **Scribe** w **Ustawieniach** możesz się zalogować, sprawdzić, ile stron pozostało na koncie, i ustawić domyślne opcje konwersji.
* Polecenie **Usługi > Scribe > Moje dokumenty...** pozwala ponownie otworzyć wcześniejsze wyniki konwersji albo przenieść je do kosza.

##### Nowe formaty
* Dokumenty XPS i OpenXPS.
* Archiwa RAR i komiksy w archiwach RAR (`.cbr`).
* Podręczniki GNU Info, spakowane gzipem lub podzielone na części, wraz z menu, odsyłaczami i indeksem.
* Pliki pomocy i książki systemu OS/2 wraz z ilustracjami i odnośnikami (`.inf`, `.hlp`).
* Książki PalmDOC.
* Strony `.shtml` oraz książki EPUB niespakowane do archiwum ZIP, otwierane z pliku `.opf`.
* Archiwum ZIP z częściami w formacie MP3 lub M4B otwiera się jako jeden audiobook.
* Pliki pomocy Qt (`.qch`), czyli dokumentacja odczytywana przez Qt Assistant i Qt Creator, na przykład dokumentacja Qt i CMake.
* Książki QRead (`.qrd`), czyli kopie książek zapisane przez QRead. Przy pierwszym otwarciu Paperback przechodzi do miejsca, w którym zakończono czytanie w QRead.

##### Audiobooki
* Przejdź do czasu (`Ctrl+J`) przenosi do wskazanego czasu w nagraniu, na przykład `1:23:45` lub `+5:00`.
* W audiobooku klawisz `=` podaje też bieżącą pozycję czasową i długość całego nagrania. `Shift+=` podaje te informacje dla bieżącego rozdziału; można też wybrać Odczytaj postęp w rozdziale w menu Dźwięk.
* Przejdź do procentu rozpoczyna odtwarzanie we wskazanym miejscu, a nie na początku rozdziału, w którym ono wypada.
* Odtwarzaniem można sterować przyciskami odtwarzania, pauzy i przewijania na zestawie słuchawkowym. Gdy zmieni się domyślne urządzenie wyjściowe, odtwarzanie przełącza się na nowe urządzenie.

##### Ogólne
* Polecenie Zgłoś problem w menu Pomoc wysyła raport o tym, co poszło nie tak. Paperback proponuje wysłanie raportu przy następnym uruchomieniu po nieoczekiwanym zamknięciu.
* W książce bez nagrania `Shift+=` odczytuje procentową pozycję w rozdziale i liczbę pozostałych w nim słów.
* W książkach EPUB i HTML obrazy z pustym opisem są wyświetlane, jeśli są na tyle duże, że mogą stanowić treść, na przykład skany listów lub ilustracje.
* Można przechodzić do wzorów znajdujących się w odnośnikach i komórkach tabel.
* Eksport do HTML zachowuje bloki cytatów, rysunki, listy definicji, treści poboczne, podziały wierszy oraz indeksy górne i dolne.
* W systemie Windows czytniki ekranu podczas czytania oznajmiają odnośniki w dokumencie. Odnośnik można otworzyć kliknięciem lub klawiszem `Enter`.
* Jeśli strony dokumentu PDF lub XPS są czytane w niewłaściwej kolejności, użyj opcji Układ stron dokumentów PDF i XPS na karcie Dokumenty w Ustawieniach. Dla pojedynczego dokumentu wybierz Widok > Układ strony. Tryb Według kolumn wykrywa kolumny na podstawie położenia tekstu, zamiast stosować kolejność zapisaną w dokumencie. Wariant z zachowaniem podziału na wiersze nie scala ich w akapity. Opcja zastępuje dotychczasowy przełącznik scalania zawiniętych wierszy. W wierszu poleceń służy do tego `pb --layout`.

##### iOS i Android
* Polecenie **Zamknij wszystkie** w menu **Więcej opcji** zamyka wszystkie otwarte dokumenty.
* Polecenie Przejdź do ma w audiobookach tryb przejścia do czasu. Na klawiaturze iPada działa skrót `Cmd+J`. Ekran odtwarzania pokazuje bieżącą pozycję czasową i długość książki.
* Każda książka zapamiętuje jednostkę nawigacji.
* Zakładki i notatki są dostępne z przycisku Zakładka u góry ekranu. Przytrzymaj przycisk Zakładka lub użyj akcji tego przycisku dostępnych w czytniku ekranu, aby dodać albo edytować notatkę lub otworzyć listę Zakładki. Zakładki i notatki możesz przenosić między aplikacjami mobilnymi a wersją komputerową. Wyeksportuj dane dokumentu do pliku `.paperback` i zaimportuj go w drugiej aplikacji. Na klawiaturze działają też skróty zakładek z wersji komputerowej.
* Stuknięcie tekstu z postępem pod paskiem czytania przełącza go na postęp w rozdziale: nazwę rozdziału, procent przeczytanej treści i liczbę słów do końca, a w audiobooku zamiast procentu i liczby słów podaje czasy nagrania.
* Opcja Układ stron dokumentów PDF i XPS jest dostępna w Ustawieniach. Dla pojedynczego dokumentu PDF lub XPS wybierz Układ strony z menu Więcej opcji.
* W Androidzie w Ustawieniach jest teraz Słownik mowy. Obie aplikacje stosują reguły tak samo jak wersja komputerowa. Reguły zapisane wcześniej w iOS są przenoszone przy pierwszym uruchomieniu nowej wersji.

##### pb
* Narzędzie pb działa od dwóch do czterech razy szybciej w większości formatów tekstowych. Domyślnie przekształca równolegle tyle dokumentów, ile jest dostępnych logicznych procesorów. Opcja `--jobs` określa ich liczbę.
* Opcja `--braille-table` wybiera tablicę brajlowską książki, `--list-braille-tables` wyświetla listę tablic, a `--version` wyświetla wersję pb.

#### Zmieniono
* Ustawienia są podzielone na sześć kart, po jednej dla każdego rodzaju ustawień.
* Dokumenty PDF, duże pliki pomocy CHM i książki MOBI otwierają się szybciej.
* Instalator w systemie Windows zadaje mniej pytań. Paperback pojawia się w menu Otwórz za pomocą dla wszystkich obsługiwanych formatów, a instalator proponuje ustawienie go jako aplikacji domyślnej tylko dla książek EPUB i plików PDF. Tworzenie skrótu w menu Start jest teraz domyślnie zaznaczone.
* Instalator otwiera się w języku wyświetlania systemu Windows, jeśli jest dostępna odpowiednia wersja językowa. W przeciwnym razie pyta o wybór języka.

#### Naprawiono

##### Ogólne
* Skróty ze znakami interpunkcyjnymi działają w każdym układzie klawiatury. Liczy się położenie klawisza w układzie amerykańskim.
* Paperback nie zawiesza się już po otwarciu Ustawień skrótem z klawiszem `Shift` i znakiem interpunkcyjnym ani po próbie otwarcia z wiersza poleceń pliku, którego nie może odczytać. Nie zawiesza się też, gdy przy otwartym dialogu pojawią się wyniki OCR, inna instancja przekaże plik lub upłynie czas wyłącznika czasowego.
* Bardzo głęboko zagnieżdżone dokumenty HTML i XML nie powodują już awarii.
* Jeśli nie można wczytać konfiguracji, Paperback zachowuje ją jako plik `.bad`, zamiast ją nadpisywać. Zapisywanie nie pozostawia już częściowo zapisanego pliku.
* Polecenie Plik > Zakończ zapisuje rozmiar okna i otwartą kartę oraz usuwa ikonę z obszaru powiadomień.
* Paperback ukryty w obszarze powiadomień nie obciąża już jednego rdzenia procesora, a zamknięte dialogi nie pozostają w pamięci.
* Jeśli Paperback jest już uruchomiony, otwarcie kilku plików naraz otwiera je wszystkie.
* Tytuł dokumentu jest odczytywany po otwarciu także wtedy, gdy otwarcia nie poprzedza zamknięcie dialogu.
* W spisie treści numer rozdziału jest odczytywany razem z tytułem.
* W systemach macOS i Linux dokumentu zbyt długiego, by wczytać go w całości naraz, Paperback nie przewija już samoczynnie do końca i nie zapisuje końca jako pozycji czytania.
* W macOS odtwarzanie przełącza się na nowe domyślne urządzenie wyjściowe, na przykład po odłączeniu słuchawek. Nie trzeba ponownie uruchamiać Paperbacka, aby odzyskać dźwięk.
* W macOS VoiceOver odczytuje elementy sterujące w obrębie właściwej grupy w Ustawieniach, podaje etykiety pól liczbowych, takich jak **Szybkość czytania (słowa na minutę)**, i nie powtarza już nazw list rozwijanych.

##### Dokumenty
* Strony wykorzystujące tabele do rozmieszczenia treści są odczytywane jako tekst, więc działają w nich funkcja Znajdź, klawisz `Enter` i nawigacja po nagłówkach.
* Numeracja list w dokumentach Word, którą rozpoczęto od nowa, pozostaje taka sama przy każdym odczycie i zaczyna się od ustawionej wartości.
* W dokumentach OpenDocument nie są już pomijane wiersze tabel zagnieżdżone w sekcjach nagłówkowych lub grupach wierszy.
* Zagnieżdżone listy w książkach DTBook zachowują swoje poziomy.
* Uszkodzone pliki MOBI nie powodują już awarii.
* Jeśli strona podręcznika systemowego przekierowuje do niezainstalowanej strony, Paperback podaje jej nazwę.
* Pliki tekstowe zapisane w środkowoeuropejskiej lub innej krajowej stronie kodowej oraz pliki tekstowe z systemu DOS otwierają się z właściwymi znakami zamiast symboli w środku słów.
* Jeśli kotwica pozycji spisu treści znajduje się wewnątrz wiersza tytułu, na przykład po inicjale, przejście do tej pozycji przenosi na początek wiersza. Nagłówek jest odczytywany zgodnie z tekstem wiersza.
* Eksport do Markdown nie zapisuje już pustych znaczników pogrubienia ani kursywy.

##### iOS i Android
* iOS: czytanie na głos nie zatrzymuje się już po pierwszym akapicie w iOS 27.3.
* iOS: pobrana książka po zamknięciu nie otwiera się ponownie.
* Android: emoji w wierszu nie przesuwa już pozycji następujących po nim odnośników, obrazów i tabel.
* Usunięcie otwartego dokumentu z listy Ostatnie dokumenty zamyka go, tak jak w systemie Windows.
* iOS: VoiceOver nie udostępnia już dwukrotnie akcji Usuń na liście Ostatnie dokumenty. W Ustawieniach Rozmiar tekstu i Przerwa między akapitami są teraz pojedynczymi elementami z regulowaną wartością.

##### Linux
* Wersja dla Linuksa ponownie działa w Ubuntu 24.04 i innych systemach z tą samą wersją glibc.
* Plik przekazany do działającej instancji Paperbacka otwiera się od razu.

### Wersja 1.1

#### Dodano

##### Ogólne
* Węgierskie tłumaczenie programu i pomocy.
* Otwieranie dokumentu z odnośnika na wszystkich platformach. `F5` pobiera go ponownie.
* Skrót `F5` przeładowuje dokument.
* Skróty od `Ctrl+1` do `Ctrl+9` przenoszą do pierwszych dziewięciu otwartych dokumentów.
* Skróty `Ctrl+Tab` i `Ctrl+Shift+Tab` przełączają między dokumentami w systemach macOS i Linux.
* Dialogi Otwórz i Wszystkie dokumenty otwierają wszystkie wybrane dokumenty, każdy na osobnej karcie.
* Zapisywanie obrazu z menu kontekstowego.
* Eksport zakładek i notatek do zwykłego tekstu lub HTML.
* Ustawienia poziomu szczegółowości dziennika oraz tego, czy Znajdź zaznacza znaleziony tekst.
* Globalnemu skrótowi pokazującemu i ukrywającemu okno można przypisać dowolny klawisz. Ustawia się go na nowej karcie Globalne w dialogu Dostosuj skróty klawiszowe.
* Po skopiowaniu Paperback informuje, ile skopiowano, a tekst pozostaje w schowku także po zamknięciu programu.
* Każda pozycja menu ma w każdym języku własny klawisz dostępu.
* Archiwum ZIP, którego nie da się odczytać jako dokumentu, otwiera się jako lista zawartych w nim dokumentów.

##### Nowe formaty
* Dokumenty Word for Windows 1 i 2, Word for DOS, Word for Mac 4 i 5 oraz Word 6 i Word 95 w wydaniach Unicode.
* Prezentacje PowerPoint 95.
* Spakowane książki FictionBook (`.fb2.zip`).
* Książki DAISY 3 zawierające tylko plik DTBook w archiwum ZIP albo tylko dźwięk.

##### OCR
* OCR w systemie Linux za pomocą programu Tesseract.
* Polecenie Rozpoznaj bieżącą stronę (`Ctrl+Shift+R`) ponownie rozpoznaje stronę, na której jesteś, nawet jeśli ma ona już warstwę tekstową.
* Naciśnięcie `Enter` na obrazie odczytuje znajdujący się na nim tekst.
* Rozpoznany tekst zachowuje układ strony i jest zapamiętywany, więc zeskanowany dokument otwiera się od razu z tekstem.
* Zbiorcze OCR może ponownie rozpoznawać strony z warstwą tekstową, rozpoznaje kilka stron jednocześnie i zatrzymuje się po zamknięciu dokumentu.

##### Audiobooki
* Szybkość odtwarzania aż do czterokrotnej na wszystkich platformach. Wybrana szybkość jest zapamiętywana między uruchomieniami programu.
* Regulację głośności.

##### Dokumenty PDF
* Nowy silnik PDF: szybszy, wykorzystujący wszystkie rdzenie procesora i niewymagający biblioteki pdfium.
* Wykrywanie nagłówków na nieotagowanych stronach oraz trafniejsze tytuły.
* Ustawienie pozwalające zachować powtarzające się nagłówki i stopki stron.

##### Inne dokumenty
* Word: listy numerowane i wypunktowane, przypisy dolne i końcowe, komentarze, teksty alternatywne obrazów, nawigacja po listach oraz podział na strony taki, jaki zapisał sam Word.
* OpenDocument: przypisy i komentarze umieszczane po tekście głównym.
* Tytuł i autor pobierane z metadanych dokumentu w plikach Word, PowerPoint, OpenDocument, RTF, Markdown i reStructuredText.
* Komiksy: tytuł, scenarzysta, typy stron i zakładki z pliku ComicInfo.xml.
* FB2: nagłówki, spis treści i osobne wersy w utworach poetyckich.
* Obrazy w książkach MOBI, KF8 i spakowanych książkach DAISY można zapisywać, a ich tekst odczytywać za pomocą OCR.
* Wzory matematyczne zapisane między znakami dolara w dokumentach Markdown.
* Dyrektywy Sphinx w dokumentach reStructuredText.
* Obrazy bez opisu są oznaczane jako [Obraz].

##### iOS i Android
* Pozycję Język w Ustawieniach.
* Informacje o dokumencie pokazują postęp czytania, a w audiobookach także liczbę plików i łączny czas trwania.
* Tryb tekstowy jest zapamiętywany.
* Możliwość nieprzerwanego czytania dalej po znalezieniu tekstu funkcją Znajdź.
* iOS: tryb tekstowy przebudowany z myślą o VoiceOver. Czytaj wszystko obejmuje całą książkę, pokrętłem można dotrzeć do całej treści, listy i tabele są prawdziwymi listami i tabelami, przesunięcia trzema palcami zmieniają strony, a stuknięcie trzema palcami podaje numer strony i procent postępu.
* iOS: osobny głos, tempo i wysokość głosu dla każdej książki, ustawiane na ekranie Synteza mowy dla tej książki.
* iOS: obsługę dokumentów chronionych hasłem.
* iOS: udostępnianie do Paperbacka spakowanych książek DAISY i audiobooków MP3.
* iOS: wyłącznik czasowy zatrzymuje także audiobooki.
* iOS: tłumaczenie słowackie i ukraińskie.
* Android: zmiany tempa i wysokości głosu obowiązują już w czytanym akapicie i działają także z domyślnym silnikiem systemowym.
* Android: działanie na urządzeniach x86_64.

##### macOS
* Aplikację uniwersalną, działającą natywnie na procesorach Intel i Apple Silicon.
* Narzędzie pb jest dołączone do aplikacji.

##### pb
* Konwersję wybranych stron, całego folderu, listy plików (`--files-from`) albo dokumentu z odnośnika.

#### Zmieniono
* Pasek menu ma nowy układ, podzielony na osiem menu.
* Pasek stanu podaje „Postęp” zamiast „Czytanie”.
* Polecenia z menu informują, co zrobiły, a ich komunikat nie ginie już przy zamykaniu menu.
* Aktualizacja zamyka Paperbacka w zwykły sposób i przywraca go potem na pierwszy plan.
* Ogromne pliki tekstowe otwierają się, zużywając ułamek dotychczasowej pamięci, a limit 4 GB został zniesiony.
* Konwersja plików MOBI, Word i HTML, funkcja Znajdź wszystkie oraz wyszukiwanie w dialogu Wszystkie dokumenty działają szybciej.
* Plik wykonywalny dla systemu Windows jest mniejszy o 3 MB.

#### Naprawiono

##### Ogólne
* Skróty ze znakami interpunkcyjnymi w układach klawiatury, w których wymagają one klawisza Shift. Dialog Dostosuj skróty klawiszowe oznacza teraz skróty, których nie da się wpisać w bieżącym układzie.
* Fokus wraca do dokumentu po użyciu skrótu `Win+D`.
* Awarie przy otwieraniu zakładek nowego dokumentu, w funkcji Znajdź wszystkie oraz przy niektórych uszkodzonych plikach MOBI.
* Znajdź z wyrażeniem regularnym zaznacza całe dopasowanie.
* Pasek stanu audiobooka nie przeskakuje już między postępem nagrania a postępem tekstu.
* Liczba słów obejmuje tekst rozpoznany przez OCR.
* Paperback nie informuje już o obrazie samej zeskanowanej strony.
* Opcja PATH w instalatorze.
* Aktualizacja w systemie Linux znajduje pobrane pliki, a wersja AppImage aktualizuje się jako AppImage.
* Wiersz komentarza w plikach Word i OpenDocument jest tłumaczony.

##### Dokumenty
* Pliki Windows Write, które otwierały się jako dane binarne.
* PDF: tekst powtarzany na granicach stron w otagowanych plikach PDF, drugie kolumny odczytywane przed pierwszymi, gubione spacje i dywizy na końcach wierszy, tekst w czcionkach Type 3 oraz kropki wypełniające wiersze spisu treści.
* RTF: końce wierszy zapisane samym znakiem CR, listy wypunktowane myślnikami, tekst przed pierwszym akapitem, tekst ze znakami diakrytycznymi i tekst CJK, tekst gubiony po ukośniku odwrotnym poprzedzonym znakiem ucieczki oraz pliki RTF zapisane z rozszerzeniem `.doc`.
* Pliki Word i PowerPoint z uszkodzoną strukturą, które Word mimo to otwiera.
* Tekst w śledzonych zmianach, polach i komórkach tabel w dokumentach Word.
* Odnośniki w prezentacjach PowerPoint, slajdy bez tekstu oraz emoji.
* Znaki `<` i `&` w komórkach tabel plików Word, PowerPoint i OpenDocument.
* Chronione hasłem pliki OpenDocument z aktualnej wersji LibreOffice.
* Pliki CHM są odczytywane zgodnie z ich stroną kodową, a pliki HTML i DAISY zgodnie z zadeklarowanym kodowaniem.
* Spakowane książki DAISY z odwołaniami zapisanymi niewłaściwą wielkością liter oraz książki DAISY 2.02, z których odczytywana była tylko pierwsza fraza sekcji.
* Strony podręcznika systemowego przekierowujące poleceniem `.so`.
* Blok metadanych (front matter) w dokumentach Markdown nie jest już odczytywany jako tekst.

##### macOS
* Przechodzenie na początek wiersza, aktywowanie elementów klawiaturą i komunikaty o kopiowaniu.
* Polecenie menu kontekstowego w VoiceOver otwiera własne menu kontekstowe Paperbacka.
* VoiceOver nie odczytuje już nazwy pozycji menu przy każdym użyciu jej skrótu, więc nie zagłusza wyniku polecenia.

##### iOS i Android
* iOS: system nie przerywa już uruchamiania aplikacji podczas przywracania dużych książek.
* iOS: aplikacja otwiera się na ostatnio czytanej karcie, zamknięcie karty nie powoduje już czytania poprzedniej książki, a Ostatnie dokumenty zachowują swoją kolejność.
* iOS: audiobooki nie są już ponownie rozpakowywane przy każdym uruchomieniu.
* iOS: reguły słownika mowy z wyrażeniami regularnymi przyjmują `\1`.
* Android: czytanie na głos dokumentów chronionych hasłem.
* Android: przycisk przejścia wstecz na pasku czytania nie odczytuje już ponownie pierwszego akapitu na początku dokumentu, a przewijanie w trybie tekstowym nie odskakuje.
* Android: mniejsze zużycie baterii podczas czytania i gdy czytanie jest wstrzymane.

### Wersja 1.0

Wersja 1.0 to pierwsze wydanie na wszystkich pięciu platformach: Windows, macOS, Linux, iOS i Android, a aplikacje na iOS i Androida są dostępne w App Store i Google Play.

#### Dodano

##### Ogólne
* Obsługę systemu Linux w postaci pliku AppImage albo archiwum tar.gz, wraz z integracją ze środowiskiem graficznym, dzięki której dokumenty otwierają się z menedżera plików.
* Skrót `Alt+F9` ustawia początek zaznaczenia, `Alt+F10` kopiuje tekst od tego miejsca do bieżącej pozycji, a `Alt+Shift+F9` przenosi z powrotem do znacznika. Pozwala to kopiować długie fragmenty bez zaznaczania ich strzałkami z Shiftem. Wszystkie trzy polecenia znajdują się w menu Narzędzia > Zaznacz i kopiuj.
* Skrót `=` podaje teraz oprócz procentu także numer strony, na przykład „15%, strona 30”, a w dokumentach bez numerów stron działa jak dotychczas.
* Okno O programie pokazuje teraz licencję Paperbacka oraz wszystkich tłumaczy.
* Tłumaczenie ukraińskie.

##### Nowe formaty
* Archiwa komiksów (`.cbz`).
* Audiobooki M4B, podzielone na rozdziały.
* Strony podręcznika systemowego, zarówno `man`, jak i `mdoc` z BSD, spakowane gzipem lub nie.
* Audiobooki MP3, dzielone na rozdziały, jeśli plik je zawiera.
* Dokumenty reStructuredText.
* Pliki Windows Write (`.wri`).
* Pliki WinHelp (`.hlp`).
* Dokumenty Word 6 i Word 95.

##### OCR
* Zeskanowane strony plików PDF można teraz rozpoznać mechanizmem OCR wbudowanym w systemy Windows i macOS. Naciśnij `Enter` na zeskanowanej stronie, aby ją rozpoznać, albo użyj funkcji Zbiorcze OCR (`Ctrl+Shift+O`) dla zakresu stron.

##### Nawigacja
* Wzory MathML w dokumentach EPUB i HTML są przedstawiane w zapisie AsciiMath przy użyciu MathCAT. Klawisze `M` i `Shift+M` służą do przechodzenia między wzorami, a `Enter` lub `Spacja` otwiera oryginalny MathML w Widoku wzoru.
* Przycisk Znajdź wszystkie w oknie dialogowym Znajdź. Wyświetla listę wszystkich wierszy z dopasowaniem, z której można przejść prosto do wybranego wiersza.
* Widoki Tabele, Listy i Strony na Liście elementów (`F7`).
* Polecenia Przejdź do wiersza, Przejdź do strony i Przejdź do procentu przyjmują teraz zapis `+n` i `-n`, który przenosi względem bieżącej pozycji.
* Książki EPUB, MOBI i CHM bez własnych nagłówków pozwalają teraz nawigować po nagłówkach na podstawie swojego spisu treści.
* Książki KF8 (AZW3) obsługują teraz nawigację po sekcjach.
* Strony plików EPUB zawierające tylko obraz pokazują teraz wiersz z tym obrazem, więc można się na nich zatrzymać, zamiast przeskakiwać je od razu.

##### Audiobooki
* Regulację szybkości odtwarzania w zakresie od połowy do trzykrotności tempa oryginalnego nagrania. Służą do tego skróty `Ctrl+Shift+.` i `Ctrl+Shift+,` oraz menu Narzędzia.
* Zakładki i notatki w książkach zawierających tylko dźwięk zapamiętują teraz dokładną pozycję czasową w nagraniu.
* Przechodzenie między poprzednimi i następnymi pozycjami (`Alt+Strzałka w lewo` i `Alt+Strzałka w prawo`) działa teraz w audiobookach.
* Postęp w audiobooku jest teraz mierzony na podstawie nagrania, więc polecenie Przejdź do procentu i pasek stanu pokazują rzeczywisty postęp odtwarzania.

##### Ostatnie dokumenty
* Pozycję Wyczyść listę ostatnich dokumentów w podmenu Ostatnie dokumenty.

##### Dokumenty PDF
* Ustawienie, które zachowuje każdy wiersz pliku PDF osobno, zamiast łączyć je w akapity.
* Paperback informuje teraz o obrazach i rysunkach w plikach PDF.
* W plikach PDF zawierających strukturę odczytu, lecz bez tagów dla obrazów, Paperback informuje teraz także o tych obrazach, zamiast całkowicie pomijać je w książce.

##### Widok WWW
* W Widoku WWW można teraz otworzyć każdy dokument, nie tylko EPUB, HTML i Markdown.

##### Czytelność
* Nagłówki są teraz wyświetlane w rozmiarze odpowiadającym ich poziomowi, a obrazy i tabele są wyraźnie oddzielone od otaczającego tekstu.

##### pb
* Polecenie `pb --list-formats` wypisuje każdy format, który pb potrafi odczytać.
* pb podaje teraz, którego pliku nie udało się odczytać i dlaczego.

#### Naprawiono

##### Ogólne
* Książka otwarta ponownie przy uruchamianiu programu jest teraz od razu odczytywana. Nie trzeba jej już zamykać i otwierać ponownie, by rozpoczęło się czytanie.
* Z listy Wszystkie dokumenty można teraz usunąć dokument, którego plik zniknął. Wcześniej pozostawał na liście mimo wielokrotnego potwierdzania usunięcia.
* Naprawiono awarię przy zamykaniu Paperbacka.
* Zamknięcie Paperbacka od razu ukrywa teraz okno, zamiast zostawiać je na ekranie na czas zapisywania.
* Duże książki z niewielką ilością formatowania otwierają się teraz w czasie o około połowę krótszym.
* Komunikaty wywoływane z menu, takie jak „Ten dokument nie zawiera dźwięku”, nie są już przerywane przez czytnik ekranu, zanim zdążysz je usłyszeć.
* Otwarcie dokumentu nie zostawia już włączonej pozycji Otwórz ponownie ostatnio zamknięty, kiedy nie ma czego otwierać ponownie.
* Paperback nie ponawia już prób otwarcia brakujących dokumentów z listy ostatnich i ogranicza liczbę przechowywanych ostatnich dokumentów.
* Stary plik ustawień INI jest teraz usuwany po przeniesieniu zapisanych w nim ustawień do nowego formatu.
* Przetłumaczono tytuły okien dialogowych czcionki i koloru, a w wersji wietnamskiej także menu Eksportuj jako.
* Po aktualizacji ponownie uruchomione okno pojawia się teraz na wierzchu, zamiast czekać za wszystkimi innymi oknami w Alt+Tab.
* Zawijanie wierszy działa teraz od razu w dużych dokumentach, bez ponownego wczytywania całości.

##### Nawigacja
* Skrót `Alt+Strzałka w lewo` wraca teraz do miejsca, z którego nastąpił skok, a nie do starszej pozycji.
* Dźwięki zakładek odtwarzają się teraz tylko przy przejściu przez zakładkę, a nie przy wejściu na wiersz, w którym się ona znajduje.
* Zamknięcie Spisu treści, Listy elementów i okien dialogowych Przejdź przenosi teraz od razu do docelowego wiersza, bez wysłuchiwania, jak czytnik ekranu ponownie odczytuje całe okno.
* Polecenia Przejdź do wiersza, Przejdź do strony i Przejdź do procentu odrzucają teraz liczby wychodzące poza dokument, zamiast po cichu przenosić w inne miejsce.
* NVDA nie przerywa już komunikatu, gdy dokument nie zawiera stron.
* Naciśnięcie OK w Spisie treści bez zmiany zaznaczenia przenosi teraz do pozycji, która była już zaznaczona.
* Spis treści, Lista elementów i lista zakładek nie zwalniają już ani nie zawieszają się w książkach z tysiącami pozycji.
* Strzałki w górę i w dół pamiętają teraz kolumnę osobno dla każdego dokumentu, zamiast przenosić ją przy zmianie karty.

##### Audiobooki
* Odtwarzanie dźwięku używa teraz w systemie macOS skrótu `Control+Spacja`, ponieważ `Command+Spacja` należy do Spotlighta.

##### Dokumenty PDF
* Naprawiono odczytywanie plików PDF wyeksportowanych z Apple Pages jako zwykłego tekstu, bez nagłówków i list, z którymi zostały zapisane.
* Naprawiono błąd, przez który akapity i nagłówki PDF były dzielone na końcu każdego wiersza, a słowa rozdzielane przy spacjach.
* Naprawiono zlepianie numerowanych nagłówków PDF w jeden nagłówek.
* Naprawiono błąd, przez który pliki PDF otwierały się jako puste, gdy ich drzewo struktury nie prowadziło do żadnego tekstu.
* Wiersze złożone czcionką o stałej szerokości znaku, na przykład kod, nie są już łączone w akapity.
* Nagłówki i stopki stron nie są już odczytywane na każdej stronie nieotagowanych plików PDF.
* Pliki PDF, które tagują nagłówki i stopki stron jako zwykły tekst, nie powtarzają już tytułu i numeru strony między dwoma akapitami na każdej stronie.
* Pliki PDF pokazują teraz swój prawdziwy tytuł, a nie nazwę pliku.

##### Książki MOBI/AZW3
* Duże książki MOBI nie wyczerpują już pamięci i nie są już obcinane po 20 MB.
* Książki MOBI i AZW3 otwierają się teraz znacznie szybciej.
* Naprawiono utratę listy rozdziałów w książkach MOBI.
* Naprawiono nieczytelny tekst w miejscach, w których książki MOBI przechodzą z jednego rekordu do następnego.

##### Widok WWW
* Widok WWW nie wczytuje już naraz całej ogromnej książki.
* Widok WWW pokazuje teraz dokumenty w całości, kiedy czytnik pokazuje je w całości, a nie tylko ich fragment.

##### Inne formaty
* Książki FictionBook (.fb2) zapisane w kodowaniu windows-1251, czyli większość z nich, otwierają się teraz, a nie kończą się błędem odczytu.
* Książki FictionBook używające przestrzeni nazw albo encji HTML, których nigdy nie zadeklarowały, otwierają się teraz, a nie są odrzucane jako uszkodzone.
* Książki w starszych kodowaniach otwierają się teraz znacznie szybciej.
* Naprawiono błąd, przez który niektóre chińskie pliki tekstowe otwierały się jako nieczytelny tekst.
* Pliki OpenDocument chronione hasłem pytają teraz o hasło, a nie są zgłaszane jako uszkodzone.
* Starsze pliki PowerPoint chronione hasłem otwierają się teraz, a slajdy starszych prezentacji PowerPoint nie tracą już tekstu.
* Pliki zwykłego tekstu zapisane z rozszerzeniem `.rtf` otwierają się teraz jako tekst, a nie kończą się błędem.
* Słowa sterujące RTF nie pojawiają się już jako tekst.

#### iOS i Android

Aplikacje na iOS i Androida otwierają każdy format, który obsługuje wersja na komputery, a poza tym mają:

* Czytanie na głos z wyborem głosu, tempa i wysokości głosu, regulacją tempa mowy wprost na pasku czytania oraz opcjonalną przerwą między akapitami.
* Odtwarzanie audiobooków DAISY, M4B i MP3, które działa dalej w tle i z ekranu blokady.
* Nawigację po nagłówkach, stronach, odnośnikach, tabelach, listach i innych elementach z paska czytania, a także Spis treści i Znajdź.
* Wyłącznik czasowy, liczbę słów i eksport dokumentu, a na iOS także słownik mowy. Na iOS eksport odbywa się przez systemowy panel udostępniania, więc książkę można przekazać do innej aplikacji albo zapisać w aplikacji Pliki, w innym formacie lub bez zmian.
* Opcje rozmiaru tekstu, odstępów i wysokiego kontrastu tekstu.
* Skróty klawiszowe zgodne z wersją na komputery.

### Wersja 0.9.2
* Audiobooki nie każą już czytnikowi ekranu odczytywać ciągu spacji, kiedy przejdziesz do pola tekstowego.
* Audiobooki podają teraz nazwę pliku, kiedy przechodzisz między nimi po sekcjach.
* Audiobooki pokazują teraz swoją prawdziwą długość, zamiast twierdzić, że każdy plik trwa 24 godziny.
* Zamknięcie widoku WWW klawiszem Escape nie wyświetla już komunikatu diagnostycznego, kiedy wcześniej otworzyłeś w nim odsyłacz.
* Kopiowanie po zaznaczeniu wszystkiego daje teraz cały dokument, a nie tylko tę jego część, która jest właśnie wczytana.
* Wyszukiwanie przenosi teraz od razu do znalezionego wiersza, bez wysłuchiwania, jak czytnik ekranu ponownie odczytuje całe okno przy powrocie do książki.
* Naprawiono otwieranie plików EPUB z pozostawionym blokiem ZIP64, które kończyło się komunikatem „Invalid local file header”.
* Naprawiono wracanie długich dokumentów na początek, kiedy czytnik ekranu czytał je ciągiem.
* Odsyłacze w widoku WWW prowadzą teraz do wskazanej sekcji, zamiast kończyć się komunikatem „Nie znaleziono pliku”.
* Automatyczny komunikat o przeładowaniu dokumentu nie przerywa już czytnikowi ekranu w połowie zdania, a czeka, aż skończy wypowiedź.
* Na karcie Ogólne w oknie ustawień tabulator przechodzi teraz przez opcje w kolejności, w jakiej są widoczne na ekranie, a kanał aktualizacji następuje bezpośrednio po opcji sprawdzania aktualizacji.
* Windows pokazuje teraz zawsze „Paperback” w menu Otwórz za pomocą, a nie pełne hasło programu.
* Licznik słów oraz informacje o dokumencie pokazują teraz, ile plików zawiera audiobook i jak długo trwa w całości.

### Wersja 0.9.1
* Dźwięki zakładek i notatek odtwarzają się teraz w systemie macOS.
* Książki DAISY odtwarzają teraz dźwięk w systemie macOS, zamiast otwierać się i odmierzać czas w ciszy.
* Naprawiono znikanie z dokumentów RTF cudzysłowów drukarskich, myślników i podobnych znaków, które przy okazji zlepiały ze sobą otaczające wyrazy.
* Naprawiono wyciekanie surowych danych obrazów RTF do treści dokumentu w postaci nieczytelnego tekstu.
* Naprawiono pozostawanie nieaktualnych pozycji w podmenu Ostatnie dokumenty, dopóki coś innego nie zbudowało go od nowa.
* Litery dostępu wróciły do wszystkich tłumaczeń, więc rosyjskie menu znów mają dostęp z klawiatury.
* Duże dokumenty CHM otwierają się teraz do siedmiu razy szybciej.
* Otwierane dokumenty są teraz zgłaszane systemowi Windows, więc pojawiają się na liście szybkiego dostępu na pasku zadań i wśród ostatnich elementów w menu Start.
* Pozycja Opcje została przemianowana na Ustawienia, spójnie z aplikacjami mobilnymi, a w systemie macOS zgodnie z konwencją platformy.
* Paperback pamięta teraz między uruchomieniami położenie i rozmiar okna oraz to, czy było zmaksymalizowane.
* Formy mnogie są teraz tłumaczone, więc komunikaty podające liczby czytają się poprawnie w językach, które potrzebują więcej niż jednej formy.
* Wybranie pliku ncc.html książki DAISY otwiera teraz cały audiobook, a nie tylko jego tekst.
* Nazwy akcji w dialogu Dostosuj skróty klawiszowe można teraz tłumaczyć.
* Tytuł dokumentu jest teraz pierwszy na pasku tytułu, więc otwarte książki da się rozróżnić na pasku zadań i w oknie Alt+Tab.
* Dialog aktualizacji jest teraz przetłumaczony.

### Wersja 0.9.0

#### Dodano

##### Ogólne
* Narzędzie wiersza poleceń o nazwie pb, które szybko przekształca dowolny format obsługiwany przez Paperbacka na HTML, Markdown albo zwykły tekst.
* Opcję ponownego wczytywania dokumentów zmienionych na dysku przez inne programy.
* Opcję Wyświetl źródło, która otwiera źródło dokumentu w nowej karcie. Jest przydatna na przykład przy edytowaniu plików Markdown.
* Tekst dokumentu jest teraz dzielony na strony, dzięki czemu książki liczące dziesiątki milionów słów wczytują się w kilka sekund. Prosimy o zgłaszanie wszelkich nieprawidłowości związanych z tą zmianą.

##### Obsługa platform
* Obsługę systemu Windows na procesorach ARM64!
* Natywną obsługę systemu macOS!
* Przełącznik trybu pełnoekranowego.

##### Dialog Wszystkie dokumenty
* Przycisk Zlokalizuj, który pozwala znaleźć brakujące książki po zmianie ich ścieżki.
* Filtr statusu i pasek statusu, dzięki którym można filtrować dokumenty według statusu oraz sprawdzić, ile dokumentów jest wyświetlanych i zaznaczonych.
* Skrót `Ctrl+Shift+A`, który odznacza wszystkie dokumenty.

##### Opcje i czytelność
* Kartę czytelności z następującymi opcjami:
    * zawijanie wierszy (przeniesione z karty ogólnej),
    * wyświetlanie tabel w treści (nowość w tym wydaniu, opis poniżej),
    * czcionka,
    * kolor tła,
    * odstęp między wierszami,
    * odstęp między akapitami,
    * odstęp między literami,
    * wyrównanie tekstu.
* Pozycję menu dla zawijania wierszy oraz przypisany do niej skrót klawiszowy.
* Przełącznik sposobu wyświetlania tabel oraz ujednolicony wygląd tabel we wszystkich dokumentach.

##### Nawigacja
* Obsługę nawigacji po kontenerach.
* Opcję automatycznego przenoszenia kursora na początek wiersza przy przechodzeniu między wierszami, podobnie jak w trybie przeglądania w czytnikach ekranu.
* Skrót klawiszowy ze znakiem równości, który odczytuje bieżącą pozycję procentową w dokumencie.

##### Zakładki
* Zakładki tymczasowe: można mieć jedną na dokument i zostaje ona zapamiętana między uruchomieniami. Ukośnik ustawia zakładkę, a ukośnik odwrotny przenosi do niej.

##### Liczba słów
* Szacowany czas czytania w dialogu liczby słów oraz możliwość ustawienia własnej szybkości czytania, dzięki której ta informacja staje się naprawdę użyteczna.
* Gdy przy otwieraniu dialogu liczby słów aktywne jest zaznaczenie, pokazywana jest też liczba zaznaczonych słów.

##### Skróty klawiszowe
* Możliwość dostosowania każdego skrótu klawiszowego w aplikacji za pomocą prostego dialogu.
* Konfigurowalny skrót klawiszowy przywracający Paperbacka z zasobnika systemowego.

##### Języki
* Holenderski, fiński i polski.

##### Eksport
* Rozszerzono pozycję menu eksportu, aby umożliwić eksport do HTML i Markdown, obok zwykłego tekstu.

##### Aktualizator
* Przycisk anulowania w dialogu trwającej aktualizacji.
* Aktualizator sprawdza teraz, czy w pobrany plik nikt nie ingerował.

##### Widok WWW
* Widok WWW otwiera się teraz na bieżącej pozycji czytania.

##### Książki DAISY
* Obsługę książek DAISY 2.0.
* Obsługę odtwarzania dźwięku w formacie DAISY 2.02.

##### Audiobooki
* Możliwość odtwarzania audiobooków. Obsługiwane są audiobooki DAISY, również z tekstem, oraz archiwa ZIP z plikami dźwiękowymi.
* Skróty klawiszowe i pozycje menu do odtwarzania i wstrzymywania narracji, przewijania w przód i w tył oraz zmiany skoku przewijania.
* Opcje synchronizacji kursora czytania z odtwarzanym dźwiękiem, ustawienia skoku przewijania oraz wyboru, czy przewijanie poza koniec rozdziału przenosi do następnego.

##### Dokumenty CHM
* Obsługę list, elementów list, rysunków i obrazów.

##### PowerPoint
* Dokumenty PowerPoint obsługują teraz tabele.

#### Naprawiono

##### Ogólne
* Dokumenty zapisane w starszych kodowaniach chińskich, japońskich i koreańskich, takich jak GBK, Big5 i Shift_JIS, wyświetlają się teraz poprawnie, a nie jako ciąg nieczytelnych znaków.
* Polecenie „Otwórz ponownie ostatnio zamknięty”, które próbowało otwierać dołączony plik pomocy.
* Wybrana karta nie otrzymywała poprawnie fokusa po ponownym uruchomieniu Paperbacka.
* Obsługę plików na dyskach sieciowych Windows: polecenie pokazania pliku w folderze prawidłowo wskazuje teraz plik na dysku sieciowym, a ścieżki nie zawierają już dziwnych znaków.
* Pliki .paperback nie są już wczytywane samoczynnie przy przywracaniu dokumentów. Zamiast tego po znalezieniu takiego pliku pojawia się pytanie o potwierdzenie.
* Polecenie otwarcia folderu zawierającego wskazuje teraz dany plik w Eksploratorze.
* Otwarcie pliku pomocy uwzględnia teraz wybrany język.
* Interfejs Paperbacka skaluje się teraz poprawnie na ekranach o dużej gęstości pikseli.
* Menu aktualizuje się teraz prawidłowo, a fokus przenosi się na kontrolkę tekstu przy otwieraniu pomocy w Paperbacku.
* Zastosowano znacznie bezpieczniejszą metodę komunikacji między procesami w systemie Windows.
* Tytuł aktywnego dokumentu jest teraz odczytywany przy przechodzeniu między kartami.
* Zmniejszono zużycie pamięci przy dużych dokumentach przez zmniejszenie o połowę wewnętrznych tablic indeksu znaków.

##### Dialog Wszystkie dokumenty
* Klawisz Escape nie zamykał dialogów Informacje o dokumencie i Wszystkie dokumenty.
* Pasek tytułu nie aktualizował się po zamknięciu dokumentu z dialogu Wszystkie dokumenty.
* Plik readme.html nie będzie już dodawany do listy wszystkich dokumentów po otwarciu skrótem Shift+F1.
* Usunięcie dokumentu z dialogu ostatnich dokumentów zamyka teraz również jego aktywną kartę.
* Filtr wyszukiwania jest teraz zachowywany po usunięciu dokumentu.

##### Nawigacja
* Odczytywanie nieprawidłowego tekstu wiersza przy nawigacji po stronach w niektórych sytuacjach.
* Ustawianie kursora w niewłaściwym miejscu przez polecenia Przejdź do wiersza, Przejdź do strony i Przejdź do procentu w dużych dokumentach.
* Nieuwzględnianie wczytanego fragmentu dokumentu przez polecenia Znajdź i Znajdź następne w dużych dokumentach.

##### Zakładki
* Dźwięki zakładek i notatek odtwarzają się teraz wyłącznie przy przejściu przez słowo, które je zawiera.

##### Czytelność
* Przeskok na początek dokumentu przy włączaniu zawijania wierszy.

##### Widok WWW
* Okna Widoku WWW nie dało się rozciągnąć, a otwierało się w bardzo małym rozmiarze.
* Obrazy wyświetlają się teraz poprawnie w osadzonym Widoku WWW.

##### Aktualizator
* Aktualizator pokazuje teraz poprawnie treść znaczników kodu w informacjach o wydaniu.

##### Książki DAISY
* Nieprawidłowe informacje na pasku statusu przy książkach DAISY.
* Wczytywanie książek DAISY z błędnymi deklaracjami kodowania.

##### Dokumenty RTF
* Przetwarzanie dokumentów RTF ze znakami spoza alfabetu łacińskiego.
* Grupy `\pict` w RTF, dzięki czemu dane osadzonych obrazów nie trafiają już do tekstu dokumentu.

##### Książki Mobi/AZW3
* Kotwice pozycji w pliku (filepos) w książkach Mobi, które rozrywały znaczniki HTML i wstawiały śmieci do tekstu książki.
* Odnośniki w starszych książkach Mobi.
* Znacznie ulepszono przetwarzanie plików AZW3.

##### Dokumenty Word
* Dokumenty Word z nazwami stylów zależnymi od języka, w których nagłówki nie wyświetlały się poprawnie.

##### Dokumenty HTML/XHTML
* Elementy HTML o nazwach dl, dt i dd, które nie powodowały podziału wiersza w dokumentach XHTML.

##### Dokumenty PDF
* Paperback wraca teraz do zwykłego wyodrębniania tekstu w przypadku błędnie otagowanych plików PDF.
* Dokumenty PDF zawierające znaki sterujące w tytułach lub zakładkach nie powodują już awarii Paperbacka przy otwieraniu.

### Wersja 0.8.5
* Dodano obsługę stron w książkach EPUB.
* Dodano obsługę zaszyfrowanych dokumentów Microsoft Office. Obecnie obsługiwane są starsze dokumenty Word, nowoczesne dokumenty Word i nowoczesne prezentacje PowerPoint; obsługa starszych prezentacji PowerPoint jest planowana.
* Dodano obsługę starszych dokumentów Microsoft Word (*.doc)!
* Dodano obsługę starszych prezentacji PowerPoint (*.ppt)!
* Dodano obsługę książek MOBI i AZW3!
* Dodano obsługę tagowanych plików PDF!
* Dodano skrót Ctrl+Q do zakończenia aplikacji.
* Dodano obsługę spakowanych książek z Bookshare (zarówno DAISY, jak i Word)!
* Tekst alternatywny osadzonych obrazów powinien być teraz poprawnie pokazywany.
* Dokumenty CHM prawidłowo obsługują teraz nawigację po odnośnikach wewnętrznych.
* Naprawiono przesunięcie o 1 przy poleceniu Przejdź do strony.
* Naprawiono brak możliwości zamknięcia dialogu Otwórz jako klawiszem Escape.
* Naprawiono niewyświetlanie menu kontekstowego czytnika po kliknięciu prawym przyciskiem myszy albo użyciu klawisza Aplikacje.
* Naprawiono sytuację, w której podczas otwierania dokumentów z wiersza poleceń fokus czasami trafiał do niewłaściwego dokumentu.
* Pliki PDF zawierające wyłącznie obrazy są ponownie wykrywane i aplikacja informuje o ich istnieniu.
* Można teraz nawigować po obrazach i rysunkach odpowiednio za pomocą `G`/`Shift+G` oraz `F`/`Shift+F`.
* Paperback respektuje teraz ustawienie ciemnego trybu aplikacji.
* Usunięto obsługę DAISY XML, ponieważ nie jest już potrzebna.
* W drzewie Spisu treści przywrócono natywną nawigację Win32 po pierwszych literach.
* Dialog błędu wczytywania pokazuje teraz bardziej szczegółowe komunikaty.
* Widok WWW otwiera się teraz znacznie szybciej i płynniej.

### Wersja 0.8.2
* Dodano obsługę stron w dokumentach RTF!
* Naprawiono błąd, przez który otwarcie Widoku WWW w plikach EPUB zawierających odnośniki zewnętrzne automatycznie je aktywowało.
* Naprawiono błąd, przez który parser RTF w rzadkich przypadkach nie dodawał spacji między słowami.
* Naprawiono dzielenie akapitów na wiele krótkich wierszy w niektórych dokumentach PDF.
* Dokumenty PDF mają teraz podstawową obsługę nawigacji po odnośnikach i nagłówkach!
* Tabulatory i znaki końca wiersza w RTF są teraz renderowane dokładnie tak, jak występują w dokumencie.
* Przywrócono sprawdzoną bibliotekę pdfium do parsowania plików PDF, dzięki czemu renderowanie PDF jest ponownie znacznie bardziej niezawodne.

### Wersja 0.8.1
* Dodano skrót Ctrl+Shift+T do ponownego otwarcia ostatnio zamkniętego dokumentu.
* Dialog Wszystkie dokumenty obsługuje teraz wybór wielu dokumentów do jednoczesnego otwarcia.
* Naprawiono kilka błędów w parserze RTF.
* Naprawiono uszkadzanie ścieżek plików zawierających znaki spoza ASCII (na przykład bośniackie š, č, ć, ž) przy otwieraniu pliku przez drugą instancję Paperbacka.
* Naprawiono odczytywanie tekstu z PDF w niewłaściwej kolejności oraz błędne odstępy wokół słów pisanych wielkimi literami.
* Naprawiono powolne wczytywanie dużych dokumentów.
* Naprawiono lokalizację przycisków Tak/Nie w dialogach potwierdzenia.

### Wersja 0.8.0
* Dodano tłumaczenia na japoński, chiński uproszczony i wietnamski!
* Dodano automatyczny aktualizator, który zastępuje obecnie zainstalowaną wersję Paperbacka, zamiast tylko pobierać nową wersję!
* Dodano opcjonalną informację dźwiękową przy dotarciu do zakładki lub notatki. Dziękujemy Andre Louisowi za dźwięki!
* Dodano obsługę dokumentów RTF!
* Dodano obsługę dokumentów DAISY XML.
* Dodano obsługę płaskich plików tekstowych OpenDocument!
* Dodano obsługę płaskich prezentacji OpenDocument!
* Dodano obsługę separatorów z użyciem `S` i `Shift+S`.
* Każde przesunięcie o więcej niż 300 znaków jest teraz automatycznie dodawane do historii nawigacji.
* Naprawiono przywracanie okna Paperbacka z zasobnika systemowego.
* Naprawiono pokazywanie surowego tekstu zamiast wyrenderowanego HTML w Widoku WWW dla dokumentów Markdown.
* Naprawiono nieprawidłowe renderowanie tabel w plikach Markdown.
* Pliki PDF zawierające wyłącznie obrazy wyświetlają teraz ostrzeżenie przy próbie wczytania.
* Poprawnie osadzono informacje o wersji w pliku wykonywalnym Paperbacka.
* Podzielono dialog Opcje na karty, aby ułatwić używanie i nawigację.
* Przejście na bibliotekę Hayro do parsowania PDF zwiększyło niezawodność i szybkość oraz zmniejszyło liczbę bibliotek DLL.
* Cała aplikacja została przepisana w Rust. Nowy kod jest bezpieczniejszy, szybciej wczytuje dokumenty i łatwiej go utrzymywać oraz rozwijać.
* Menu kontekstowe kontrolki tekstu z treścią dokumentu zawiera teraz działania specyficzne dla czytnika, zamiast ogólnych pozycji takich jak wytnij i wklej.

### Wersja 0.7.0
* Dodano obsługę tabel w dokumentach opartych na HTML i XHTML! Między tabelami można przechodzić za pomocą `T` i `Shift+T`, a po naciśnięciu `Enter` można wyświetlić tabelę w Widoku WWW.
* Dodano podstawową funkcję renderowania WWW! Naciśnij `Ctrl+Shift+V`, aby otworzyć bieżącą sekcję dokumentu w Widoku WWW; jest to przydatne przy treściach takich jak złożone formatowanie lub przykłady kodu.
* Dodano rosyjskie tłumaczenie. Dziękujemy Ruslanowi Gulmagomedovowi!
* Dodano przycisk Wyczyść wszystko w dialogu Wszystkie dokumenty.
* Kontroler aktualizacji pokazuje teraz informacje o wydaniu, gdy dostępna jest nowa wersja.
* Naprawiono przywracanie okna z zasobnika systemowego.
* Naprawiono tłumaczenia przycisków Tak/Nie w dialogach potwierdzenia.
* Naprawiono wczytywanie konfiguracji podczas uruchamiania jako administrator.
* Naprawiono obsługę komentarzy w dokumentach XML i HTML.
* Naprawiono parsowanie Spisu treści w książkach EPUB 2.
* Naprawiono przechodzenie do następnego elementu o tej samej pierwszej literze w Spisie treści.
* Naprawiono nieprawidłowe ukrywanie dialogu Znajdź podczas używania przycisków następne/poprzednie.
* Naprawiono sytuacje, w których Spis treści w dokumentach EPUB czasami przenosił do niewłaściwego elementu.
* Naprawiono różne problemy z obsługą białych znaków w XML, HTML i znacznikach pre.
* Naprawiono przesunięcie o jeden odnośnik podczas nawigacji po odnośnikach.
* Naprawiono problem z nadmiarowymi białymi znakami na końcach wierszy w niektórych książkach.
* Naprawiono różne problemy parsera.
* Pozycje menu związane z zakładkami oraz Lista elementów są teraz prawidłowo wyłączone, gdy żaden dokument nie jest otwarty.
* Usprawniono obsługę list w różnych formatach dokumentów.
* Usprawniono proces pracy nad tłumaczeniami dla współtwórców.
* Wprowadzono wiele wewnętrznych refaktoryzacji, przenosząc większość logiki aplikacji z C++ do Rusta, aby poprawić wydajność i łatwość utrzymania.

### Wersja 0.6.1
* Dodano obsługę plików PDF chronionych hasłem!
* Dodano bardzo prostą funkcję przechodzenia do poprzedniej/następnej pozycji. Jeśli naciśniesz `Enter` na odnośniku wewnętrznym i kursor zostanie przeniesiony, ta pozycja zostanie zapamiętana i będzie można do niej wracać za pomocą `Alt+Strzałka w lewo`/`Alt+Strzałka w prawo`.
* Dodano Listę elementów! Obecnie pokazuje tylko drzewo wszystkich nagłówków w dokumencie albo listę odnośników, ale w przyszłości planowane jest jej rozszerzenie.
* Dodano opcję uruchamiania Paperbacka w zmaksymalizowanym oknie domyślnie.
* Naprawiono nieprawidłowe działanie odnośników w niektórych dokumentach EPUB.
* Naprawiono parsowanie Spisu treści EPUB zawierającego ścieżki względne.
* Naprawiono brak tytułu lub autora w niektórych dokumentach EPUB.
* Naprawiono nieprawidłowe wyświetlanie tytułów niektórych rozdziałów EPUB w dialogu Spis treści.
* Naprawiono brak możliwości aktywowania przycisków OK/Anuluj w dialogu Spis treści za pomocą spacji.
* Ulepszono obsługę nagłówków w dokumentach Word.
* Teraz otrzymasz informację głosową, jeśli lista ostatnich dokumentów jest pusta, gdy próbujesz otworzyć dialog.

### Wersja 0.6.0
* Do dialogu Opcje dodano nową opcję pokazywania menu Przejdź w dużo bardziej kompaktowej formie. Jest ona domyślnie włączona.
* Dodano opcję zawijania nawigacji po elementach strukturalnych.
* Do menu Narzędzia dodano opcję otwierania folderu zawierającego aktualnie aktywny dokument.
* Dodano prosty, ale skuteczny system aktualizacji.
* Dodano podstawowy Wyłącznik czasowy dostępny skrótem `Ctrl+Shift+S`.
* Dodano obsługę parsowania e-booków FB2!
* Dodano obsługę parsowania prezentacji OpenDocument!
* Dodano obsługę parsowania plików tekstowych OpenDocument!
* Zakładki mogą teraz obejmować cały wiersz albo tylko wskazany tekst. Jeśli podczas dodawania zakładki nic nie jest zaznaczone, działanie pozostaje takie jak przed wersją 0.6 i zakładka obejmuje cały wiersz. Jeśli zaznaczysz tekst, w zakładce znajdzie się tylko ten tekst.
* Zakładki mogą teraz mieć opcjonalne notatki tekstowe. Między zakładkami z notatkami można przechodzić klawiszami `N` i `Shift+N`, a dialog zakładek można otwierać z widokiem wszystkich zakładek, tylko notatek albo tylko zakładek bez notatek za pomocą osobnych skrótów.
* Zakładki w dialogu zakładek nie mają już irytującego prefiksu „zakładka x”.
* Książki EPUB zawierające treść HTML udającą XML są teraz obsługiwane poprawnie.
* Naprawiono wczytywanie dużych dokumentów Markdown.
* Naprawiono aktywowanie przycisku OK po naciśnięciu spacji w widoku drzewa Spisu treści.
* Naprawiono obsługę białych znaków na początku znaczników pre w dokumentach HTML i XHTML.
* Naprawiono sytuacje, w których kontrolka tekstu czasami nie odzyskiwała fokusu po powrocie do okna Paperbacka.
* Naprawiono brak aktualizacji wartości suwaka przez pole tekstowe w dialogu Przejdź do procentu.
* Naprawiono renderowanie własnych identyfikatorów HTML w dokumentach Markdown.
* HTML wewnątrz bloków kodu Markdown jest teraz renderowany poprawnie.
* Jeśli książka jest wczytywana przez parametr wiersza poleceń, gdy działa już istniejąca instancja Paperbacka, nie pojawi się już błąd, jeśli wczytywanie dokumentu trwa dłużej niż 5 sekund.
* Jeśli Paperback działa jako administrator, konfiguracja jest teraz poprawnie wczytywana i zapisywana.
* Można teraz usunąć zakładkę bezpośrednio z dialogu zakładek.
* Można teraz importować i eksportować zakładki oraz pozycję czytania dla konkretnego dokumentu. Wygenerowany plik otrzymuje nazwę dokumentu z rozszerzeniem `.paperback`. Jeśli taki plik zostanie znaleziony w tym samym katalogu podczas wczytywania dokumentu, zostanie wczytany automatycznie. W przeciwnym razie można go zaimportować ręcznie z menu Narzędzia.
* Odnośniki wewnątrz dokumentów są teraz w pełni obsługiwane. Użyj `K` i `Shift+K`, aby przechodzić po nich do przodu i do tyłu, a `Enter`, aby otworzyć albo aktywować odnośnik.
* Wprowadzono wiele wewnętrznych refaktoryzacji, dzięki którym aplikacja jest szybsza, a plik binarny mniejszy.
* Treść Markdown jest teraz wstępnie przetwarzana do zgodności z CommonMark przed renderowaniem.
* Nawigacja po listach i ich elementach jest teraz w pełni obsługiwana. Użyj `L` i `Shift+L`, aby przechodzić po listach, oraz `I` i `Shift+I`, aby przechodzić po elementach listy.
* `Delete na klawiaturze numerycznej` działa teraz przy usuwaniu dokumentów z paska kart, tak samo jak zwykły `Delete`.
* Paperback może teraz opcjonalnie minimalizować się do zasobnika systemowego. Ta opcja jest domyślnie wyłączona, ale po jej włączeniu minimalizacja z menu systemowego przenosi Paperback do zasobnika, skąd można go przywrócić kliknięciem utworzonej ikony.
* Paperback jest teraz w pełni tłumaczalny! Lista obsługiwanych języków jest obecnie dość krótka, ale stale rośnie.
* Paperback ma teraz oficjalną stronę: [paperback.dev](https://paperback.dev)!
* Dokumenty PPTX pokazują teraz podstawowy Spis treści zawierający wszystkie slajdy.
* W dialogu Informacje o dokumencie pokazywana jest teraz pełna ścieżka do otwartego dokumentu.
* Instalator zawiera teraz opcję wyświetlenia pliku readme w przeglądarce po instalacji.
* Lista ostatnich dokumentów została znacznie rozszerzona. Zamiast pokazywać tylko 10 ostatnio otwartych dokumentów, pokazuje teraz konfigurowalną liczbę dokumentów, a pozostałe dokumenty kiedykolwiek otwarte są dostępne w małym dialogu.
* Wprowadzono różne drobne ulepszenia parserów, między innymi dodanie pustego wiersza między slajdami w prezentacjach PPTX, naprawienie obsługi nowych wierszy wewnątrz akapitów w dokumentach Word oraz dodanie punktorów do elementów listy.

### Wersja 0.5.0
* Dodano obsługę dokumentów Microsoft Word!
* Dodano obsługę prezentacji PowerPoint!
* Naprawiono brak wyłączania niektórych pozycji menu, gdy żaden dokument nie jest otwarty.
* Naprawiono orientację suwaka Przejdź do procentu.
* Naprawiono Spis treści w książkach EPUB ze ścieżkami plików kodowanymi jako URL i/lub identyfikatorami fragmentów.
* Naprawiono nietypowe usuwanie białych znaków z nagłówków XHTML.
* Naprawiono obsługę białych znaków wewnątrz zagnieżdżonych znaczników pre w dokumentach HTML.
* Dokumenty HTML i Markdown obsługują teraz funkcję Spisu treści. Po wczytaniu dokumentu HTML/Markdown Paperback zbuduje własny Spis treści na podstawie struktury nagłówków w dokumencie i pokaże go w dialogu `Ctrl+T`.
* Dokumenty HTML mają teraz tytuł ustawiony w znaczniku title, jeśli taki istnieje. W przeciwnym razie nadal używana jest nazwa pliku bez rozszerzenia.
* Zamiast UniversalSpeech używany jest teraz live region do zgłaszania mowy. Dzięki temu wraz z programem nie są już dostarczane biblioteki DLL czytników ekranu, a obsługiwanych jest więcej czytników, na przykład Microsoft Narrator.
* Zmieniono bibliotekę ZIP, aby umożliwić otwieranie szerszego zakresu książek EPUB.
* Dialog pytający, czy chcesz otworzyć dokument jako zwykły tekst, został całkowicie przebudowany i pozwala teraz otworzyć dokument jako zwykły tekst, HTML albo Markdown.
* Dialog Przejdź do procentu zawiera teraz pole tekstowe pozwalające ręcznie wpisać procent, do którego chcesz przejść.
* Parser HTML rozpoznaje teraz `dd`, `dt` i `dl` jako elementy list.
* Spis treści w książkach EPUB jest ponownie zachowywany dokładnie.
* Podczas usuwania pustych wierszy uwzględniana jest teraz nierozdzielająca spacja Unicode.
* Program nie pyta już, jak otworzyć nierozpoznany plik przy każdym jego wczytaniu, a tylko za pierwszym razem.

### Wersja 0.4.1
* Dodano opcjonalną ikonę w menu Start w instalatorze.
* Spis treści powinien być teraz w kilku przypadkach czytelniejszy; na przykład jeśli element podrzędny i nadrzędny mają ten sam tekst w tej samej pozycji, zobaczysz tylko element nadrzędny.
* Naprawiono Spis treści w niektórych dokumentach CHM.
* Naprawiono Spis treści w książkach EPUB 3 ze ścieżkami bezwzględnymi.
* Dokumenty CHM powinny teraz pokazywać tytuł ustawiony w pliku metadanych.

### Wersja 0.4.0
* Dodano obsługę plików CHM!
* Dodano obsługę zakładek! Możesz mieć dowolną liczbę zakładek w dowolnej liczbie dokumentów. Do przodu i do tyłu przechodzisz po nich klawiszami `B` i `Shift+B`, ustawiasz je skrótem `Ctrl+Shift+B`, a dialog przejścia do konkretnej zakładki otwierasz skrótem `Ctrl+B`.
* Dodano instalator obok przenośnego pliku ZIP! Instalator zainstaluje Paperbacka w katalogu Program Files i automatycznie skonfiguruje skojarzenia plików.
* Pliki tekstowe z BOM powinny być teraz poprawnie dekodowane, a BOM nie będzie już pokazywany na początku tekstu.
* Dodano znacznie więcej informacji do paska stanu. Pokazuje on teraz bieżący wiersz, znak i procent czytania.
* Komentarze HTML oraz zawartość znaczników script i style nie są już pokazywane w wyjściu tekstowym.
* Jeśli w wierszu poleceń podasz ścieżkę względną do Paperbacka, zostanie ona teraz poprawnie rozwiązana.
* Przechodzenie procentowe jest teraz obsługiwane przez osobny dialog oparty na suwaku, dostępny skrótem `Ctrl+Shift+G`.
* Dokumenty bez znanych tytułów lub autorów mają teraz zawsze wartość domyślną.
* Logika zapisywania pozycji jest teraz dużo inteligentniejsza i zapisuje na dysk tylko wtedy, gdy jest to naprawdę potrzebne.
* Dokument, który był aktywny podczas zamykania Paperbacka, jest teraz zapamiętywany między uruchomieniami aplikacji.
* Dane wejściowe w dialogach Przejdź do wiersza i Przejdź do strony są teraz bardziej rygorystycznie oczyszczane.
* Naprawiono nawigację po Spisie treści w książkach EPUB 3 ze ścieżkami względnymi w manifestach.

### Wersja 0.3.0
* Naprawiono Spis treści w książkach EPUB z manifestami kodowanymi jako URL.
* Naprawiono nawigację po nagłówkach w dokumentach HTML zawierających wielobajtowe znaki Unicode.
* Naprawiono wysokie użycie CPU w dokumentach z długimi tytułami spowodowane regresją w wxWidgets.
* Naprawiono wczytywanie plików tekstowych UTF-8.
* Naprawiono umieszczanie kursora w niewłaściwej pozycji przez zagnieżdżone elementy Spisu treści w książkach EPUB.
* Naprawiono awarię przy zamykaniu aplikacji w niektórych przypadkach.
* Dodano pole wyboru w dialogu Opcje do włączania lub wyłączania zawijania wierszy!
* Można teraz wspierać rozwój Paperbacka darowizną, przez nową pozycję Wesprzyj w menu Pomoc albo przez odnośnik sponsorowania projektu na dole głównej strony repozytorium GitHub.
* Dokumenty Markdown mają teraz zawsze tytuł, a Paperback powinien być w stanie wczytać praktycznie każdy plik Markdown.
* Dokumenty PDF mają teraz zawsze tytuł, nawet jeśli brakuje go w metadanych.
* Zmieniono bibliotekę PDF na tę używaną w Chromium, co daje znacznie bardziej niezawodne parsowanie PDF.
* W danym momencie może działać tylko jedna instancja Paperbacka. Uruchomienie `paperback.exe` z nazwą pliku, gdy program już działa, otworzy ten dokument w istniejącej instancji.
* Możesz teraz nacisnąć `Delete` na dokumencie w kontrolce kart, aby go zamknąć.

### Wersja 0.2.1
* Dodano całkowitą liczbę stron do etykiety strony w dialogu Przejdź do strony.
* Zezwolono na przechodzenie klawiszem Tab od treści dokumentu do listy otwartych dokumentów.
* Naprawiono sporadyczne otwieranie ostatnich dokumentów przez skróty nagłówków, jeśli było ich wystarczająco dużo.
* Paperback usuwa teraz zbędne miękkie dywizy z wyjścia tekstowego.
* Naprawiono sytuacje, w których nawigacja po nagłówkach czasami ustawiała kursor na niewłaściwym znaku.

### Wersja 0.2.0
* Dodano obsługę dokumentów Markdown!
* Dodano obsługę dokumentów PDF, w tym możliwość nawigacji między stronami!
* Dodano skróty do nawigacji po nagłówkach w treści HTML, w tym w książkach EPUB i dokumentach Markdown. Skróty te zaprojektowano tak, aby działały podobnie do czytnika ekranu.
* Naprawiono wczytywanie książek EPUB z nazwami plików kodowanymi jako URL w manifestach.
* Naprawiono wczytywanie książek EPUB 3 z osadzonym XHTML.
* Komunikat jest teraz wypowiadany, jeśli dokument nie obsługuje Spisu treści lub sekcji; wcześniej pozycje menu były po prostu wyłączane.
* Dodano menu Ostatnie dokumenty! Obecnie przechowuje 10 ostatnio otwartych dokumentów, a naciśnięcie `Enter` na jednym z nich otwiera go do czytania.
* Całkowicie przepisano dialog Znajdź, dzięki czemu jest znacznie prostszy w użyciu, a jednocześnie dodano historię ostatnich 25 wyszukiwań i obsługę wyrażeń regularnych!
* Poprzednio otwarte dokumenty są teraz zapamiętywane między uruchomieniami aplikacji. Można to skonfigurować przez nową pozycję Opcje w menu Narzędzia.
* Dodano `Shift+F1`, aby otwierać plik readme bezpośrednio w Paperbacku.

### Wersja 0.1.0
* Pierwsze wydanie.
