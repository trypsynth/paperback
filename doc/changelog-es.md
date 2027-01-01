<!-- machine-translated from doc/changelog.md (source-hash: 1484ef05ce777b06; sections: c43d03e2,e4f1f136,8a420561,436e75b4,329278e6,f0374440,62e84dea,6bbe9088,19cc14d9,7ad955dc,3543aacf,4b749787,36d411fa,99db8b67,ce69b2d9,f9fbbaaa,80b572d9,2ddd81eb,4045d9a6,b99edfe2,e2f39871,0a55e308,d89c8565); please review and edit as needed -->

# Registro de cambios

## Versión 1.4

### Añadido

#### Libros en varias versiones
* Un EPUB que contiene más de una versión de su texto, como una novela y su traducción, o una Biblia en varias versiones, se abre en la versión de tu idioma. `F8` y `Shift+F8` van a la versión siguiente y a la anterior y te mantienen en el mismo pasaje, y `Ctrl+F8` (`Cmd+F8` en macOS) las muestra todas en una lista. Paperback recuerda la versión que elijas, y tus marcadores y notas pasan a cada una de ellas.
* En iOS y Android, estos libros se abren en el idioma del teléfono.

#### Android
* Una nueva apariencia, con los colores propios de Paperback, una cálida Página de papel y la opción de una fuente con serifa para el texto de los libros.
* Un interruptor Escuchar y Leer bajo las pestañas sustituye los elementos de modo del menú. Escuchar muestra el capítulo y un pasaje más grande, con un control deslizante a lo largo del libro.
* Leer muestra las imágenes de un libro, con sus descripciones como pies de imagen.
* Sin ningún libro abierto, Paperback explica qué hace y ofrece Abrir un libro y Probar un libro de muestra.

#### Matemáticas
* Mostrar matemáticas como, en la pestaña Documentos de Configuración, y en Configuración en iOS y Android, escribe las fórmulas como AsciiMath, palabras sencillas, Braille Nemeth o Braille inglés unificado. La lectura en voz alta siempre las dice con palabras.
* En iOS y Android, al tocar una fórmula, o la acción mostrar fórmula, se abre por separado.

#### Lectura y selección
* `F6` selecciona más cada vez que lo presionas: la palabra, la oración, la línea, el párrafo, la página y, por último, todo el documento. `Shift+F6` retrocede un paso y `Ctrl+F6` lee la selección. En macOS y Linux no existe el paso de línea.
* Herramientas > Exportar selección guarda solo el texto seleccionado, como texto plano, HTML o Markdown.
* Limitar longitud de línea, en la pestaña Apariencia de Configuración, mantiene las líneas en torno al número de caracteres que elijas. Los lectores de pantalla también leen las líneas más cortas.
* Usar color de papel, en el ajuste de color de fondo, ofrece una página cálida que combina con el color del texto.
* Ocultar imágenes y figuras, en la pestaña Documentos de Configuración y en Configuración en iOS y Android, quita del texto las imágenes y sus descripciones.
* Eliminar líneas vacías de los documentos TXT y RTF, en los mismos lugares, quita todas las líneas vacías. Déjalo desactivado en libros que marcan los párrafos solo con una línea vacía, como los de Project Gutenberg.
* En Windows y macOS, desactivar "Marcar enlaces en el texto", en la pestaña Documentos de Configuración, evita que los lectores de pantalla digan "enlace" mientras lees. Aun así, puedes ir a los enlaces y seguirlos.

#### Lectura en voz alta
* En Windows, los sintetizadores SAPI 4, como Microsoft Sam, Mary y Mike, TruVoice e IBM ViaVoice, leen en voz alta. Una vez instalado uno, SAPI 4 es un motor independiente en la pestaña Audio de Configuración. Si un sintetizador antiguo falla, el libro sigue abierto y la lectura continúa.
* En Windows, las voces SAPI 5 de 32 bits aparecen junto con las demás en SAPI 5. El nombre de cada voz indica si es de 32 bits o de 64 bits, y una casilla de verificación oculta las voces de 32 bits que también tienen una versión de 64 bits.

#### Braille
* Los libros en braille inglés se abren en el código en que están escritos, EBAE o UEB. Si Paperback se equivoca con alguno, elige su código en Ver > Código braille.
* La negrita, la cursiva y el subrayado de los libros en braille se muestran y se conservan en las exportaciones a HTML y Markdown.

#### Scribe for Documents
* La barra de estado muestra qué parte de un PDF se ha convertido.
* Guardar como, en Mis documentos, guarda un documento convertido como un libro EPUB, un documento de Word, un PDF, una página web, un archivo braille, un libro hablado DAISY, audio MP3 o un libro MOBI.

#### Nuevos formatos
* Libros de Kurzweil 1000 (`.kes`), con sus marcadores, enlaces y notas. La primera vez, el libro se abre en el punto donde Kurzweil 1000 lo dejó.
* Archivos de audio individuales FLAC, Ogg, Opus, WAV, AIFF y M4A, con los capítulos en los archivos Opus, Ogg y FLAC.
* Archivos braille de Duxbury y MicroBraille (`.brl`).
* Plantillas de Word y OpenDocument, libros `.prc` y `.htmlz` de Calibre.

#### iOS
* La tabla de contenidos indica a qué altura del libro empieza cada capítulo.
* Escuchar muestra cuánto has avanzado en el capítulo, debajo del control deslizante.

#### General
* Una disposición de página que mantiene cada línea separada en el orden propio del PDF, sin buscar columnas, de modo que una tabla cuyas celdas se ajustan en varias líneas conserva cada celda unida. Está en la pestaña Documentos de Configuración y en Ver > Disposición de página, y el antiguo ajuste que mantenía las líneas separadas ahora se traslada a ella. `pb --layout drawn-lines` hace lo mismo.
* Reabrir con codificación, en el menú Ver y en Más opciones en iOS y Android, establece la codificación de caracteres de un documento de texto, HTML, Markdown o reStructuredText cuyas letras se muestran mal. `pb --encoding` hace lo mismo, y `pb --list-encodings` muestra la lista de codificaciones.

#### pb
* `--lines` y `--percent` convierten solo una parte de un documento, igual que `--pages`.
* `--language` elige qué versión de un libro convertir, cuando contiene versiones en varios idiomas.

### Cambios
* Los documentos se abren en segundo plano, por lo que Paperback ya no se congela con uno grande. Si uno tarda, muestra una ventana con un botón Cancelar. Al iniciar, primero se abre el último documento que leíste.
* Cambiar una configuración, o que un archivo cambie en el disco, ya no congela Paperback mientras vuelve a leer tus documentos.
* En macOS, Configuración es una ventana de preferencias nativa. Cada cambio se aplica al hacerlo, y puedes dejar la ventana abierta mientras lees.
* Los botones de los diálogos indican lo que hacen, como Ir, Abrir, Guardar o Iniciar, en lugar de Aceptar. En macOS, la Tabla de contenidos no tiene botones, y los diálogos que solo tenían un botón Cerrar ya no lo tienen: `Return` lleva a una entrada, y `Escape` cierra.
* En Windows, los menús muestran cada atajo tal como lo tiene tu distribución de teclado.
* Un atajo que necesita un documento abierto lo indica cuando no hay ninguno, en lugar de no hacer nada.
* Los encabezados tienen más espacio por encima, y la vista de lectura tiene márgenes más anchos.
* Los dibujos de líneas sin fondo se dibujan claros sobre una página oscura, en Windows, macOS e iOS.
* Varias líneas vacías seguidas en un archivo TXT o RTF se muestran como una sola.
* Las fórmulas se leen más rápido, y se reconocen más símbolos.
* Los archivos de texto en una codificación antigua, como Windows-1250 o Windows-1251, se reconocen con más frecuencia cuando están en el idioma en que están configurados Paperback o tu sistema.

### Corregido

#### General
* Los marcadores, las notas y la posición de lectura se mantienen sobre sus palabras cuando cambia el texto de un documento, por ejemplo al editar el archivo o cuando una opción de configuración modifica cómo se lee.
* Un documento dañado que antes cerraba Paperback ahora solo falla al abrirse.
* Paperback ya no sigue en ejecución después de que su ventana se cierre para una actualización mientras hay un diálogo abierto.
* Los PDF largos con muchas imágenes se abren mucho más rápido.

#### Documentos
* Los libros de Audible en xHE-AAC, y algunos otros archivos M4B de Audible, se reproducen en lugar de quedarse en silencio.
* Las listas de tareas de Markdown indican si cada elemento está marcado.
* La exportación a Markdown escribe listas reales, con su anidación y su numeración.
* Las palabras cortas de algunos PDF, como los creados con `ps2pdf` de Ghostscript, ya no se pegan entre sí.
* Funcionan los enlaces de la ayuda de Windows que llevan a un punto intermedio de un tema.
* Páginas PDF leídas por columnas: un superíndice, como el 2 de O(n²), permanece en su línea en lugar de leerse en una línea aparte, y el número de página situado junto a la última línea de texto se elimina en lugar de leerse en mitad de una frase.

#### macOS
* VoiceOver ya no hace que Paperback deje de responder en libros con muchos enlaces.
* Los títulos de la Tabla de contenidos y de Elementos ya no se pueden editar por accidente.

