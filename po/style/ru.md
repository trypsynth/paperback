Notes for the machine translator on Russian. Written in English, because the model reads it.

These rules describe the Russian already shipped in `po/ru.po` and `doc/readme-ru.md`, so new strings match it. Where the catalog is silent, they follow the Microsoft Russian Style Guide. When an established term below disagrees with your own preference, use the established term.

## Register and style

- Address the reader as `вы`, never `ты`. Write it in lower case in the middle of a sentence (`Опишите, что вы делали`, `ваш браузер`, `У вас осталось`) and capitalise `Вы` or `Ваш` only at the start of a sentence.
- Leave out a possessive when Russian doesn't need it: "Saves your exact reading position" is `Сохраняет точную позицию чтения`, and "Install it from your package manager" is `Установите его из менеджера пакетов`.
- Give instructions in the polite imperative: `Выберите`, `Введите`, `Нажмите`, `Проверьте`, `Установите`. "Try again" is `Попробуйте снова.`
- "Please": write `Пожалуйста,` (with the comma) only where the English has "Please", as all eight existing strings do. Never add it where the English has none.
- "Are you sure you want to X?" is `Вы действительно хотите X?`, and "Would you like to X?" is `Хотите X?`.
- Menu items and buttons use the perfective infinitive, never the imperative (`Откройте`) or a noun (`Экспорт`): `Открыть документ`, `Закрыть всё`, `Экспортировать в HTML...`, `Проверить обновления`, `Распознать текущую страницу`.
- "Go to X" and "Jump to X" are `Перейти к` with the dative: `Перейти к строке`, `Перейти к закладке`, `Перейти к началу выделения`. The exception is time, which the catalog always writes as `Перейти на время...`. "Go Back" is `Вернуться`, and "Go Forward" is `Перейти вперёд`.
- "Previous X" and "Next X" are `Предыдущий` and `Следующий`, agreeing with the noun: `Предыдущая страница`, `Следующая заметка`, `Следующий заголовок уровня 2`.
- "Toggle X" for an on/off feature is `Включить/выключить X`: `Включить/выключить перенос слов`. "Toggle Bookmark" is `Переключить закладку`.
- Status-bar help text is an infinitive phrase with no final period, like the menu item it describes: `Закрыть текущий документ`, `Показать список элементов`. "Navigate by X" is always `Навигация по X`: `Навигация по заголовкам`.
- Checkbox labels: a setting that stays in force uses the imperfective infinitive, as Microsoft does: `Проверять обновления при запуске`, `Учитывать регистр`, `Нумеровать записи`, `Удалять повторяющиеся колонтитулы страниц`. A one-off action, like a choice in the installer or an export option, uses the perfective: `Создать ярлык в меню «Пуск»`, `Добавить папку Paperback в PATH`. New "Show X" settings are `Показывать X`.
- Window and dialog titles keep the English part of speech: a command stays an infinitive (`Открыть документ`, `Добавить правило`), and a noun stays a noun (`Информация о документе`, `Количество слов`, `Таймер сна`, `Предпросмотр отчёта`).
- TalkBack action labels, the strings whose comment says they are read as "double tap to ...", are a lower-case infinitive with no period, because TalkBack reads them as "Дважды нажмите, чтобы ...": `перейти к заголовку`, `открыть`, `редактировать правило`. VoiceOver custom actions and button labels start with a capital letter: `Добавить закладку`, `Удалить закладку`, `Закрыть поиск`.
- Short English labels are often ambiguous, so read the TRANSLATORS comment before choosing a verb, adjective or noun. "Open Book" on a button is `Открыть книгу`, not `Открытая книга`. "Open Error" as an alert title is `Ошибка открытия`. "Play" on the play/pause button is `Воспроизвести`, not `Играть`. "Go" on a button is `Перейти`. "Open" as a document's state in a list is `Открыт`.
- Announcements are short. "No X." is `Нет` with the genitive: `Нет следующей заметки.`, `Нет заголовков на уровне %d.`. "X saved/removed/cancelled." is a short participle that agrees with X: `Закладка удалена.`, `Таймер сна отменён.`, `Документ перезагружен.`. "Navigated to X." is `Переход к X.`
- "Failed to X", "Could not X", "Couldn't X" and "Unable to X" are `Не удалось` plus a perfective infinitive, as in 44 existing messages: `Не удалось загрузить документ.`, `Не удалось извлечь документ из архива: {}`. When the English has a subject, keep it and use the same verb: "The report couldn't be sent: %s" is `Отчёт не удалось отправить: %s`, and "Paperback couldn't open your browser." is `Paperback не удалось открыть браузер.`. Don't use `Ошибка при ...` for these. Use `Ошибка` only when the English is itself a noun phrase: "OCR failed." is `Ошибка распознавания.`, and "Error loading document: {}" is `Ошибка загрузки документа: {}`.
- "Cannot X" and "Can't X" are `Невозможно` plus an infinitive, or `не может` when there is a subject: `Невозможно перейти; сначала установите начало выделения.`, `Paperback не может открыть RAR-архив, разделённый на части.`
- Paperback has no settled grammatical gender. The catalog has both `Paperback не смог` and `%s неожиданно закрылась`. So don't put Paperback, or a `%s` that stands for the app's name, in front of a past-tense verb or a short participle. Use the impersonal `Paperback не удалось ...`, a present or future verb (`Paperback перезапустится.`), or a noun in front of it: `Программа %s неожиданно закрылась при последнем запуске.`
- A placeholder can't take a case ending. When the value has to change case, put a generic noun in front of it and decline that noun instead: `Вышла новая версия программы %s.`, `Не найден подходящий анализатор для файла {}.`

