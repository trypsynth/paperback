Notes for the machine translator on Spanish. Written in English, because the model reads it.

Every rule here comes from the Spanish already shipped in `po/es.po` and `doc/readme-es.md`, counted where the two disagree, so new text matches what is there. Many entries in `po/es.po` are marked fuzzy and some of those are plainly wrong (`Antecedentes: Incumplimiento` for "Background: Default", `Puestos vacantes actualmente` for "Currently Open", `1 segundo` for "10 seconds"). Never copy a fuzzy translation that contradicts the English or this guide; where the two disagree, the glossary below wins.

## Register and style

- Address the reader as `tú`: `elige`, `escribe`, `puedes`, `tu cuenta`, `¿Deseas importarlo?`, `Inténtalo de nuevo.` Never `usted`, `su`, `desea`, `seleccione`. The readme uses `tú` throughout and so do most catalog sentences that address the reader; the few older `usted` strings (`Seleccione un marcador al que ir.`, `¿Seguro que desea...?`) are the exception, not the model.
- Never use voseo (`querés`, `elegí`). Write neutral Spanish that reads naturally in Spain and Latin America: `archivo`, never `fichero`; avoid `ordenador` and `computadora` (say `equipo` or rephrase); `añadir`, not `agregar` (catalog 10 to 1).
- Drop "Please": "Please select a bookmark to jump to." is `Selecciona un marcador al que ir.`, "Please try again." is `Inténtalo de nuevo.` Do not write `Por favor`.
- Prefer an impersonal sentence where Spanish allows one, and use `tu` only where a pronoun is really needed: "Saves your exact reading position" is `Guarda la posición de lectura exacta`.
- Keep it short and plain, the way a screen reader user wants to hear it. Do not add articles, subjects or courtesy words the English does not have.
- Use the past tense the catalog uses for things that just happened: `Paperback no pudo abrir el navegador.`, `El informe no se pudo guardar: %s`. For completed actions announced to a screen reader, use the bare participle: "Bookmark removed." is `Marcador eliminado.`, "Sleep timer cancelled." is `Temporizador de suspensión cancelado.`
- Use generic verbs that work with every input: `elige`, `selecciona`, not `haz clic` unless the English says click. Press a key is `presiona`: `Presiona Enter para escanearla`. Tap on a touch screen is `toca`; double-tap is `pulsa dos veces`, as in `Pulsa dos veces para editar.`

## Interface labels

- Menu items, buttons, commands and status-bar help text use the infinitive, as in the Microsoft Spanish Style Guide: `Abrir documento`, `Cerrar todos los documentos`, `Buscar actualizaciones`, `Mostrar tabla de contenidos`, `Exportar notas y marcadores`. Never the imperative (`Abre`, `Cierra`) on a label.
- Checkbox labels follow the English: an infinitive where the English has a verb (`Iniciar maximizado`, `Buscar actualizaciones al iniciar`, `Omitir páginas en blanco`), a noun phrase where it has a noun (`Ajuste de línea`, `Navegación cíclica`).
- Window and dialog titles are noun phrases or infinitives, matching the English: `Información del documento`, `Contraseña del documento`, `Ir a la línea`, `Personalizar atajos de teclado`.
- "Go to X" and "Jump to X" are both `Ir a X`: `Ir a la página`, `Ir al marcador`, `Ir al inicio de la selección`. "Go Back" and "Go Forward" are `Ir atrás` and `Ir adelante`.
- "Previous X" is `X anterior`. "Next X" is `Siguiente X` (catalog 19 to 14 over `X siguiente`): `Siguiente encabezado`, `Encabezado anterior`. "Previous Heading Level 2" is `Encabezado de nivel 2 anterior`.
- "No X." is `Sin X.`: `Sin marcadores.`, `Sin tabla de contenidos.` "No next X." and "No previous X." are `No hay siguiente X.` and `No hay X anterior.`
- "Toggle X" for something that is on or off is `Activar/desactivar X`: `Activar/desactivar el ajuste de línea`. "Word wrap on." and "Word wrap off." are `Ajuste de línea activado.` and `Ajuste de línea desactivado.`, never an infinitive. The one shipped exception is "Toggle Bookmark", which stays `Alternar marcador`.
- TalkBack and VoiceOver action labels (the lowercase strings such as "go to heading", "open", "edit rule") stay lowercase infinitives with no final period, because the screen reader puts them inside its own sentence: `ir a encabezado`, `abrir`, `editar regla`.
- Questions asked in a dialog are short: "Download it anyway?" is `¿Descargarlo de todas formas?`, "Stop it?" is `¿Detenerlo?`