#### iOS y Android
* La tabla de contenidos muestra los capítulos de un libro de inmediato cuando todos están bajo una sola entrada.
* iOS: los audiolibros suenan mejor, tanto a velocidad normal como acelerados.
* iOS: las voces cuyos nombres parecían iguales, como las Classic Voices, muestran sus nombres completos.

## Versión 1.3

### Añadido

#### iOS
* Un interruptor Escuchar/Leer bajo las pestañas sustituye a los elementos de modo del menú. Escuchar muestra el capítulo y un pasaje más largo, con un control deslizante a lo largo del libro, y los controles de la barra de lectura parecen botones.
* Leer dibuja las imágenes de un libro, con sus descripciones como pies de imagen.
* Los colores propios de Paperback, una Página de papel cálida y una fuente con serifa para el texto del libro. En un iPad, las líneas mantienen un ancho cómodo.
* Sin ningún libro abierto, Paperback explica qué hace, ofrece Abrir un libro y ofrece Probar un libro de muestra, que abre una edición ilustrada de Alicia en el país de las maravillas.

#### Escaneo
* Guardar escaneo como también guarda un escaneo como imágenes JPEG o un PDF. Estos conservan solo las imágenes, no el texto reconocido.
* En Windows, Escanear documento funciona con cámaras de documentos, como PEARL de Freedom Scientific. Cada vez que se presiona Escanear siguiente página se toma una imagen, y la imagen se aclara para el OCR.

#### Nuevos formatos
* Archivos braille japonés de BES y de los editores que lo escriben (`.bes`, `.bet`), retrotraducidos a kana, con los encabezados marcados por el transcriptor.

#### General
* En Windows y macOS, las imágenes se dibujan en el texto, debajo del párrafo al que pertenecen.
* En macOS, VoiceOver dice "enlace" en los enlaces de un documento y los muestra en su rotor Enlaces, y al hacer clic en un enlace se sigue, igual que con `Enter`.
* Los libros de Kindle comprados en Amazon y los libros EPUB bloqueados por Adobe, Apple o Readium LCP indican que están protegidos por DRM, en lugar de fallar como si estuvieran dañados.

### Cambiado
* La vista de lectura tiene un nuevo aspecto predeterminado: ajuste de línea, una fuente más grande, encabezados en negrita, márgenes y un espacio entre párrafos.
* Después de que elijas No en una actualización, Paperback espera 12 horas antes de volver a preguntar, en lugar de preguntar en cada inicio. Elige 1 hora, 1 día o el siguiente inicio en la pestaña General de Configuración. Buscar actualizaciones sigue buscando siempre.
* iOS: Más opciones está agrupado, Documentos recientes está en Abrir libro, Cerrar todo está en las pestañas y Recuento de palabras ya no está en el menú. Información del documento sigue mostrando las palabras.
* iOS: la velocidad y el tono del habla en Configuración, y la velocidad de la barra de lectura, son cada uno un control ajustable para VoiceOver, y el control deslizante de progreso dice solo su porcentaje.
* Linux: la instalación hace las mismas preguntas que el instalador de Windows, Paperback aparece en Abrir con para todos los formatos que lee, y los gestores de archivos ahora reconocen los archivos braille, Info, OS/2 y Kindle.

### Corregido
* Los libros en chino y japonés cuentan cada carácter y cada kana como una palabra, por lo que el recuento de palabras y el tiempo de lectura ya no son mucho más bajos de lo real.
* Un zip de partes de audiolibro creado en un Mac ya no muestra como pistas los archivos ocultos del Mac, y se abre mucho más rápido.
* iOS: los párrafos largos se leen hasta el final en iOS 27.2, en lugar de saltar al siguiente párrafo.
* iOS: la pantalla de bloqueo muestra cuánto se ha avanzado en un audiolibro y cuánto dura.
* iOS: los libros que se reabren al iniciar aparecen como abiertos en Documentos recientes, cada libro figura una sola vez, y un libro que está en la carpeta propia de Paperback se vuelve a encontrar después de reinstalar.
* Linux: el espaciado entre líneas y entre párrafos funciona.

## Versión 1.2

### Añadido

#### Escaneando
* Archivo > Escanear documento escanea papel desde un escáner de cristal o con alimentador de documentos, por una cara o por ambas, a través del soporte de escaneo propio del sistema, incluidos los escáneres de red. Paperback anuncia cada paso en voz alta, lee todas las páginas con OCR a medida que llegan, gira las páginas que se insertaron al revés o de lado, y abre el escaneo como un documento que puedes leer, buscar y exportar.
* Escanear de nuevo reemplaza una página que salió mal, los lados en blanco se pueden omitir en escaneos de dos caras, y Guardar escaneo como mantiene el escaneo, con su texto, donde elijas. Un escaneo interrumpido por un fallo se recupera hasta su última página completa.

#### Leer en voz alta
* Leer cualquier documento en voz alta, con voces de OneCore o SAPI 5 en Windows y con las voces propias del sistema en macOS. `Ctrl+Space` inicia y detiene la lectura, las teclas de búsqueda saltan párrafos, y las teclas de velocidad y volumen funcionan como lo hacen para los libros de audio.
* Elige la voz, velocidad, tono y pausa entre párrafos en la pestaña Audio de Configuración, pruébalos con un botón de muestra y asigna a un libro su propia voz.
* La lectura comienza en la posición del cursor, comienza de nuevo dondequiera que lo muevas, y mueve el cursor a cada palabra conforme se pronuncia.
* Un diccionario de pronunciación, desde la pestaña Audio de Configuración, cambia cómo se leen las palabras en voz alta: cada regla reemplaza una palabra o un patrón, puede coincidir solo con palabras completas o ser una expresión regular, y puede activarse y desactivarse.

#### Braille
* Los archivos Braille Ready (`.brf`) y los libros PEF se abren retro-traducidos a impresión, en el código braille que elijas en Configuración.
* Los libros eBraille (`.ebrl`) se abren en impresión cuando la incluyen, y de lo contrario se retro-traducen con el código braille que especifican.
* Los libros braille NLS BARD, del zip o su `.bopf`, se abren como un único libro de todos sus volúmenes, en el código braille que especifican los nombres de su paquete.
* Para leer libros braille en una pantalla braille, un ajuste en la pestaña Documentos de Configuración los mantiene en braille, como braille Unicode, para que el lector de pantalla muestre el braille del transcriptor en lugar de traducir la impresión de nuevo a braille. `pb --keep-braille` hace lo mismo.
* Se reconocen los archivos braille escritos en ASCII braille de otro país, como noruego, danés, francés, español, eslovaco, checo o húngaro.

#### Scribe para Documentos
* Convierte documentos con Scribe para Documentos de Pneuma Solutions, en Windows y macOS, desde Servicios > Scribe > Convertir documento, y comienza a leer mientras llegan las páginas. Una conversión del documento abierto aparece en su pestaña.
* Inicia sesión en Scribe en la pestaña Scribe de Configuración, donde también puedes ver las páginas que te quedan y establecer los valores predeterminados de conversión de tu cuenta.
* Servicios > Scribe > Mis documentos abre de nuevo tus conversiones anteriores, o las mueve a la papelera.

#### Nuevos Formatos
* Documentos XPS y OpenXPS.
* Archivos RAR y cómics RAR (`.cbr`).
* Manuales GNU Info, comprimidos o divididos, con sus menús, referencias cruzadas e índice.
* Archivos de ayuda y libros OS/2 (`.inf`, `.hlp`), con sus imágenes y enlaces.
* Libros PalmDOC.
* Páginas `.shtml` y libros EPUB que no están comprimidos, abiertos por su `.opf`.
* Un archivo zip de partes MP3 o M4B se abre como un único audiolibro.
* Archivos de ayuda Qt (`.qch`), la documentación que Qt Assistant y Qt Creator leen, como los propios de Qt y CMake.
* Libros QRead (`.qrd`), las copias que QRead guardó de cada libro que abrió, que se abren donde QRead lo dejó la primera vez.

#### Audiolibros
* Ir a Hora (`Ctrl+J`) salta a una hora, como `1:23:45` o `+5:00`.
* `=` también dice cuánto has avanzado en el libro y cuánto dura, y `Shift+=` dice lo mismo para el capítulo, también en el menú Audio como Announce Chapter Time.
* Ir a Porcentaje reproduce desde ese punto, no desde el inicio del capítulo en el que se encuentra.
* Los botones de reproducir, pausar y saltar de un auricular controlan el libro, y la reproducción se mueve a un nuevo dispositivo de salida predeterminado cuando cambia.

#### General
* Informar de un problema, en el menú Ayuda, envía un informe de qué salió mal, y se ofrece al siguiente inicio después de que Paperback se cierre inesperadamente.
* `Shift+=` en un libro de texto dice cuánto has avanzado en el capítulo y cuántas palabras quedan.
* Las imágenes con una descripción vacía en libros EPUB e HTML se muestran cuando son lo suficientemente grandes para ser contenido, como cartas escaneadas y figuras.
* Las fórmulas dentro de enlaces y celdas de tabla se pueden navegar.
* La exportación HTML conserva las citas en bloque, figuras, listas de definiciones, apartados, saltos de línea, superíndices y subíndices.
* En Windows, los lectores de pantalla dicen "link" en los enlaces de un documento mientras lees, y hacer clic en un enlace lo sigue, como lo hace `Enter`.
* Una configuración de disposición de página para PDF leídos fuera de orden, en la pestaña Documentos de Configuración y para un documento en Vista > Disposición de Página: por columnas encuentra las columnas desde donde se encuentra el texto en lugar de seguir el documento, y puede mantener cada línea separada. Reemplaza la configuración que mantenía las líneas separadas. `pb --layout` hace lo mismo.