## Capitalisation and names

- Use sentence case. Only the first word of a label, title or menu item is capitalised, even when the English uses Title Case: "Bookmark Note" is `Заметка закладки`, and "Customize Keyboard Shortcuts" is `Настроить сочетания клавиш`. Names keep their own capitals.
- With a slash, only the first item takes a capital: `Воспроизведение/пауза аудио`.
- Format names are written in capitals and never declined. Put them after a generic noun, which takes the case ending: `файл PDF`, `файлы EPUB`, `документы PDF и XPS`, `в формате Markdown`, `экспортировать в HTML`. Prefer this to the hyphenated form (`PDF-файл`), which appears less often in the catalog. Never write `PDF'а` or `EPUBом`.
- Product and program names stay in Latin script, keep their own spelling and are never declined: Paperback, Scribe, Scribe for Documents, VoiceOver, TalkBack, NVDA, JAWS, Tesseract, SANE, Windows, macOS, iOS, Android, Linux. When the case shows, add a noun: `папка Paperback`, `в приложении Paperback`, `аккаунт Scribe`. Before Scribe the preposition is `со`: `Преобразовать со Scribe`.
- Braille is a proper name. Write it with a capital, in the genitive after a noun: `шрифт Брайля`, `таблица Брайля`, `код Брайля`, `дисплей Брайля`.
- `интернет`, `веб` and the names of keys in running prose are common nouns and stay in lower case.

## Punctuation

- Quotation marks are «ёлочки»: `«Предпросмотр»`. Use „лапки“ for a quotation inside a quotation: `«Открыть „Заметки“»`. Never use ASCII `"` or `“”`. English 'single quotes' around a name also become `«»`: "'{}' is already assigned to '{}'" is `«{}» уже назначено для «{}».`
- When you name a UI element in a sentence, put its type first and its name in quotes: `Нажмите «Предпросмотр»`, `меню «Файл»`, `диалог «Все документы»`, `на вкладке «Scribe» в параметрах`.
- Use an em dash with a space on each side for a dash in prose: `Пролистывание вверх — переход вперёд`. A numeric range takes an en dash with no spaces: `{}–{}`. Keep the plain hyphen in window titles that have one, such as `{} - Paperback`.
- Keep the ellipsis on every menu item and button that has one in the English, written as three periods `...`, never as the single character `…`: `Открыть...`, `Таймер сна...`, `Загрузка обновления...`. In 15 existing strings it was dropped by mistake. Don't repeat that.
- Keep a final period, colon or question mark exactly where the English has one, and don't add one where it hasn't.
- Write `ё` wherever the word has it. The catalog uses ё about five times as often as it puts е in those same words: `отчёт`, `вперёд`, `ещё`, `всё`, `её`, `своё`, `включён`, `отключённые`, `зачёркнутый`, `подчёркнутый`, `щёлкните`.
- `по умолчанию` is two words, never `поумолчанию`.