## Capitalisation

- Sentence case for every label, title, menu item, button and heading: only the first word and proper names take a capital. "Previous List Item" is `Elemento de lista anterior`, not `Elemento de Lista Anterior`; "Open in Web View" is `Abrir en vista web`. The catalog does this in 393 of 475 title-case English labels; the rest are errors, not a style.
- The readme follows the same rule in its headings: `Requisitos del sistema`, not `Requisitos del Sistema`.
- After a colon in a label or message, continue in lower case unless a proper name follows: `Ir a la página (%d/%d):`, `Detalles: {}`.
- Product, format and service names keep their own spelling: Paperback, Scribe for Documents, Scribe, EPUB, PDF, DAISY, MOBI, Markdown, HTML, OCR, Tesseract, SANE, VoiceOver, TalkBack, NVDA, JAWS, Windows, macOS, Linux, iOS, Android. Translate none of them.
- `braille` is a common noun in lower case: `código braille`, `tabla braille`, `pantalla braille`. The readme sometimes writes `Braille`; do not repeat that. Names such as Braille Ready Format and eBraille keep their capitals.
- Days, months, languages and names of keys in running text are lower case, as Spanish requires, except where a key name sits in backticks (see below).

## Punctuation

- Questions and exclamations open with `¿` and `¡`: `¿Eliminar este marcador y su nota?` The opening mark goes where the question starts, which may be mid-sentence: `%s se cerró inesperadamente. ¿Deseas informar del problema?`
- In `po/es.po`, quote with Spanish angle quotes `«así»` (catalog 13 to 2 over straight quotes): `Selecciona «Configuración»`, `el archivo «rootfile»`. Never `“así”`. In `doc/readme-es.md`, keep the plain straight quotes `"así"` the readme already uses throughout, and keep the English text inside them when the English readme quotes an English-only string, such as a JAWS setting name.
- Keep the ellipsis on menu items and buttons that open a dialog, exactly as the English has it, written as three periods `...`, not the single character `…` (catalog: 66 kept, 14 wrongly dropped, 0 with `…`). "Open..." is `Abrir...`, "Settings..." is `Configuración...`. Do not add one the English does not have.
- Keep a final period exactly where the English has one, and none where it has none.
- Keep an ampersand in a title when the English has one: "Pattern & Replacement" is `Patrón & sustitución`.
- No space before `:`, `?`, `!` or `%`; a space between a number and a unit: `{} pt`, `{} ms`.

## Keys and access keys

- Key names stay exactly as the English writes them, because the interface shows them that way in its menus: `Ctrl`, `Shift`, `Alt`, `Enter`, `Escape`, `Space`, `Insert`, `F5`, `Ctrl+Shift+O`. Never `Mayús`, `Intro`, `Entrar`, `Espacio`, `Supr`. This holds in backticks in the readme and in plain catalog text: "[Image only. Press enter to OCR.]" is `[Solo imagen. Presiona Enter para hacer OCR.]`
- Every desktop label whose English has `&` gets exactly one `&` in Spanish, on a letter of the Spanish label, preferably the first letter of its most important word: `&Recargar`, `Buscar &siguiente`, `Documentos &recientes`, `Con&figuración`.
- Never put `&` before an accented letter, `ñ` or `ü`, and never before a space or punctuation. Shipped mistakes to avoid: `F&órmulas`, `Siguiente f&órmula`, `selecci&ón`, `&último`. Write `&Fórmulas`, `Siguiente &fórmula`, `Establecer inicio de la &selección`.
- Strings without `&` in the English never get one. Keep a literal `&&` as it is.