#### iOS y Android
* Ir a tiene un modo Tiempo para libros de audio, con `Cmd+J` en un teclado iPad, y la pantalla de reproducción muestra cuánto tiempo lleva y cuánto dura el libro.
* Cada libro recuerda su unidad de navegación.
* Cerrar todo, en el menú Más opciones, cierra todos los documentos abiertos.
* Marcapáginas y notas, desde un botón en la barra superior del lector: mantenlo pulsado, o usa las acciones del lector de pantalla, para añadir una nota o abrir la lista de Marcadores. Son los mismos marcapáginas que guarda el escritorio, así que viajan en archivos `.paperback`, y las teclas de marcapáginas del escritorio funcionan con un teclado.
* Al pulsar el progreso debajo de la barra de lectura en voz alta, se cambia al del capítulo: su nombre, porcentaje y palabras restantes, o sus tiempos en un libro de audio.
* La configuración de Disposición de Página para PDFs leídos fuera de orden está en Configuración, y en el menú Más opciones para un documento PDF o XPS.
* Android tiene un diccionario de voz, en Configuración, y ambas aplicaciones ahora leen sus reglas exactamente como lo hace el escritorio. Las reglas guardadas en iOS se transfieren la primera vez que se abre.

#### pb
* pb es de dos a cuatro veces más rápido en la mayoría de formatos de texto, y convierte tantos documentos a la vez como procesadores haya, o tantos como indique `--jobs`.
* `--braille-table` elige el código de un libro braille, `--list-braille-tables` enumera los códigos, e `--version` indica qué versión de pb es.

### Changed
* Settings is split into six tabs, one for each kind of setting.
* PDFs, big CHM references, and MOBI books open faster.
* The Windows installer asks about less: Paperback shows in Open with for every format it reads, and setup only offers to make it the default app for EPUB books and PDFs. The Start Menu shortcut is now on by default.
* The Windows installer opens in your Windows display language when Paperback is translated into it, and asks which language to use when it isn't.

### Corregido

#### General
* Los atajos de puntuación funcionan en cada disposición de teclado, coincidiendo con la posición de la tecla en un teclado estadounidense.
* Paperback ya no se cuelga cuando un atajo con `Shift` y puntuación abre Configuración, cuando se abre un archivo que no puede leer desde la línea de comandos, o cuando los resultados de OCR, un archivo de otra copia o el temporizador de suspensión llegan mientras un diálogo está abierto.
* Los documentos HTML y XML muy profundamente anidados ya no causan bloqueos.
* Una configuración que no se cargue se mantiene como un archivo `.bad` en lugar de ser sobrescrita, y guardar ya no puede dejarla escrita a medias.
* Archivo > Salir guarda el tamaño de la ventana y la pestaña abierta, y elimina el icono de bandeja.
* Paperback oculto en la bandeja ya no mantiene un núcleo de procesador ocupado, y los diálogos cerrados ya no permanecen en memoria.
* Abrir varios archivos mientras Paperback está en ejecución abre todos ellos.
* El título del documento se anuncia cuando se abre sin que un diálogo se cierre primero.
* El número de capítulo de una entrada de contenidos se anuncia junto con su título.
* En macOS y Linux, un documento demasiado largo para cargarse de una vez ya no se adelanta a su final y lo guarda como la posición de lectura.
* En macOS, la reproducción se mueve al nuevo dispositivo de salida predeterminado, por ejemplo cuando se desconectan los auriculares, en lugar de quedarse en silencio hasta que Paperback se reinicie.
* En macOS, VoiceOver lee los controles de cada grupo de Configuración dentro del grupo, nombra los campos numéricos, como Velocidad de lectura, después de sus etiquetas, y ya no lee dos veces el nombre de una lista desplegable.

#### Documentos
* Las páginas que utilizan una tabla para su diseño se leen como texto, por lo que Buscar, `Enter` y los encabezados funcionan en ellas.
* Las listas de palabras que reinician su numeración numeran igual cada vez, a partir de su valor de reinicio.
* Las filas de tabla de OpenDocument dentro de filas de encabezado y grupos de filas ya no se descartan.
* Las listas anidadas en libros DTBook mantienen sus niveles.
* Los archivos MOBI dañados ya no causan bloqueos.
* Una página de manual que redirige a una que no está instalada indica qué página.
* Los archivos de texto en una página de códigos de Europa Central u otra página de códigos nacional, y los archivos de texto DOS, se abren con los caracteres correctos en lugar de símbolos dentro de las palabras.
* Una entrada de contenido cuyo anclaje cae dentro de su línea de título, como después de una letra capital, llega al inicio de esa línea, y su encabezado se lee tal como está escrito.
* La exportación de Markdown ya no escribe marcadores de negrita o cursiva vacíos.

#### iOS y Android
* iOS: la lectura en voz alta ya no se detiene después del primer párrafo en iOS 27.3.
* iOS: cerrar un libro descargado lo mantiene cerrado.
* Android: los enlaces, las imágenes y las tablas ya no se colocan incorrectamente después de un emoji en la misma línea.
* Eliminar un documento abierto de Documentos recientes lo cierra, como en Windows.
* iOS: VoiceOver ya no ofrece Eliminar dos veces en Documentos recientes, y Tamaño de texto y Pausa entre párrafos en Configuración son cada uno un control ajustable.

#### Linux
* La compilación de Linux se ejecuta en Ubuntu 24.04 y otros sistemas con su glibc, nuevamente.
* Un archivo enviado a una copia en ejecución se abre inmediatamente.

## Versión 1.1

### Añadido

#### General
* Una traducción al húngaro y guía de usuario.
* Abrir un documento desde un enlace, en todas las plataformas. `F5` lo descarga de nuevo.
* `F5` recarga el documento.
* `Ctrl+1` a `Ctrl+9` saltan a tus nueve primeros documentos abiertos.
* `Ctrl+Tab` y `Ctrl+Shift+Tab` cambian de documento en macOS y Linux.
* El diálogo Abrir documento y Todos los documentos abren todos los documentos que selecciones, cada uno en su propia pestaña.
* Guarda una imagen desde el menú contextual.
* Exporta marcapáginas y notas como texto o HTML.
* Configuración para el nivel de registro, y para si Buscar selecciona su coincidencia.
* La tecla de acceso rápido de la ventana puede ser cualquier tecla, establecida en la nueva pestaña En todo el sistema de Atajos de teclado.
* Copiar indica cuánto copió, y el texto permanece en el portapapeles después de que Paperback se cierre.
* Cada elemento de menú tiene su propia tecla de acceso en todos los idiomas.
* Un archivo zip ilegible se abre como una lista de los documentos dentro.

#### Nuevos Formatos
* Word para Windows 1 y 2, Word para DOS, Word para Mac 4 y 5, y las ediciones Unicode de Word 6 y 95.
* PowerPoint 95.
* FictionBook comprimido (`.fb2.zip`).
* Libros DAISY 3 que son solo un DTBook en un zip, o solo audio.

#### OCR
* OCR en Linux, a través de Tesseract.
* Reconocer página actual (`Ctrl+Shift+R`) lee de nuevo la página en la que estás, incluso si tiene texto.
* `Enter` en una imagen lee su texto.
* El texto reconocido sigue la disposición de la página y se recuerda, por lo que un documento escaneado se abre con su texto.
* OCR por lotes puede rehacer páginas que tienen texto, lee varias páginas a la vez y se detiene cuando cierras el documento.

#### Libros de Audio
* Velocidades hasta 4x en todas partes, recordadas entre sesiones.
* Controles de volumen.

#### Documentos PDF
* Un nuevo motor PDF: más rápido, utiliza todos los núcleos de CPU y no requiere biblioteca pdfium.
* Encabezados encontrados en páginas sin etiquetar, y títulos mejorados.
* Una configuración para mantener encabezados y pies de página repetidos.

#### Otros documentos
* Word: listas numeradas y con viñetas, notas al pie, notas finales, comentarios, texto alternativo de imágenes, navegación de listas y páginas propias de Word.
* OpenDocument: notas al pie y comentarios después del texto.
* Títulos y autores de los metadatos del documento en Word, PowerPoint, OpenDocument, RTF, Markdown y reStructuredText.
* Comics: título, escritor, tipos de página y marcadores de ComicInfo.xml.
* FB2: encabezados, tabla de contenidos y líneas de verso separadas.
* Las imágenes en libros MOBI, KF8 y DAISY comprimidos se pueden guardar y leer con OCR.
* Matemáticas delimitadas por dólar en Markdown.
* Directivas Sphinx en reStructuredText.
* Las imágenes sin descripción se muestran como [Image].

#### iOS y Android
* Una fila Idioma en Configuración.
* Información del documento muestra tu progreso y, en un audiolibro, el número de archivos y el tiempo de duración.
* El modo de texto se recuerda.
* Continúa leyendo sin interrupción después de Buscar.
* iOS: modo de texto reconstruido para VoiceOver. Leer todo recorre todo el libro, los rotores llegan a todas partes, las listas y tablas son listas y tablas reales, los gestos de tres dedos pasan páginas y el toque de tres dedos muestra la página y el porcentaje.
* iOS: una voz, velocidad y tono por libro, desde Voz para este libro.
* iOS: documentos protegidos con contraseña.
* iOS: comparte libros DAISY comprimidos y audiolibros MP3 con Paperback.
* iOS: el temporizador de reposo detiene los audiolibros.
* iOS: eslovaco y ucraniano.
* Android: los cambios de velocidad y tono se aplican al párrafo que se está leyendo y funcionan con el motor predeterminado del sistema.
* Android: se ejecuta en dispositivos x86_64.