## Keys and access keys

- Key names stay exactly as the English writes them, because that is what is on the keyboard and on screen: `Ctrl`, `Shift`, `Alt`, `Win`, `Cmd`, `Option`, `Enter`, `Escape`, `Tab`, `F1`, `Ctrl+Shift+O`. Never translate them (`Ввод`, `Победа`). In the readme they stay inside backticks.
- Desktop labels mark their access key with one `&`. Put it on a Cyrillic letter of the translated label, preferably the first letter of the most important word: `&Закладки`, `Перейти к &строке`, `Удалить &заметку`. Put it on a Latin letter only when the label begins with a Latin name: `&Scribe`, `Открыть из &URL...`. Never drop the `&`, never use two, and never put it in front of a space or a punctuation mark.
- Mobile strings (Swift and Kotlin) have no `&`. Don't add one.

## Placeholders and plurals

- Keep every placeholder exactly as it is: `%s`, `%d`, `{}`, `{0}`, and odd ones like `%s%`. Don't translate them, add spaces inside them or drop them. `{}`, `%s` and `%d` are filled in order, so keep them in the English order and reword the sentence rather than move them. Only numbered placeholders such as `{0}` may change places.
- Russian has three plural forms (header `nplurals=3`), and every one must be filled and contain the number placeholder. `msgstr[0]` is for 1, 21, 31 (`%d страница`), `msgstr[1]` is for 2–4, 22–24 (`%d страницы`), and `msgstr[2]` is for 0, 5–20, 25–30 (`%d страниц`). Never write `один` or `одна` in `msgstr[0]`, because that form also covers 21.
- The noun takes the case the sentence needs before the number form is chosen. After `на` or a transitive verb it is accusative: `Таймер сна установлен на %d минуту.` / `%d минуты.` / `%d минут.`, and `Преобразование потребует %d страницу.` / `%d страницы.` / `%d страниц.`
- A verb or participle in front of the number agrees with it: `Скопирован %d символ.` / `Скопировано %d символа.` / `Скопировано %d символов.`, and `Выбран %d документ.` / `Выбрано %d документа.` / `Выбрано %d документов.`
- When a string that isn't a plural entry puts a number placeholder before a noun ("{} minutes", "{} percent"), no single form is right for every number. Use a colon or an abbreviation instead: `Осталось слов: {}`, `{} мин`, `{} с`, `{} мс`, `{} %`.

## Readme

- Translate `doc/readme-ru.md` with the same terms as the catalog, and name menus, dialogs and commands with exactly the catalog's wording, so that the manual and the program agree: `### Меню «Переход»`, `диалог «Все документы»`.
- Keep the Markdown structure, links, code, file extensions and anything in backticks exactly as they are.

## Glossary

English → Russian. Use these consistently. Menu names are listed with their access keys exactly as the catalog has them.