## Errors and messages

- "Failed to X", "Could not X" and "Couldn't X" without a subject are `No se pudo X`, with the infinitive (catalog 30 of 37): `No se pudo cargar el documento.`, `No se pudo copiar al portapapeles.` With a plural object use `No se pudieron X`. Not `Error al X`, `No se ha podido X` or `Falló X`.
- With a subject, keep it: "Paperback couldn't open your browser." is `Paperback no pudo abrir el navegador.`, "The report couldn't be sent: %s" is `El informe no se pudo enviar: %s`, "Scribe couldn't convert the document." is `Scribe no pudo convertir el documento.`
- "Can't X" and "Cannot X" are `No se puede X` or `X no puede ...`: `El informe no se puede enviar: %s`.
- An error that is only a noun phrase, "Error loading document: {}" or "Signature verification failed", is `Error al cargar el documento: {}`, `Error al verificar la firma`.
- "X not found" is `No se encontró X` in a sentence and `X no encontrado` in a short label: `No se encontró texto en la imagen.`, `Archivo no encontrado: {}`.
- "Invalid X" is `X no válido` or `X no válida`, never `inválido`.

## Placeholders and plurals

- Keep every placeholder exactly: `%s`, `%d`, `%%`, `{}`, `{0}`, and a literal `%` after one, as in `Convirtiendo: %s%`. Keep their order unless Spanish grammar needs another order and the placeholders are numbered.
- A placeholder's gender is unknown. Rephrase so no adjective has to agree with it, usually with a colon or a noun before it: "%s is ready." is `%s ya se puede leer.` or `El documento %s está listo.`
- The header is `Plural-Forms: nplurals=2; plural=(n != 1);`. Fill both forms, singular then plural, and make every word agree: `%d página reconocida.` and `%d páginas reconocidas.` Keep `%d` in both forms; never replace it with `un` or `una`, and never add an article (`Los %d documentos`).
- Keep file-type filters intact: `Archivos de texto (*.txt)|*.txt`. Translate only the description.
- Keep invisible characters at the end of a string, such as the U+2063 after some mobile plurals.

## The readme

- The readme names menus, dialogs, tabs and buttons that the interface also names. Take the wording from `po/es.po` and this glossary, not a fresh translation, so the manual and the program agree: `el menú Herramientas`, `la pestaña Audio de Configuración`, `Vista > Disposición de página`.
- Keep Markdown, code spans, links, command options (`--jobs`) and file names unchanged.

## Glossary

English → Spanish. Use these consistently.