#### macOS
* Una aplicación universal, nativa en Intel y Apple silicon.
* pb se incluye en la aplicación.

#### pb
* Convertir por página, una carpeta completa, una lista de archivos (`--files-from`), o un enlace.

### Changed
* The menu bar is reorganized into eight menus.
* The status bar says "Progreso" instead of "Leyendo".
* Menu commands announce what they did, instead of being drowned out as the menu closes.
* Updates close Paperback normally and bring it back to the front.
* Huge text files open with a fraction of the memory, and the 4 GB limit is gone.
* MOBI, Word, and HTML conversion, Buscar todo, and Todos los documentos search are faster.
* The Windows executable is 3 MB smaller.

### Correcciones

#### General
* Atajos de puntuación en distribuciones de teclado que requieren Shift; Atajos flags cualquiera que tu distribución no pueda escribir.
* El foco vuelve al documento después de `Win+D`.
* Bloqueos al abrir marcadores para un documento nuevo, en Buscar todo, y en algunos archivos MOBI dañados.
* Buscar con expresiones regulares selecciona la coincidencia completa.
* La barra de estado de un audiolibro ya no alterna entre progreso de audio y texto.
* El recuento de palabras incluye texto leído con OCR.
* Las páginas escaneadas ya no anuncian su propia imagen.
* La opción PATH del instalador.
* Las actualizaciones en Linux encuentran sus descargas, y una AppImage se actualiza como AppImage.
* La línea de comentario en archivos Word y OpenDocument se traduce.

#### Documentos
* Archivos de Windows Write que se abrieron como binarios.
* PDF: texto repetido en saltos de página en PDF etiquetados, columnas segundas leídas primero, espacios perdidos y guiones al final de línea, texto en fuentes Type 3, y puntos líderes de contenidos.
* RTF: terminaciones de línea CR desnudas, listas con viñetas de guión, texto antes del primer párrafo, texto acentuado y CJK, texto perdido después de una barra invertida escapada, y RTF guardado como `.doc`.
* Archivos de Word y PowerPoint con contenedores dañados que Word aún abre.
* Texto de Word en cambios rastreados, campos y celdas de tabla.
* Enlaces de PowerPoint, diapositivas sin texto y emoji.
* `<` y `&` en celdas de tabla de Word, PowerPoint y OpenDocument.
* Archivos OpenDocument protegidos con contraseña de LibreOffice actual.
* Archivos CHM en su página de códigos, y archivos HTML y DAISY en su codificación declarada.
* Libros DAISY comprimidos cuyas referencias usan mayúsculas y minúsculas incorrectas, y libros DAISY 2.02 leyendo solo la primera frase de una sección.
* Páginas del manual que redirigen con `.so`.
* Primera materia Markdown leída como texto.

#### macOS
* Navegación al inicio de línea, activación por teclado y anuncios de copias.
* El comando del menú de contexto de VoiceOver abre el propio de Paperback.
* Los atajos de menú ya no se anuncian sobre lo que hacen.

#### iOS y Android
* iOS: el lanzamiento ya no se detiene al restaurar libros grandes.
* iOS: se reabre en la pestaña que estabas leyendo, cerrar una pestaña ya no lee el libro anterior, y los Documentos recientes mantienen su orden.
* iOS: los audiolibros ya no se extraen nuevamente en cada lanzamiento.
* iOS: las reglas de expresión regular del diccionario de voz aceptan `\1`.
* Android: leer en voz alta desde documentos protegidos con contraseña.
* Android: la opción Anterior en la parte superior ya no relee el primer párrafo, y el modo de texto ya no ajusta su desplazamiento.
* Android: menor consumo de batería mientras se lee y en pausa.

## Versión 1.0

1.0 es el primer lanzamiento en las cinco plataformas: Windows, macOS, Linux, iOS y Android, con las aplicaciones de iOS y Android en la App Store y Google Play.

### Añadido

#### General
* Compatibilidad con Linux, como AppImage o tar.gz, con integración de escritorio para que los documentos se abran desde el administrador de archivos.
* Marca el inicio de una selección con `Alt+F9`, copia todo desde allí hasta donde hayas llegado con `Alt+F10`, y vuelve a la marca con `Alt+Shift+F9`, para copiar un largo tramo de texto sin pasar por él con Shift+flecha. Los tres están en Herramientas > Seleccionar y copiar.
* El atajo `=` ahora anuncia la página además del porcentaje, p. ej. "15%, página 30", y permanece como estaba para documentos sin números de página.
* El cuadro Acerca de ahora muestra la licencia de Paperback y todos los traductores.
* Una traducción al ucraniano.

#### Nuevos Formatos
* Archivos de cómics (`.cbz`).
* Audiolibros M4B, divididos en sus capítulos.
* Páginas de manual, tanto `man` como BSD `mdoc`, comprimidas o no.
* Audiolibros MP3, divididos en capítulos cuando el archivo los contiene.
* Documentos reStructuredText.
* Archivos de Windows Write (`.wri`).
* Archivos de WinHelp (`.hlp`).
* Documentos de Word 6 y Word 95.

#### OCR
* Las páginas PDF escaneadas ahora se pueden reconocer con el OCR integrado en Windows y macOS. Presiona `Enter` en una página escaneada para reconocerla, o utiliza Batch OCR (`Ctrl+Shift+O`) para un rango de páginas.

#### Navegación
* Las fórmulas MathML en EPUB y HTML se renderizan como AsciiMath utilizando MathCAT. Utiliza `M` o `Shift+M` para navegar por fórmulas, luego `Enter` o `Space` para abrir el MathML original en Vista de fórmula.
* Un botón Buscar todo en el diálogo Buscar, que enumera cada línea con una coincidencia para que puedas saltar directamente a la que desees.
* Vistas de Tablas, Listas y Páginas en la lista de elementos (`F7`).
* Ir a la línea, Ir a la página e Ir al porcentaje ahora aceptan `+n` y `-n` para moverte en relación con donde estás.
* Los libros EPUB, MOBI y CHM sin encabezados propios ahora obtienen navegación por encabezados a partir de su tabla de contenidos.
* Los libros KF8 (AZW3) ahora admiten navegación por secciones.
* Las páginas EPUB que son solo una imagen ahora muestran una línea para ella, para que puedas aterrizar en ellas en lugar de saltarlas directamente.

#### Audiolibros
* Controles de velocidad de reproducción, desde media velocidad hasta tres veces más rápido. Use `Ctrl+Shift+.` y `Ctrl+Shift+,`, o el menú Herramientas.
* Marcapáginas y notas en libros solo de audio ahora recuerdan la hora exacta en la que los configuró.
* Posición siguiente y anterior (`Alt+Left` y `Alt+Right`) ahora funcionan en audiolibros.
* El progreso a través de un audiolibro ahora se mide por su grabación, por lo que Ir a Porcentaje y la barra de estado coinciden con qué tan avanzado realmente está.

#### Documentos recientes
* Un elemento Limpiar documentos recientes en el submenú Documentos recientes.

#### Documentos PDF
* Una configuración para mantener cada línea de un PDF separada, en lugar de agruparlas en párrafos.
* Las imágenes y figuras en PDF ahora se anuncian.
* Los PDF que contienen estructura de lectura pero no etiquetan sus imágenes ahora anuncian esas imágenes, en lugar de omitirlas completamente del libro.

#### Vista web
* Ahora cualquier documento puede abrirse en la vista web, no solo EPUB, HTML y Markdown.

#### Legibilidad
* Los encabezados ahora se dibujan con un tamaño que coincide con su nivel, y las imágenes y tablas se separan del texto que las rodea.

#### pb
* `pb --list-formats` enumera todos los formatos que pb puede leer.
* pb ahora indica qué archivo no pudo leer y por qué.

### Corregido

#### General
* Un libro reabierto al iniciar ahora se lee de inmediato, en lugar de permanecer en silencio hasta que se cierre y se abra nuevamente.
* Un documento cuyo archivo ha desaparecido ahora se puede eliminar de Todos los documentos, en lugar de permanecer en la lista sin importar cuántas veces confirmes.
* Se corrigió un bloqueo al cerrar Paperback.
* Cerrar Paperback ahora oculta la ventana de inmediato, en lugar de dejarla en pantalla mientras se guarda.
* Los libros grandes con poco formato ahora se abren en aproximadamente la mitad del tiempo.
* Los mensajes elegidos de un menú, como "Este documento no tiene audio", ya no se cortan por el lector de pantalla antes de que los escuches.
* Abrir un documento ya no deja Reabrír último cerrado habilitado cuando no hay nada que reabrir.
* Paperback ya no sigue reintentando documentos en tu lista reciente que han desaparecido, y limita cuántos documentos recientes almacena.
* El antiguo archivo de configuración INI ahora se elimina una vez que se ha movido al nuevo formato.
* Los títulos de los cuadros de diálogo de fuente y color, y el menú Exportar como en vietnamita, ahora están traducidos.
* La actualización ahora trae la ventana relanzada al frente, en lugar de dejarla detrás de todas las otras ventanas en Alt+Tab.
* El ajuste de texto ahora se aplica de inmediato en documentos grandes, en lugar de recargar todo.