- File menu → `&Файл`; Edit menu → `&Редактировать`; View menu → `&Вид`; Go menu → `&Переход`; Bookmarks menu → `&Закладки`; Audio menu → `&Звук`; Tools menu → `&Инструменты`; Services menu → `&Услуги`; Help menu → `&Справка`. Without the `&` they are the same words, for example `Меню «Переход»`. Don't use the Go menu's name `Переход` for a "Go" button, which is `Перейти`.
- About Paperback → `О Paperback`
- account (Scribe) → `аккаунт`; sign in → `войти`, the noun is `вход`; signed in as → `Вы вошли как`; sign out → `выйти`
- all documents → `Все документы`; recent documents → `недавние документы`, never `последние документы`
- announce → `объявлять`: `Объявлять прогресс в главе`
- audio → `аудио`; audio narration → `аудиосопровождение`, never `аудиокомментарий` or `звуковое повествование`; audiobook → `аудиокнига`
- audio speed → `скорость аудио`; volume (loudness) → `громкость`; volume (of a book) → `том`
- seek audio forward/backward → `перемотать аудио вперёд/назад`; audio seek amount → `шаг перемотки`
- batch OCR → `пакетное распознавание`; OCR on its own → `OCR`; recognize → `распознать`
- bookmark → `закладка`; temporary bookmark → `временная закладка`; note → `заметка`, never `примечание`; bookmark note → `заметка закладки`
- braille → `шрифт Брайля`; braille display → `дисплей Брайля`; braille table → `таблица Брайля`; braille code → `код Брайля`
- browser → `браузер`; default browser → `браузер по умолчанию`
- caret, cursor → `курсор`
- chapter → `глава`; section → `раздел`; heading → `заголовок`; heading level 2 → `заголовок уровня 2`
- clipboard → `буфер обмена`
- comic → `комикс`; comic archive → `архив комиксов`
- container → `контейнер`; list → `список`; list item → `элемент списка`; table → `таблица`; separator → `разделитель`; image → `изображение`; figure → `фигура`; formula → `формула`; link → `ссылка`
- convert, conversion → `преобразовать`, `преобразование`, never `конвертировать`
- default → `по умолчанию`; reset to default → `восстановить по умолчанию`
- document data (.paperback file) → `данные документа`; document info → `информация о документе`
- download → `загрузить`, `загрузка`; update → `обновление`; check for updates → `проверить обновления`
- edit (a note or a rule) → `редактировать`
- elements list → `список элементов`; table of contents → `оглавление`
- export → `экспортировать`; import → `импортировать`
- file manager → `файловый менеджер`; in-app file browser → `встроенный файловый браузер`; folder → `папка`; directory (technical) → `каталог`
- find → `найти`; find next/previous → `найти далее` / `найти назад`; match → `совпадение`; match case → `учитывать регистр`; whole word → `целое слово`; regular expression → `регулярное выражение`
- full screen → `полноэкранный режим`
- keyboard shortcut → `сочетание клавиш`, never `горячая клавиша`, `сокращение` or `ярлык`; customize keyboard shortcuts → `настроить сочетания клавиш`; Start Menu shortcut → `ярлык в меню «Пуск»`
- line → `строка`; page → `страница`; paragraph → `абзац`; word → `слово`; character → `символ`; percent → `процент`; word count → `количество слов`
- log → `журнал`; log level → `уровень логирования`
- navigation unit → `единица навигации`; navigate by X → `навигация по X`
- permission → `разрешение`
- plain text → `обычный текст`
- read aloud (the feature) → `чтение вслух`; Read Aloud (the command) → `Читать вслух`; TTS mode → `режим озвучивания`; text mode → `текстовый режим`; read-aloud bar → `панель чтения`
- reading position → `позиция чтения`; reading speed → `скорость чтения`
- reload → `перезагрузить`
- reveal file in folder → `показать файл в папке`
- rotor (VoiceOver) → `ротор`; the Bookmarks rotor → `ротор «Закладки»`
- scan → `сканировать`, `сканирование`; scanner → `сканер`; scanned page → `отсканированная страница`
- screen reader → `программа экранного доступа`
- selection → `выделение`; selection start → `начало выделения`
- Settings (Paperback's own, on every platform) → `Параметры`, and `параметры` in running text; the iOS or Android system Settings app → `Настройки`
- sleep timer → `таймер сна`, never `таймер выключения`
- speech dictionary → `словарь речи`; rule → `правило`; pattern → `шаблон`; replacement → `замена`
- speech engine → `механизм синтеза речи`, `Механизм` as a short label; voice → `голос`; rate → `скорость`; speech rate → `скорость речи`; pitch → `тон`; text to speech → `синтез речи`
- status bar → `строка состояния`
- system tray → `системный трей`
- tab → `вкладка`
- trash (Scribe) → `корзина`
- web view → `веб-просмотр`; view source → `просмотр исходного кода`; table view → `просмотр таблицы`
- word wrap → `перенос слов`