- Desktop menu bar: File → `&Archivo`; Edit → `&Editar`; View → `&Ver`; Go → `&Ir`; Bookmarks → `&Marcadores`; Audio → `&Audio`; Tools → `&Herramientas`; Services → `&Servicios`; Help → `&Ayuda`. Without the access key: `Archivo`, `Editar`, `Ver`, `Ir`, `Marcadores`, `Audio`, `Herramientas`, `Servicios`, `Ayuda`.
- application → `aplicación`; app (iOS, Android) → `aplicación`
- audiobook → `audiolibro`; ebook → `libro electrónico`; chapter → `capítulo`
- audio narration → `narración de audio`; audio speed → `velocidad de audio`; audio volume → `volumen de audio`; seek forward/backward → `avanzar`/`retroceder`
- bookmark → `marcador`, never `marcapáginas`; note → `nota`; bookmark note → `nota del marcador`; temporary bookmark → `marcador temporal`; bookmark with note → `marcador con nota`
- braille display → `pantalla braille`; braille table → `tabla braille`; braille code → `código braille`; back-translate → `retrotraducir`; large print → `letra grande`
- clear (a list) → `borrar`; delete, remove → `eliminar`; reset → `restablecer`; default → `predeterminado`, not `por defecto`
- comic archive → `archivo de cómic`; front cover → `portada`; back cover → `contraportada`
- command-line tool → `herramienta de línea de comandos`
- container → `contenedor`; figure → `figura`; formula → `fórmula`; image, picture → `imagen`; separator → `separador`; section → `sección`
- context menu → `menú contextual`; status bar → `barra de estado`; More options (mobile menu) → `Más opciones`
- document data (.paperback file) → `datos del documento`; document info → `información del documento`
- elements list → `lista de elementos`
- encrypted → `cifrado`; password → `contraseña`
- export, import → `exportar`, `importar`
- file → `archivo`; folder → `carpeta`; directory → `directorio` only where the English says directory; path → `ruta`
- file manager → `gestor de archivos`; in-app file browser → `explorador de archivos`; file picker → `selector de archivos`; package manager → `gestor de paquetes`
- find → `buscar`; find next/previous → `Buscar siguiente`/`Buscar anterior`; match → `coincidencia`; match case → `Coincidir mayúsculas/minúsculas`; whole word → `palabra completa`; regular expression → `expresión regular`
- full screen → `pantalla completa`
- go to time → `Ir a hora`
- heading → `encabezado`, never `título`; heading level 2 → `encabezado de nivel 2`
- keyboard shortcut → `atajo de teclado`; shortcut → `atajo`; Start Menu shortcut (a file) → `acceso directo`; access key → `tecla de acceso`; customize keyboard shortcuts → `Personalizar atajos de teclado`
- line → `línea`; page → `página`; character → `carácter`; word count → `recuento de palabras`; percent → `porcentaje`
- link → `enlace`, never `vínculo`; web link → `enlace web`; open from URL → `Abrir desde URL`
- list → `lista`; list item → `elemento de lista`; table → `tabla`
- log → `registro`; log level → `nivel de registro`
- navigation unit → `unidad de navegación`; wrap navigation → `navegación cíclica`; wrapping to start → `Volviendo al inicio`
- OCR → `OCR`; batch OCR → `OCR por lotes`; recognize (a page) → `reconocer`
- page layout → `disposición de página`; by columns → `por columnas`
- parse, parser → `analizar`, `analizador`
- plain text → `texto plano`
- read aloud → `leer en voz alta`; read aloud mode → `modo lectura en voz alta`; text mode → `modo texto`; read-aloud bar → `barra de lectura`
- reading position → `posición de lectura`
- recent documents → `documentos recientes`; reopen last closed → `Reabrir último cerrado`; reload → `recargar`
- report a problem → `Informar de un problema`
- reveal file in folder → `Mostrar archivo en carpeta`
- scan (verb) → `escanear`; scan (noun), scanned document → `escaneo`, `documento escaneado`; scanner → `escáner`; rescan → `Volver a escanear`; skip → `Omitir`; flatbed → `cristal`; document feeder → `alimentador de documentos`; grayscale → `escala de grises`
- screen reader → `lector de pantalla`
- Scribe for Documents and Scribe stay English; sign in → `iniciar sesión`; sign out → `cerrar sesión`; account → `cuenta`; trash → `papelera`; convert → `convertir`
- selection start → `inicio de la selección`
- settings → `Configuración`, never `ajustes` or `preferencias`; option → `opción`; tab (of a dialog) → `pestaña`; dialog → `diálogo`
- share sheet (iOS) → `hoja de compartir`
- sleep timer → `temporizador de suspensión`, never `de apagado`, `de reposo` or `de sueño`
- speaker notes → `notas del orador`
- speech dictionary → `diccionario de voz`; rule → `regla`; pattern → `patrón`; replacement → `sustitución`; applies to → `se aplica a`
- system tray → `bandeja del sistema`; system-wide → `en todo el sistema`
- table of contents → `tabla de contenidos`, never `índice`
- text to speech → `síntesis de voz`; speech engine → `motor de síntesis`; voice → `voz`; rate → `velocidad`; speech rate → `velocidad del habla`; pitch → `tono`; play sample → `Reproducir muestra`
- update → `actualización`; check for updates → `Buscar actualizaciones`; update channel → `canal de actualización`
- web view → `vista web`; table view → `vista de tabla`; formula view → `vista de fórmula`; view source → `Ver código fuente`
- word wrap → `ajuste de línea`