#### Navegación
* `Alt+Left` ahora vuelve a donde saltaste, en lugar de ir a una posición anterior.
* Los sonidos de marcapáginas ahora solo se reproducen cuando te mueves sobre un marcador, no cuando llegas a la línea en la que está.
* Cerrar la tabla de contenidos, la lista de elementos y los diálogos Ir a ahora te lleva directamente a la línea en la que llegas, en lugar de hacerte esperar a que el lector de pantalla vuelva a leer la ventana.
* Ir a la línea, Ir a la página e Ir al porcentaje ahora rechazan números fuera del documento en lugar de ir silenciosamente a otro lugar.
* NVDA ya no corta el anuncio cuando un documento no tiene páginas.
* Presionar Aceptar en la tabla de contenidos sin moverte ahora va a la entrada que ya estaba seleccionada.
* La tabla de contenidos, la lista de elementos y la lista de marcadores ya no se ralentizan ni se bloquean en libros con miles de entradas.
* Las flechas Arriba y Abajo ahora recuerdan su columna por documento, en lugar de mantenerla cuando cambias de pestañas.

#### Libros de Audio
* La reproducción de Audio ahora usa `Control+Space` en macOS, ya que `Command+Space` pertenece a Spotlight.

#### Documentos PDF
* Se corrigió que los PDF exportados desde Apple Pages se leyeran como texto sin formato, sin los encabezados ni las listas con los que fueron escritos.
* Se corrigió que los párrafos y encabezados de PDF se dividieran en cada línea, y que las palabras se dividieran en espacios.
* Se corrigió que los encabezados numerados de PDF se ejecutaran juntos en un único encabezado.
* Se corrigió que los PDF cuyo árbol de estructura no lleva a texto abrieran vacíos.
* Las líneas establecidas en una fuente monoespaciada, como código, ya no se unen en párrafos.
* Los encabezados y pies de página ya no se leen en cada página de PDF sin etiquetar.
* Los PDF que etiquetan sus encabezados y pies de página como texto ordinario ya no repiten el título y el número de página entre dos párrafos en cada página.
* Los PDF ahora muestran su título real, en lugar de su nombre de archivo.

#### Libros MOBI/AZW3
* Los libros MOBI grandes ya no se quedan sin memoria y ya no se cortan después de 20 MB.
* Los libros MOBI y AZW3 ahora se abren mucho más rápido.
* Se corrigió el problema de los libros MOBI que perdían su lista de capítulos.
* Se corrigió el texto distorsionado donde los libros MOBI pasan de un registro a otro.

#### Vista web
* La vista web ya no carga la totalidad de un libro enorme de una sola vez.
* La vista web ahora muestra documentos completos cuando el lector los muestra completos, en lugar de solo una parte de ellos.

#### Otros formatos
* Los libros FictionBook (.fb2) escritos en windows-1251, que es la mayoría, ahora se abren en lugar de no poder leerse.
* Los libros FictionBook que usan un espacio de nombres o una entidad HTML que nunca declararon ahora se abren, en lugar de ser rechazados como rotos.
* Los libros en codificaciones heredadas ahora se abren mucho más rápido.
* Se corrigió que algunos archivos de texto en chino se abrieran como texto ilegible.
* Los archivos OpenDocument protegidos con `Contraseña` ahora solicitan su contraseña, en lugar de ser reportados como rotos.
* Los archivos PowerPoint heredados protegidos con contraseña ahora se abren, y las diapositivas de PowerPoint heredadas ya no pierden su texto.
* Los archivos de texto sin formato guardados con la extensión `.rtf` ahora se abren como texto, en lugar de fallar con un error.
* Las palabras de control RTF ya no aparecen como texto.

### iOS y Android

Las aplicaciones iOS y Android abren todos los formatos que lo hace la versión de escritorio, e incluyen:

* Lectura en voz alta, con tu elección de voz, velocidad y tono; un control de velocidad del habla en la propia barra de lectura; y una pausa opcional entre párrafos.
* Reproducción de audiolibros DAISY, M4B y MP3, que continúa en segundo plano y desde la pantalla de bloqueo.
* Navegación por encabezados, páginas, enlaces, tablas, listas y más desde la barra de lectura, además de la tabla de contenidos y Buscar.
* Un temporizador de sueño, recuento de palabras y exportación de documentos, además de un diccionario de voz en iOS. En iOS, la exportación se realiza a través de la hoja de contenido compartido, por lo que un libro puede ir a otra aplicación o a Archivos, en otro formato o exactamente como está.
* Opciones de tamaño de texto, espaciado y texto de alto contraste.
* Atajos de teclado que coinciden con la versión de escritorio.

## Versión 0.9.2
* Los audiolibros ya no hacen que el lector de pantalla lea una serie de espacios cuando enfocas el campo de texto.
* Los audiolibros ahora nombran el archivo mientras avanzas por secciones.
* Los audiolibros ahora informan de su duración real, en lugar de afirmar que cada archivo dura 24 horas.
* Cerrar Vista web con Escape ya no muestra una alerta de depuración después de haber seguido un enlace dentro de ella.
* Copiar después de Seleccionar Todo ahora te da el documento completo, en lugar de solo la parte cargada actualmente.
* Buscar ahora va directamente a la línea que encontró, en lugar de obligarte a esperar a que el lector de pantalla lea la ventana nuevamente cuando el enfoque vuelve al libro.
* Se corrigieron EPUB que llevan un bloque ZIP64 extraño y se negaban a abrirse con "Encabezado de archivo local no válido".
* Se corrigieron documentos largos que retrocedían a su inicio mientras un lector de pantalla los leía continuamente.
* Los enlaces en Vista web ahora te llevan a la sección a la que apuntan, en lugar de fallar con "Archivo no encontrado".
* El anuncio automático "Documento recargado" ya no corta al lector de pantalla a mitad de oración, sino que espera a que termine de decir lo que estaba diciendo.
* La pestaña General del diálogo Configuración ahora tabula a través de sus opciones en el orden en que aparecen en pantalla, con el canal de actualización directamente después de la opción de verificación de actualizaciones.
* Windows ahora siempre mostrará "Paperback" en el menú Abrir con, en lugar de la etiqueta completa del programa.
* Recuento de palabras e Información del documento ahora muestran cuántos archivos contiene un audiolibro y cuánto tiempo dura en total.

## Versión 0.9.1
* Los sonidos de marcapáginas y notas ahora se reproducen en macOS.
* Los libros DAISY ahora reproducen su audio en macOS, en lugar de abrirse y rastrear su cronograma en silencio.
* Se corrigió que las comillas tipográficas, las rayas y caracteres similares desaparecieran de los documentos RTF, juntando las palabras circundantes al hacerlo.
* Se corrigió el problema de que las imágenes RTF filtraran sus datos sin procesar en el documento como texto desordenado.
* Se corrigió el problema de que el submenú Documentos recientes conservara entradas obsoletas hasta que algo más sucediera para reconstruirlo.
* Los aceleradores de teclado vuelven a estar en cada traducción, así que los menús del ruso tienen acceso por teclado de nuevo.
* Los documentos CHM grandes ahora se abren hasta siete veces más rápido.
* Los documentos abiertos ahora se registran con Windows, por lo que aparecen en la lista de accesos directos de la barra de tareas y en la lista reciente del menú Inicio.
* Configuración ha sido renombrado desde Opciones, coincidiendo con las aplicaciones móviles y, en macOS, la convención de la plataforma.
* Paperback ahora recuerda la posición, el tamaño y el estado maximizado de su ventana entre ejecuciones.
* Las formas plurales ahora se traducen, por lo que los mensajes que cuentan cosas se leen correctamente en idiomas que necesitan más de una forma.
* Seleccionar el archivo ncc.html de un libro DAISY ahora abre el libro de audio completo en lugar de solo su texto.
* Los nombres de acciones del diálogo Personalizar atajos de teclado ahora se pueden traducir.
* El título del documento ahora viene primero en la barra de título, por lo que los libros abiertos se pueden distinguir en la barra de tareas y Alt+Tab.
* El diálogo de actualización ahora está traducido.

## Versión 0.9.0

### Añadido

#### General
* Una herramienta CLI, llamada pb, para convertir rápidamente cualquiera de los formatos compatibles de Paperback a HTML, Markdown o texto sin formato.
* Una opción para recargar documentos que han sido modificados por otros programas en el disco.
* Una opción Ver Código Fuente para abrir el código fuente de un documento en una nueva pestaña, útil para editar Markdown por ejemplo.
* El texto del documento ahora está paginado, lo que significa que puede cargar libros con decenas de millones de palabras en solo un par de segundos. Por favor, Informar de un problema si encuentra alguna anomalía con esto.

#### Compatibilidad con plataformas
* ¡Compatibilidad con Windows ARM64!
* ¡Compatibilidad nativa con macOS!
* Un botón para alternar pantalla completa.

#### Diálogo Todos los documentos
* Un botón de localización para localizar libros faltantes que acaban de cambiar su ruta.
* Un filtro de estado y una barra de estado, para que puedas filtrar por estado del documento y ver cuántos documentos se muestran y se seleccionan.
* El atajo `Ctrl+Shift+A` para deseleccionar todos los documentos.

#### Opciones y Legibilidad
* Una pestaña de legibilidad, con las siguientes opciones:
    * Ajuste de texto (movido desde general);
    * Mostrar tablas en línea (nuevo en esta versión, ver más abajo);
    * Fuente;
    * Color de fondo;
    * Interlineado;
    * Espaciado entre párrafos;
    * Eespaciado entre letras;
    * Alineación de texto.
* Un elemento de menú de ajuste de texto y su correspondiente atajo de teclado.
* Un control para determinar cómo deseas que se muestren las tablas, y se unificó cómo se muestran las tablas en todos los documentos.

#### Navegación
* Soporte para navegar por contenedor.
* Una opción para mover automáticamente el cursor al inicio de la línea al navegar entre líneas, similar al modo de exploración en lectores de pantalla.
* El atajo de teclado igual para anunciar tu porcentaje actual en un documento.

#### Marcadores
* Marcadores temporales: puedes tener uno por documento, y persisten. Usa barra inclinada para establecer uno e invertida para ir a él.

#### Recuento de palabras
* Tiempo de lectura estimado en el diálogo de recuento de palabras, así como la capacidad de establecer tu velocidad de lectura para hacer que esta métrica sea realmente útil.
* Si hay una selección activa cuando abres el diálogo de recuento de palabras, ahora se mostrará cuántas palabras tienes seleccionadas.

#### Atajos de teclado
* La capacidad de personalizar cada atajo de teclado en la aplicación a través de un diálogo simple.
* Un atajo de teclado configurable para restaurar Paperback desde la bandeja del sistema.

#### Idioma
* Holandés, finlandés y polaco.

#### Exportar
* Se amplió el elemento de menú Exportar para permitir la exportación a HTML y Markdown, además de texto sin formato.

#### Actualizador
* Un botón Cancelar en el diálogo de actualización en progreso.
* El actualizador ahora valida que el archivo descargado no haya sido alterado.

#### Vista web
* La vista web ahora se abre en tu posición de lectura actual.

#### Libros DAISY
* Compatibilidad con libros DAISY 2.0.
* Compatibilidad con reproducción de audio DAISY 2.02.

#### Libros de audio
* La capacidad de reproducir libros de audio, compatibles actualmente con DAISY de audio (incluyendo DAISY de audio + texto) y archivos comprimidos de audio.
* Atajos de teclado y elementos de menú para reproducir/pausar la narración, desplazarse hacia adelante y hacia atrás, y ajustar la cantidad de desplazamiento.
* Opciones para sincronizar el cursor de lectura con la reproducción de audio, establecer la cantidad de desplazamiento de audio y elegir si desplazarse pasado el final de un capítulo continúa hacia el siguiente.

#### Documentos CHM
* Soporte para listas, elementos de lista, figuras e imágenes.

#### PowerPoint
* Los documentos de PowerPoint ahora admiten tablas.

### Corregido

#### General
* Los documentos codificados en codificaciones CJK heredadas, como GBK, Big5 y Shift_JIS, ahora se renderizarán correctamente en lugar de como un montón de caracteres ilegibles.
* "Reabrir última cerrada" intentando reabrir el archivo readme incluido.
* La pestaña seleccionada no recibía el enfoque correcto después de reiniciar Paperback.
* El manejo de Paperback de archivos en unidades de red de Windows: presionar mostrar archivo en carpeta ahora enfoca correctamente el archivo en el almacenamiento de red, y las rutas ya no contienen caracteres extraños.
* Los archivos .paperback ya no se cargarán forzosamente en la restauración del documento; en su lugar, se le pedirá confirmación cuando se encuentre uno.
* Abrir carpeta contenedora ahora enfoca el archivo dado en el explorador.
* Abrir el archivo readme ahora respetará el idioma seleccionado.
* La interfaz de usuario de Paperback ahora se escalará correctamente en pantallas de alta resolución.
* El menú ahora se actualiza correctamente, y el enfoque se mueve al control de texto, cuando se abre ayuda en Paperback.
* Se cambió a un método mucho más seguro de IPC en Windows.
* El título del documento activo ahora se leerá al cambiar entre pestañas.
* Se redujo el uso de memoria en documentos grandes reduciendo a la mitad el tamaño de las tablas de índice interno por carácter.

#### Diálogo Todos los documentos
* Escape no cerraba los diálogos Información del documento y Todos los documentos.
* La barra de título no se actualizaba después de cerrar un documento desde el diálogo de todos los documentos.
* Readme.html ya no se añadirá a tu lista de todos los documentos cuando se abra a través de Shift+F1.
* Eliminar documentos del diálogo de recientes ahora también cerrará su pestaña activa.
* Tu filtro de búsqueda ahora se conserva después de eliminar un documento.

#### Navegación
* Navegación de página anunciando texto de línea incorrecto en algunas situaciones.
* Ir a Línea, Ir a Página e Ir a Porcentaje colocando el cursor en la posición incorrecta en documentos grandes.
* Buscar y Buscar el siguiente no respetando la ventana del documento cargado en documentos grandes.

#### Marcadores
* Los sonidos de Marcador/nota ahora deberían reproducirse correctamente de forma exclusiva cuando navegue sobre una palabra que contiene uno.

#### Legibilidad
* Aplicar Ajuste de texto te lleva al inicio de tu documento.

#### Vista web
* El diálogo de Vista web no es redimensionable y aparece con un tamaño inicial muy pequeño.
* Las imágenes ahora deberían mostrarse correctamente en la Vista web incrustada.

#### Updater
* El actualizador ahora muestra correctamente el contenido de las etiquetas de código Markdown en las notas de la versión.

#### Libros DAISY
* Los libros DAISY muestran información incorrecta en la barra de estado.
* Carga de libros DAISY con declaraciones de codificación falsas.

#### Documentos RTF
* Análisis de documentos RTF con caracteres no latinos.
* Grupos RTF `\pict` para que los datos de imágenes incrustadas ya no se filtren al texto del documento.

#### Libros Mobi/AZW3
* Las anclas de Filepos en libros Mobi dividen etiquetas HTML e introducen basura en el texto del libro.
* Enlaces en libros Mobi heredados.
* Análisis de AZW3 muy mejorado.

#### Documentos de Word
* Documentos de Word con nombres de estilos específicos de la configuración regional que no renderizan correctamente sus encabezados.

#### Documentos HTML/XHTML
* Los elementos dl, dt y dd no producen saltos de línea en documentos XHTML.

#### Documentos PDF
* Paperback ahora recurre a la extracción de texto sin formato para PDF etiquetados incorrectamente.
* Los documentos PDF que contienen caracteres de control en sus títulos y/o marcadores ya no harán que Paperback se bloquee al abrirse.

## Versión 0.8.5
* Se añadió compatibilidad con páginas en libros epub.
* Se añadió compatibilidad con documentos cifrados de Microsoft Office. Actualmente se admiten Word heredado, Word moderno y PowerPoint moderno, con PowerPoint heredado planeado para el futuro.
* ¡Se añadió compatibilidad con documentos de Microsoft Word heredados!
* ¡Se añadió compatibilidad con presentaciones de PowerPoint heredadas!
* ¡Se añadió compatibilidad con libros mobi y AZW3!
* ¡Se añadió compatibilidad con archivos PDF etiquetados!
* Se añadió el atajo `Ctrl+Q` para salir de la aplicación.
* ¡Se añadió compatibilidad con libros comprimidos de Bookshare (tanto DAISY como Word)!
* El texto alternativo para imágenes incrustadas ahora debe mostrarse correctamente.
* Los documentos CHM ahora permiten correctamente la navegación por enlaces internos.
* Se corrigió que ir a la página estuviera desplazado por 1.
* Se corrigió que la tecla Escape no funcionara para cerrar el diálogo de abrir como.
* Se corrigió que el menú contextual del lector no apareciera al hacer clic derecho o presionar la tecla Aplicaciones.
* Se corrigió que a veces se enfocara el documento incorrecto al abrir documentos desde la línea de comandos.
* Los PDF que contienen solo imágenes se detectan nuevamente y le alertan de su existencia.
* Ahora es posible navegar a través de imágenes y figuras con `g`/`Shift+G` y `f`/`Shift+F`, respectivamente.
* Paperback ahora respetará la configuración de modo oscuro de su aplicación.
* Se eliminó la compatibilidad con DAISY XML, ya que ya no es necesaria.
* Se volvió a cambiar a la navegación nativa por primera letra de Win32 en el árbol de tabla de contenidos.
* El diálogo de error de carga ahora muestra mensajes de error más detallados.
* Vista web ahora se abrirá mucho más rápido y sin problemas.

## Versión 0.8.2
* ¡Se añadió compatibilidad de páginas a documentos RTF!
* Se corrigió un error donde abrir la vista web en EPUB que contienen enlaces externos los activaría automáticamente.
* Se corrigió un error donde el analizador RTF no insertaría un espacio entre palabras en casos raros.
* Se corrigieron párrafos divididos en múltiples líneas cortas en algunos documentos PDF.
* ¡Los documentos PDF ahora tienen compatibilidad básica con navegación de enlaces y encabezados!
* Las tabulaciones y saltos de línea RTF ahora se renderizan exactamente como aparecen en el documento.
* Se volvió a cambiar a la comprobada biblioteca pdfium para analizar PDF, haciendo que el renderizado de PDF sea mucho más confiable nuevamente.

## Versión 0.8.1
* Se añadió Ctrl+Shift+T para Reabrír último cerrado.
* El diálogo Todos los documentos ahora permite seleccionar varios documentos para abrir a la vez.
* Se corrigieron algunos errores del analizador RTF.
* Se corrigió la corrupción de rutas de archivo que contienen caracteres no ASCII (como š, č, ć, ž bosnios) al abrir un archivo a través de una segunda instancia de Paperback.
* Se corrigió la lectura del texto PDF en orden incorrecto y el espaciado incorrecto alrededor de palabras en mayúsculas.
* Se corrigió la carga lenta de documentos al abrir archivos grandes.
* Se corrigió la localización de los botones Sí/No en los diálogos de confirmación.

## Versión 0.8.0
* ¡Se añadieron traducciones al japonés, chino simplificado y vietnamita!
* ¡Se añadió un actualizador automático que ahora reemplazará tu versión instalada actualmente de Paperback en lugar de solo descargar la nueva versión!
* ¡Se añadió retroalimentación de sonido opcional al alcanzar un marcador o una nota, gracias a Andre Louis por los sonidos!
* ¡Se añadió compatibilidad con documentos RTF!
* Se añadió compatibilidad con documentos DAISY XML.
* Se añadió compatibilidad con archivos de Texto de Documento Abierto Plano.
* Se añadió compatibilidad con presentaciones de Documento Abierto Plano.
* Se añadió compatibilidad para separadores con s y shift+s.
* Cualquier movimiento mayor a 300 caracteres ahora añadirá automáticamente a tu historial de navegación.
* Se corrigió la restauración de la ventana de Paperback desde la bandeja del sistema.
* Se corrigieron documentos Markdown mostrando texto sin procesar en lugar de HTML renderizado en la Vista web.
* Se corrigieron tablas que no se renderizaban correctamente en archivos Markdown.
* Los PDF solo con imágenes ahora te advertirán de su existencia cuando intentes cargar uno.
* Se insertó correctamente información de versión en el ejecutable de Paperback.
* Se dividió el diálogo de opciones en pestañas para facilitar el uso y la navegación.
* Se cambió a Hayro para analizar PDFs, lo que genera más confiabilidad, velocidad y menos DLLs.
* Se reescribió toda la aplicación en Rust. La nueva base de código es más segura, carga documentos más rápido y es más fácil de mantener y ampliar.
* El menú contextual del control de texto ahora incluirá acciones específicas del lector en lugar de elementos genéricos como cortar y pegar.

## Versión 0.7.0
* ¡Se agregó soporte de tablas para documentos basados en HTML y XHTML! Navega entre tablas usando T y Shift+T, y presiona Intro para ver una en una vista web.
* ¡Se agregó una función básica de representación web! Presiona Ctrl+Shift+V para abrir la sección actual de tu documento en un procesador basado en web, útil para contenido como formato complejo o ejemplos de código.
* Se agregó una traducción al ruso, ¡gracias Ruslan Gulmagomedov!
* Se agregó un botón Borrar todo al diálogo Todos los documentos.
* El verificador de actualizaciones ahora muestra notas de lanzamiento cuando hay una nueva versión disponible.
* Se corrigió la restauración de la ventana desde la bandeja del sistema.
* Se corrigieron las traducciones de los botones Sí/No en diálogos de confirmación.
* Se corrigió la carga de configuraciones al ejecutarse como administrador.
* Se corrigió el manejo de comentarios en documentos XML y HTML.
* Se corrigió el análisis de TOC en libros Epub 2.
* Se corrigió la navegación al siguiente elemento con la misma letra en la tabla de contenidos.
* Se corrigió que el diálogo de búsqueda no se ocultara correctamente cuando se usan los botones siguiente/anterior.
* Se corrigió que el TOC de epub ocasionalmente te llevara al elemento incorrecto.
* Se corrigieron varios problemas de manejo de espacios en blanco en etiquetas XML, HTML y pre.
* Se corrigió error de desplazamiento de uno en la navegación de enlaces.
* Se corrigió que algunos libros tuvieran espacios en blanco al final de sus líneas.
* Se corrigieron varios problemas del analizador.
* Los elementos del menú relacionados con marcadores y la lista de elementos ahora se deshabilitan correctamente cuando no hay ningún documento abierto.
* Se mejoró el manejo de listas en varios formatos de documento.
* Se mejoró el flujo de trabajo de traducción para los colaboradores.
* Muchas refactorizaciones internas, moviendo la mayoría de la lógica empresarial de la aplicación de C++ a Rust para mejorar el rendimiento y la mantenibilidad.

## Versión 0.6.1
* ¡Se añadió compatibilidad con PDF protegidos con contraseña!
* Se añadió una función muy básica para ir a la posición anterior/siguiente. Si presionas Intro en un enlace interno y se mueve tu cursor, esa posición se recordará ahora, y podrás navegar a ella con las teclas Alt+Left/Right.
* ¡Se añadió una lista de elementos! Actualmente solo muestra un árbol de todos los encabezados en tu documento o una lista de enlaces, pero hay planes para ampliarlo en el futuro.
* Se añadió una opción para iniciar Paperback en modo maximizado de forma predeterminada.
* Se corrigió que los enlaces en algunos documentos Epub no funcionaran correctamente.
* Se corrigió el análisis de TOC de Epub que contenían rutas relativas.
* Se corrigió que algunos documentos epub no mostraran título o autor.
* Se corrigió que los títulos de algunos capítulos epub no aparecieran correctamente en el diálogo de TOC.
* Se corrigió que no pudieras usar la barra espaciadora para activar los botones OK/cancelar en el diálogo de TOC.
* Se mejoró el manejo de encabezados en documentos Word.
* Ahora recibirás retroalimentación hablada si la lista de documentos recientes está vacía cuando intentes abrir el diálogo.

## Versión 0.6.0
* Se ha añadido una nueva opción para mostrar el menú Ir a en una forma mucho más compacta al diálogo de opciones, activada por defecto.
* Se ha añadido una opción para que la navegación por elementos estructurales se reinicie.
* Se ha añadido una opción al menú Herramientas para abrir la carpeta que contiene el documento actualmente enfocado.
* Se ha añadido un sistema de actualización bastante simple, pero muy efectivo.
* Se ha añadido una función básica de temporizador de reposo, accesible con Ctrl+Shift+S.
* ¡Se ha añadido compatibilidad para analizar libros electrónicos FB2!
* ¡Se ha añadido compatibilidad para analizar presentaciones OpenDocument!
* ¡Se ha añadido compatibilidad para analizar archivos OpenDocument Text!
* Los marcapáginas ahora pueden establecerse para marcar una línea completa o para marcar solo texto específico. Si no tiene ninguna selección activa cuando coloca un marcapáginas, el comportamiento es como antes de la 0.6 y marcará la línea completa. Sin embargo, si selecciona texto, solo ese texto se incluirá en el marcapáginas.
* ¡Los marcapáginas ahora pueden tener notas de texto opcionales adjuntas! Navegue entre marcapáginas que contienen notas con N y Shift+N, o abra el diálogo de marcapáginas con todos los marcapáginas, solo notas o solo no notas seleccionados con teclas de acceso rápido específicas.
* Los marcadores en el diálogo de marcapáginas ya no tendrán un prefijo molesto "marcapáginas x".
* Los libros Epub que contienen contenido HTML haciéndose pasar por XML ahora se manejarán correctamente.
* Se ha corregido la carga de documentos Markdown grandes.
* Se ha corregido que al presionar la barra espaciadora en la vista de árbol de la tabla de contenidos se activaba el botón Aceptar.
* Se ha corregido el manejo de espacios en blanco al principio de etiquetas pre en documentos HTML y XHTML.
* Se ha corregido que el control de texto no recuperaba el enfoque a veces al volver a la ventana de Paperback.
* Se ha corregido que el campo de texto en el diálogo Ir a Porcentaje no actualizaba el valor del control deslizante.
* Se ha corregido la representación de IDs HTML personalizadas en documentos Markdown.
* HTML dentro de bloques de código Markdown ahora se renderizará correctamente.
* Si carga un libro con un parámetro de línea de comandos mientras se ejecuta una instancia existente de Paperback, ya no obtendrá un error si la carga del documento tarda más de 5 segundos.
* Si ejecuta Paperback como administrador, la configuración ahora se cargará y guardará correctamente.
* ¡Ahora es posible eliminar un marcapáginas directamente desde el diálogo de marcapáginas!
* Ahora es posible importar y exportar sus marcapáginas y posición de lectura para un documento en particular. El archivo generado se denomina según el archivo con una extensión .paperback. Si se encuentra un archivo de este tipo en el mismo directorio que un archivo al cargarlo, se cargará automáticamente. De lo contrario, puede importarlos manualmente usando un elemento en el menú Herramientas.
* ¡Los enlaces dentro de documentos ahora son totalmente compatibles! Use k y shift+k para moverse hacia adelante y hacia atrás a través de ellos, y presione Intro para abrir/activar uno.
* Muchas refactorizaciones internas, haciendo que la aplicación sea más rápida y el archivo binario más pequeño.
* El contenido Markdown ahora se preprocesa para ser compatible con CommonMark antes de renderizarse.
* ¡La navegación por listas y sus elementos ahora es totalmente compatible! Use L y Shift+L para ir por las listas en sí, e I y Shift+I para pasar por los elementos de la lista.
* Suprimir en el teclado numérico ahora funciona para eliminar documentos de la barra de pestañas además del borrado normal.
* ¡Paperback ahora puede minimizarse opcionalmente a su bandeja del sistema! Esta opción está desactivada por defecto, pero activarla hará que la opción minimizar en el menú del sistema coloque Paperback en su bandeja, pudiendo restaurarse haciendo clic en el icono generado.
* ¡Paperback ahora es totalmente traducible! La lista de idiomas que admite es actualmente bastante pequeña, pero crece constantemente.
* Paperback ahora tiene un sitio web oficial en [paperback.dev](https://paperback.dev).
* Los documentos PPTX ahora mostrarán una tabla de contenidos básica, que contiene todas las diapositivas.
* La ruta completa del documento abierto ahora se mostrará en el diálogo Información del documento.
* El instalador ahora incluye una opción para ver el archivo de lectura en su navegador después de la instalación.
* ¡La lista de documentos recientes se ha ampliado dramáticamente! En lugar de simplemente mostrarle los últimos 10 documentos que abrió, ahora le mostrará un número personalizable, siendo el resto de documentos que ha abierto alguna vez accesibles a través de un pequeño diálogo.
* Varias mejoras pequeñas en los analizadores en general, incluida la colocación de una línea en blanco entre diapositivas en presentaciones PPTX, la corrección del manejo de saltos de línea dentro de párrafos en documentos de Word y la adición de puntos de lista a elementos de lista.

## Versión 0.5.0
* ¡Se añadió soporte para documentos de Microsoft Word!
* ¡Se añadió soporte para presentaciones de PowerPoint!
* Se corrigieron ciertos elementos de menú que no se deshabilitaban sin documentos abiertos.
* Se corrigió la orientación del regulador de ir a porcentaje.
* Se corrigió la tabla de contenidos en libros Epub con rutas de archivo codificadas en URL y/o IDs de fragmento.
* Se corrigió el espaciado en blanco que se eliminaba de los encabezados XHTML de formas extrañas.
* Se corrigió el manejo del espaciado en blanco dentro de etiquetas pre anidadas en documentos HTML.
* ¡Los documentos HTML y Markdown ahora admiten la función tabla de contenidos! Cuando cargues un documento HTML/Markdown, Paperback construirá su propia tabla de contenidos a partir de la estructura de los encabezados de tu documento, y te la mostrará en el diálogo `ctrl+t`.
* Los documentos HTML ahora tendrán el título establecido en la etiqueta title, si existe. De lo contrario, continuarán usando el nombre de archivo sin la extensión.
* Se cambió de UniversalSpeech para usar una región activa para informar sobre el contenido de voz. Esto significa que ya no se envían DLL de lector de pantalla junto con el programa, y ahora se admitirán más lectores de pantalla, como Microsoft Narrator.
* Se cambió la librería zip para permitir abrir una variedad más amplia de libros epub.
* El diálogo que te pregunta si deseas abrir tu documento como texto sin formato ha sido completamente rediseñado, y ahora te permite abrir tu documento como texto sin formato, HTML o Markdown.
* El diálogo de ir a porcentaje ahora incluye un campo de texto que te permite introducir manualmente un porcentaje al que saltar.
* El analizador HTML ahora reconocerá dd, dt y dl como elementos de lista.
* La tabla de contenidos en libros Epub se preservará una vez más exactamente.
* El espacio de no separación Unicode ahora se considera al eliminar líneas en blanco.
* Ya no se te pedirá cómo deseas abrir un archivo no reconocido cada vez que lo cargues, solo la primera vez.

## Versión 0.4.1
* Se agregó un icono de menú de inicio opcional al instalador.
* La tabla de contenidos ahora debería ser más limpia en algunos casos; por ejemplo, si tiene un elemento secundario y un elemento principal con el mismo texto en la misma posición, ahora solo verá el elemento principal.
* Se corrigió la tabla de contenidos en ciertos documentos CHM.
* Se corrigió la tabla de contenidos en libros Epub 3 con rutas absolutas.
* Los documentos CHM ahora deberían mostrar su título según se establece en el archivo de metadatos.

## Versión 0.4.0
* ¡Añadido soporte para archivos CHM!
* ¡Añadido soporte para marcadores! Puedes tener tantos marcadores como desees en tantos documentos como quieras. Puedes saltar hacia adelante y hacia atrás entre ellos con b y shift+b, establecer uno con control+shift+b, y abrir un diálogo para saltar a un marcador específico con control+b.
* ¡Añadido un instalador junto con el archivo zip portátil! El instalador instalará Paperback en tu directorio Archivos de Programa, y configurará automáticamente las asociaciones de archivo para ti.
* Los archivos de texto con BOM ahora deberían descodificarse correctamente, y el BOM ya no se mostrará al principio del texto tampoco.
* Añadida mucha más información a la barra de estado. Ahora te mostrará tu línea actual, carácter y porcentaje de lectura.
* Los comentarios HTML, así como el contenido de las etiquetas script y style, ya no se mostrarán en la salida de texto.
* Si pasas una ruta relativa a Paperback en la línea de comandos, ahora la resolverá correctamente.
* El movimiento por porcentaje ahora se maneja mediante su propio diálogo basado en deslizador, accesible con control+shift+g.
* Los documentos sin títulos o autores conocidos ahora siempre tendrán un valor predeterminado.
* La lógica de guardado de posición ahora es mucho más inteligente y solo debería escribir en el disco cuando sea absolutamente necesario.
* El documento que tenías enfocado cuando cerraste Paperback ahora se recuerda en los reinicios de la aplicación.
* La entrada en los diálogos Ir a la línea e Ir a la página ahora debería desinfectarse de forma más estricta.
* Reparada la navegación de la tabla de contenidos en libros EPUB 3 con rutas relativas en sus manifiestos.

## Versión 0.3.0
* Se corrigió la tabla de contenidos en libros EPUB con manifiestos codificados por URL.
* Se corrigió la navegación de encabezados en documentos HTML que contienen caracteres Unicode multibyte.
* Se corrigió el alto uso de CPU en documentos con títulos largos debido a una regresión en wxWidgets.
* Se corrigió la carga de archivos de texto UTF-8.
* Se corrigieron los elementos TOC anidados en libros EPUB que colocaban el cursor en la posición incorrecta.
* Se corrigió un bloqueo al salir de la aplicación en ciertos casos.
* ¡Se agregó una casilla de verificación en el diálogo de opciones para habilitar o deshabilitar el ajuste de texto!
* Ahora es posible donar al desarrollo de Paperback, ya sea a través del nuevo elemento donar en el menú de ayuda o a través del enlace patrocinar este proyecto en la parte inferior de la página principal del repositorio de GitHub.
* Los documentos Markdown ahora siempre tendrán un título, y Paperback ahora debería poder cargar prácticamente cualquier archivo Markdown.
* Los documentos PDF ahora siempre tendrán un título, incluso si faltan los metadatos.
* Se cambió a la biblioteca PDF utilizada en Chromium, lo que da como resultado un análisis PDF mucho más confiable en todos los aspectos.
* Ahora solo puede ejecutar una instancia de Paperback a la vez. Ejecutar `paperback.exe` con un nombre de archivo mientras ya se está ejecutando abrirá ese documento en la instancia ya en ejecución.
* Ahora puede presionar Eliminar en un documento en el control de pestañas para cerrarlo.

## Versión 0.2.1
* Se añadió el número total de páginas a la etiqueta de página en el diálogo Ir a Página.
* Se permite tabular desde el contenido del documento a tu lista de documentos abiertos.
* Se corrigió que las pulsaciones de tecla de encabezados abrieran documentos recientes a veces si tenías suficientes.
* Paperback ahora eliminará los guiones blandos innecesarios de la salida de texto.
* Se corrigió que la navegación de encabezados a veces te pusiera en el carácter incorrecto.

## Versión 0.2.0
* ¡Se añadió compatibilidad con documentos Markdown!
* ¡Se añadió compatibilidad con documentos PDF, incluida la capacidad de navegar entre páginas!
* Se añadieron atajos de teclado para navegar por encabezados en contenido HTML, incluidos libros EPUB y documentos Markdown. Estos atajos fueron diseñados para funcionar de manera similar a un lector de pantalla.
* Se corrigió la carga de EPUB con nombres de archivo codificados en URL en sus manifiestos.
* Se corrigió la carga de libros EPUB 3 con XHTML incrustado en su interior.
* Ahora se pronuncia un mensaje si el documento no es compatible con una tabla de contenidos o secciones, en lugar de desactivar los elementos del menú.
* ¡Se añadió un menú de documentos recientes! Actualmente almacena los últimos 10 documentos que abrió, y presionar Enter en uno lo abrirá para leer.
* Se reescribió completamente el diálogo Buscar, haciéndolo mucho más simple de usar, además de añadir un historial de sus últimas 25 búsquedas y compatibilidad con expresiones regulares.
* Los documentos abiertos anteriormente ahora se recuerdan en los reinicios de la aplicación. Esto se puede configurar a través del nuevo elemento Opciones en el menú Herramientas.
* Se añadió Shift+F1 para abrir el archivo README directamente en Paperback.

## Versión 0.1.0
* Versión inicial.
