<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback - versión 1.3

## Introducción

Paperback es un lector de libros electrónicos, documentos y audiolibros. Los EPUB, PDF, archivos de Word y más se abren uno junto a otro en pestañas, y puedes desplazarte, buscar y añadir marcadores en todos ellos con los mismos comandos. También puede leer cualquiera de ellos en voz alta.

Paperback funciona por completo con lectores de pantalla, pero no es solo para lectores ciegos: puedes elegir la fuente, el tamaño, los colores y el espaciado que más te convengan.

## Requisitos del Sistema

Paperback se ejecuta en Windows 10 y posteriores, macOS 15 y posteriores, y en la mayoría de los sistemas Linux. En iPhone y iPad requiere iOS 17 o posterior, y en Android requiere Android 7 o posterior. Las aplicaciones para teléfonos están disponibles en App Store y Google Play.

## Características

* No necesita instalar nada más para empezar a leer.
* Los libros grandes se abren al instante, incluso en un equipo antiguo.
* Mantiene abiertos en pestañas tantos documentos como quieras.
* Guarda su posición exacta de lectura en cada documento que abre.
* Opcionalmente recuerda qué documentos tenía abiertos cuando cerró el programa y los restaura en el siguiente lanzamiento.
* Incluye funcionalidad de navegación similar a la que se encuentra en el modo de navegación web de muchos lectores de pantalla para navegar rápida y fácilmente por los documentos.
* Incluye un robusto diálogo de búsqueda, con características como historial y soporte de expresiones regulares.
* Puede ejecutarse completamente de forma portátil o instalarse con las asociaciones de archivo configuradas automáticamente.
* Abre más de veinte formatos, que aparecen en Tipos de archivo admitidos actualmente.
* Presenta el libro para leerlo cómodamente a la vista: imágenes en su lugar, espacio alrededor de los encabezados, una página opcional de color papel y, en Configuración > Apariencia, líneas limitadas a un máximo aproximado de caracteres que elijas, que el lector de pantalla también lee línea por línea.
* Lee cualquier documento en voz alta con la voz que elijas, tan rápido o tan lento como quieras.
* Reproduce audiolibros, con velocidad ajustable y marcadores que recuerdan el tiempo exacto.
* Lee páginas PDF escaneadas con OCR integrado en Windows y macOS, o con Tesseract en Linux.
* Escanea documentos en papel desde un escáner de alimentación automática o de cristal, diciendo cada paso en voz alta, y los lee con OCR.
* Marcapáginas y notas, para que pueda marcar su lugar y volver a él.
* Todos los atajos de teclado se pueden cambiar.
* Abre documentos directamente desde enlaces http y https, y los descarga de nuevo cuando los reabre o presiona `F5`, conservando su posición de lectura y marcadores. Cuando restaura los documentos que tenía abiertos, descarga de nuevo los que provenían de enlaces que eran de 2 MB o menores.
* Viene con `pb`, una herramienta de línea de comandos que convierte cualquier documento admitido a HTML, Markdown o texto sin formato. Toma tantos documentos como le proporcione, expande `*.pdf` y similares por sí mismo para que el mismo comando funcione en Windows, y puede escribir un archivo por documento en una carpeta, convirtiendo varios a la vez (`--jobs` establece cuántos). También puede leer una lista de documentos de un archivo o de stdin con `--files-from`, y convertir documentos directamente desde enlaces http y https.
* Convierte documentos con Scribe para Documentos, el servicio de accesibilidad de Pneuma Solutions, en Windows y macOS, y lee el resultado a medida que llega.

## Compatibilidad con lectores de pantalla

Paperback funciona bien con todos los lectores de pantalla principales. Sin embargo, hay dos problemas conocidos para los usuarios de JAWS.

### JAWS and Braille Displays

If you use JAWS with a Braille display, you may find that long párrafos are truncated when panning forward with your display's navigation keys. The read current paragraph command is also affected. This is a bug in JAWS's handling of the RICHEDIT50W text control, not something in Paperback itself, and one that took quite a while to surface a fix for given Vispero's enthusiasm for responding to issues with open source software.

The workaround, eventually surfaced through the JAWS discussion group after months of waiting, is to edit `paperback.jcf` and set "Braille Presentation and Panning" to "Always use DOM if available". You'll also want to enable "Pan Text by Paragraph", otherwise your display will stay on the active paragraph rather than advancing. With both settings in place, panning should work correctly.

### Mensajes de JAWS y Paperback

Paperback dice cosas como "Sin páginas." o "Este documento no tiene audio." como notificaciones de accesibilidad, que es lo que permite a un lector de pantalla pronunciarlas sobre lo que está diciendo. JAWS solo actúa sobre ellas cuando "Enable accessible notification events" está activado para la aplicación, y en algunas máquinas no lo está.

Si JAWS no dice nada cuando presionas una tecla que debería informar algo, abre Centro de Configuración con Paperback en primer plano (`Insert+6`), Buscar por "notification", y marca "Enable accessible notification events". Eso escribe la configuración en `paperback.jcf`, por lo que se aplica solo a Paperback.

## Tipos de archivo compatibles actualmente

Paperback admite los siguientes formatos y extensiones:

* Archivos de audio (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`), divididos en capítulos cuando un archivo FLAC, Ogg u Opus los tiene
* Libros braille BARD de la National Library Service, leídos como un libro de todos sus volúmenes, retrotransducidos con el código braille nombrado en su paquete (el `.zip` de BARD descargado, o su `.bopf` una vez descomprimido)
* Archivos Braille Listos y libros de Portable Embosser Format, retrotransducidos a impresión con la tabla braille que elijas (`.brf`, y `.brl` de Duxbury y MicroBraille, `.pef`). Un libro en inglés se lee en el código en que está, EBAE o UEB, aunque tu tabla sea la otra, ya que el archivo no indica cuál es. Ver > Código braille establece el código de un libro de forma manual.
* Archivos braille japoneses de BES y de los editores que lo escriben, retrotransducidos a kana con el traductor de braille japonés de [MOMO](https://github.com/ji6czd/momo) (`.bes`, `.bet`). Los kanji no se pueden recuperar, ya que al transcribir un texto a braille solo se conserva su lectura. Las líneas que el transcriptor marcó como encabezados también son encabezados en Paperback y forman la tabla de contenidos.
* Archivos de cómics (`.cbz`, `.cbr`)
* Archivos de ayuda CHM (`.chm`)
* Libros DAISY (`.opf`, `.zip`)
* Libros eBraille, leídos en impresión cuando la incluyen, y de lo contrario retrotransducidos con el código braille que nombran (`.ebrl`, o el `.opf` de uno que no esté comprimido)
* Libros EPUB (`.epub`, o el `.opf` de uno que no esté comprimido)
* Libros FB2 (`.fb2`)
* Manuales GNU Info (`.info`, comprimidos o no, y manuales divididos abiertos desde cualquiera de sus partes)
* Documentos HTML (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Libros Kurzweil 1000, con sus marcadores como tabla de contenidos, sus enlaces y sus notas de texto (`.kes`)
* Páginas de manual, tanto `man` como BSD `mdoc` (`.1` a `.9`, `.man`, `.roff`, y las formas comprimidas de cada una)
* Documentos Markdown (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Documentos Microsoft Word (`.docx`, `.docm`, `.doc`)
* Audiolibros M4B (`.m4b`)
* Libros MOBI/Kindle (`.mobi`, `.azw`, `.azw3`)
* Audiolibros MP3 (`.mp3`)
* Presentaciones OpenDocument (`.odp`, `.fodp`)
* Archivos de texto OpenDocument (`.odt`, `.fodt`)
* Archivos y libros de ayuda OS/2, con sus imágenes (`.inf`, `.hlp`)
* Documentos PDF (`.pdf`)
* Archivos de ayuda Qt, la documentación que leen Qt Assistant y Qt Creator, como la del propio Qt y CMake (`.qch`)
* Libros QRead, las copias que QRead guardó de cada libro que abrió (`.qrd`)
* Presentaciones PowerPoint (`.pptx`, `.pptm`, `.ppt`)
* Archivos RAR de libros, que se abren como lo hace un zip, con una lista para elegir cuando uno contiene varios (`.rar`)
* Documentos reStructuredText (`.rst`, `.rest`)
* Documentos RTF (`.rtf`)
* Documentos Windows Write (`.wri`)
* Archivos WinHelp (`.hlp`)
* Documentos XPS y OpenXPS (`.xps`, `.oxps`)
* Archivos de texto plano y registros (`.txt`, `.log`)

## Escaneando documentos

Archivo > Escanear documento escanea papel con tu escáner y lo abre como un documento que puedes leer, buscar y exportar. Paperback utiliza la compatibilidad de escaneo integrada en tu sistema: Windows Image Acquisition en Windows, Image Capture en macOS y SANE en Linux. Los escáneres de red que funcionan con la aplicación de escaneo integrada de tu sistema también funcionan aquí, sin necesidad de controladores adicionales. Nunca aparece una ventana de escáner: Paperback describe cada paso en su lugar.

### Elegir un escáner

La primera vez, Paperback busca escáneres, lo que puede tardar unos segundos, y los lista. Después usa el escáner que usaste la última vez, así que escanear es un elemento de menú y una pulsación de Enter. Para usar un escáner diferente, elige Buscar otros escáneres en el diálogo Escanear documento.

En el diálogo Escanear documento eliges:

* Origen: Plano (el vidrio), Alimentador de documentos, un lado, o Alimentador de documentos, ambos lados. Solo se listan los orígenes que tiene tu escáner.
* Color: Escala de grises, el predeterminado, o Color. OCR lee tanto escala de grises como color, y las páginas en escala de grises ocupan un tercio del tamaño.
* Resolución: 300 DPI de forma predeterminada, que es con lo que OCR funciona mejor. No todos los escáneres ofrecen todas las resoluciones; si el tuyo no lo hace, Paperback te lo indicará.
* Omitir páginas en blanco, para el alimentador de documentos. Está desactivado a menos que lo actives. Ver más abajo.

Paperback recuerda estas configuraciones para cada escáner por separado.

### Escaneando desde el plano

Coloca una página boca abajo sobre el cristal y elige Escanear. Paperback la escanea, la lee con OCR, abre el documento y te dice el número de página y cuántas palabras encontró, por ejemplo "Página 1: 245 palabras." Para idiomas escritos sin espacios entre palabras, como el chino, el japonés o el tailandés, cuenta caracteres en su lugar. Luego coloca la siguiente página sobre el cristal y presiona Enter para escanearla, o presiona Escape para terminar. Cuando termines, se te lleva al documento, en la primera página.

### Escaneando desde el alimentador automático de documentos

Carga las páginas y elige Escanear. Paperback las escanea todas, anuncia la primera página mientras se lee su texto y luego dice cuántas páginas tiene hasta el momento cada pocos segundos, para que la síntesis de voz no se quede atrás del alimentador. Todas las páginas se conservan; una sin nada en ella se anota como vacía, ya que podría estar boca abajo. Cuando el alimentador está vacío, te dice cuántas páginas escaneó, seguido de cualquier cosa que haya notado sobre páginas concretas (giradas, vacías, no alineadas). Para escanear más páginas en el mismo documento, cárgalas y presiona Enter; presiona Escape para terminar. Si presionas Escape mientras el alimentador aún está escaneando, Paperback pregunta antes de detenerlo.

Alimentador de documentos, ambos lados, escanea el frente y el reverso de cada hoja y conserva ambos.

Si marcas Omitir páginas en blanco, Paperback deja fuera las páginas o lados en blanco, de modo que un montón impreso por una sola cara aparece solo con sus páginas impresas, y con ambos lados, sin importar cómo lo hayas cargado. Una página cuenta como en blanco si no tiene tinta, o si su única tinta es transparencia del otro lado de un papel delgado. Una página con tinta que OCR no puede leer, como una foto, escritura a mano, una tabla de cifras o un idioma para el que OCR no está configurado, se conserva y se anota como sin texto encontrado. La opción está desactivada de forma predeterminada, ya que una página con solo una firma tenue podría seguir viéndose en blanco. Con ella activada, al final Paperback resume, por ejemplo "5 hojas, 7 páginas, 3 lados en blanco omitidos." Si varias páginas seguidas tienen tinta pero no texto legible, Paperback menciona que el idioma de OCR podría no coincidir con el documento.

El documento se abre después de que se haya leído la primera página, y las páginas posteriores aparecen en él a medida que se leen, para que pueda ver lo que hay mientras se escanean las demás. Mientras la ventana Escaneando está abierta, el documento se pone al día cada segundo aproximadamente; después de cerrarla, las páginas que aún se están leyendo se agregan una vez que todas estén terminadas, para que el texto bajo su cursor no cambie mientras lee, y Paperback le dice el recuento final de páginas entonces. Hasta ese momento no puede guardar ni cerrar el escaneo, y salir pregunta primero, ya que las últimas páginas se perderían.

Si una página no se puede guardar, por ejemplo porque el disco está lleno, Paperback detiene el escaneo y lo dice; las páginas anteriores están seguras.

### Cuando una página requiere atención

Paperback te indica, en palabras claras, cuando algo en una página se ve mal:

* Una página boca abajo o de lado se gira automáticamente hacia arriba, y Paperback lo comunica brevemente, por ejemplo "Página 3 estaba boca abajo; corregida." No necesitas hacer nada.
* Una página vacía suele ser una colocada boca abajo. En el cristal, Paperback se detiene y pregunta: voltea la página y elige Volver a escanear, o elige Omitir para dejarla fuera. Desde el alimentador de documentos, una página vacía se conserva y se anuncia como vacía, a menos que Omitir páginas en blanco esté activado, en cuyo caso se deja fuera y se cuenta.
* Muy poco texto, o texto que toca el borde del escaneo, puede significar que la página no está alineada. Paperback lo comunica pero no se detiene: en el Plano, aparece un botón Escanear de nuevo junto a Página Siguiente. Endereza la página y elige Escanear de nuevo para escanearla de nuevo en su lugar, o simplemente presiona Enter para ir a la siguiente página. Del alimentador automático te indica qué página fue.

### Guardando lo que escaneaste

Un escaneo nuevo es un trabajo en progreso, guardado en la carpeta `scans` en la carpeta de configuración de Paperback hasta que lo guardes. Para conservarlo, elige Archivo > Guardar escaneo como y selecciona dónde irá. Se guarda como un archivo de cómic (`.cbz`) de las imágenes de página, que Paperback y otros lectores de cómics abren. El texto que Paperback leyó se almacena dentro del archivo, junto a cada página, por lo que reabrirlo, incluso en otra computadora, no ejecuta OCR de nuevo; otros lectores de cómics simplemente lo ignoran. Después de guardar, la copia guardada es la que está abierta en Paperback.

Para enviar o imprimir un escaneo, elige otro tipo de archivo en Guardar escaneo como:

* Imágenes JPEG (`.jpg`) guarda cada página como una imagen. Una sola página se guarda con el nombre que indiques, y si son varias, cada una recibe su número después, como `Receipt 1.jpg` y `Receipt 2.jpg`.
* Documentos PDF (`.pdf`) conserva todas las páginas juntas en un solo archivo, cada una con su tamaño en papel.

Ambos contienen solo imágenes de las páginas, no el texto que Paperback leyó, por lo que el escaneo sigue abierto y se sigue contando como sin guardar. Si guardas uno de estos al preguntarte por cerrar un escaneo sin guardar, Paperback cierra el escaneo y lo elimina una vez guardado el archivo.

Cuando cierras un escaneo que no has guardado, Paperback te pregunta si deseas guardarlo primero. Si eliges No guardar, el escaneo se elimina.

Paperback nunca elimina un escaneo que no hayas elegido eliminar. Un escaneo aún abierto cuando cierras la aplicación vuelve la próxima vez si Paperback está configurado para reabrir tus documentos. De lo contrario, o si no se reabrió, Paperback te dice al iniciar cuántos escaneos sin guardar encontró de la última vez y te ofrece abrirlos: elige Abrir, Eliminar (que te pide que confirmes), o Guardar para después para que se te pregunte de nuevo la próxima vez. Si Paperback se cerró inesperadamente mientras añadía una página, el escaneo se repara al siguiente inicio: cada página que estaba completa se conserva, y Paperback te lo comunica.

Para guardar solo el texto, usa Archivo > Exportar a Texto Plano o Exportar a Markdown. Para leer una página de nuevo, usa Reconocer página actual (`Ctrl+Shift+R`).

En Linux, escanear requiere SANE: instala `sane-utils` y `sane-airscan` para escáneres de red desde tu gestor de paquetes. Si SANE no está instalado, Paperback te lo comunica.

## Atajos de teclado

Paperback está diseñado para su uso primero por teclado. Aquí se encuentran los atajos actuales.

Los atajos siguientes son para Windows. Donde macOS difiere, el equivalente se indica entre paréntesis — principalmente porque Ctrl+G, Ctrl+W, y Alt+Left/Right ya están reclamados por otras convenciones del sistema u otras aplicaciones en esa plataforma.

Los atajos de puntuación se nombran según las teclas de un teclado estadounidense. En otro diseño, presiona la tecla en el mismo lugar, sea cual sea su etiqueta: en un teclado húngaro, la tecla etiquetada `é` funciona como `;` y la etiquetada `á` como `'`, así que `Ctrl+'` significa Ctrl y la tecla `á`. En Windows y macOS, los menús muestran en su lugar las teclas que usa tu propio diseño, y en Windows Personalizar atajos de teclado también.

### Menú Archivo

* `Ctrl+O`: Abrir un documento.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Abrir un documento desde un enlace web.
* Escanear documento y Guardar escaneo como no tienen atajos propios; puedes asignarles uno en Personalizar atajos de teclado.
* `Ctrl+F4` (macOS: `Cmd+W`): Cerrar el documento actual.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Cerrar todos los documentos abiertos.
* `Ctrl+Shift+T`: Reabrir el último documento cerrado.
* `Ctrl+R`: Mostrar el diálogo "Todos los documentos" (desde Documentos recientes).
* `Ctrl+Shift+C`: Abrir carpeta contenedora.
* `Ctrl+Shift+E`: Exportar datos de documentos (`.paperback`).
* `Ctrl+Alt+E`: Exportar marcadores y notas como un archivo de texto legible o HTML.
* `Ctrl+Shift+I`: Importar datos de documentos (`.paperback`).
* `Ctrl+E`: Exportar el documento actual a texto plano.
* `Ctrl+Q`: Salir (solo Windows; en macOS está en el menú de la app).

### Menú Editar

* `Ctrl+F`: Mostrar el diálogo Buscar.
* `F3` (macOS: `Cmd+G`): Buscar siguiente.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Buscar anterior.
* `Alt+F9` (macOS: `Cmd+F9`): Marca el inicio de una selección, de modo que todo desde aquí hasta donde llegues pueda copiarse de una vez.
* `Alt+F10` (macOS: `Cmd+F10`): Copia todo desde el inicio marcado de la selección hasta la posición actual.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Vuelve al inicio marcado de la selección, dejando la marca en su lugar.
* `F6`: Expande la selección de forma incremental por palabra, oración, línea, párrafo, página y documento completo. En macOS y Linux se omite el paso de línea, ya que seleccionaría el mismo texto que el paso de párrafo.
* `Shift+F6`: Reduce la selección incremental un nivel, restaurando los límites de la selección anterior.
* `Ctrl+F6` (macOS: `Cmd+F6`): Lee el texto seleccionado actualmente (anunciando solo lo que está seleccionado, como "Página seleccionada.", "2 páginas seleccionadas." o "Documento seleccionado.", cuando la selección son páginas completas o el documento completo).

### Vista

* `F5`: Vuelve a leer el documento actual desde el disco, o lo descarga de nuevo si se abrió desde un enlace. Funciona tanto si "Automatically reload changed documents" está activado como si no en Configuración.
* `Ctrl+Alt+W`: Alterna el ajuste de línea.
* `F11` (macOS: `Control+Cmd+F`, es decir, Control+Command+F): Activar/desactivar pantalla completa.
* `Ctrl+Shift+V`: Abre el contenido actual en Vista web.
* `Ctrl+U`: Ver el origen del documento en una pestaña nueva.

Si las letras de un documento de texto plano, HTML, Markdown o reStructuredText se ven mal, elige la codificación de caracteres en la que se escribió desde Ver > Reabrir con codificación. Paperback vuelve a leer el documento con esa codificación y la recuerda para ese documento. Detectar automáticamente vuelve a dejar que Paperback la determine.

### Menú Ir

* `Ctrl+T`: Mostrar tabla de contenidos.
* `F7`: Mostrar lista de elementos.
* `Ctrl+G` (macOS: `Cmd+L`): Ir a la línea.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Ir al porcentaje.
* `Ctrl+P`: Ir a la página (cuando sea compatible con el documento actual).
* `=`: Anuncia tu porcentaje de lectura actual y página, por ejemplo, "15%, página 30". La página se omite para documentos que no tienen números de página. En un audiolibro, después viene cuánto tiempo llevas y cuánto dura en total, por ejemplo, "15%, 1:02:03 de 10:30:00".
* `Alt+Left` (macOS: `Cmd+[`): Ir atrás en el historial de navegación.
* `Alt+Right` (macOS: `Cmd+]`): Ir adelante en el historial de navegación.
* `[`: Sección anterior.
* `]`: Sección siguiente.
* `Shift+H`: Encabezado anterior.
* `H`: Encabezado siguiente.
* `Shift+1` a `Shift+6`: Encabezado anterior de nivel 1-6.
* `1` a `6`: Encabezado siguiente de nivel 1-6.
* `Shift+P`: Página anterior.
* `P`: Página siguiente.
* `Shift+K`: Enlace anterior.
* `K`: Enlace siguiente.
* `Shift+G`: Imagen anterior.
* `G`: Imagen siguiente.
* `Shift+F`: Figura anterior.
* `F`: Figura siguiente.
* `Shift+T`: Tabla anterior.
* `T`: Tabla siguiente.
* `Shift+M`: Fórmula anterior.
* `M`: Fórmula siguiente.
* `Shift+S`: Separador anterior.
* `S`: Separador siguiente.
* `Shift+L`: Lista anterior.
* `L`: Lista siguiente.
* `Shift+I`: Elemento de lista anterior.
* `I`: Elemento de lista siguiente.
* `Shift+,`: Ir al inicio del contenedor actual (lista o tabla).
* `,`: Ir más allá del final del contenedor actual (lista o tabla).

### Marcadores

* `Ctrl+Shift+B`: Activar/desactivar marcador en la selección/cursor actual.
* `Ctrl+Shift+N`: Añadir o editar nota de marcador en la selección/cursor actual.
* `Shift+B`: Marcador anterior.
* `B`: Marcador siguiente.
* `Shift+N`: Nota anterior.
* `N`: Nota siguiente.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, es decir, la tecla Control física en lugar de Cmd): Ver texto de nota en la posición actual.
* `Ctrl+B`: Ir a todos los marcadores y notas.
* `Ctrl+Alt+B`: Ir solo a marcadores.
* `Ctrl+Alt+M`: Ir solo a notas.
* `/`: Establecer el marcador temporal.
* `\`: Ir al marcador temporal.

### Menú Audio

* `Ctrl+Space` (macOS: `Control+Space`, es decir, la tecla Control física, ya que Cmd+Space abre Spotlight): Reproducir/pausar narración de audio.
* `Ctrl+J`: Ir a un tiempo en la grabación. Escríbelo como `1:23:45`, `23:45` o `45` segundos, o pon `+` o `-` delante para moverte desde donde estás, p. ej. `+5:00`. El diálogo muestra cuánto llevas y cuánto dura el libro.
* `Shift+=`: Di qué tan lejos estás en este capítulo y cuánto queda, p. ej. "Capítulo 3, 4:10 de 12:00, 7:50 restante". En un libro sin audio grabado, el porcentaje a través del capítulo y las palabras que quedan en él, p. ej. "Capítulo 3, 42%, 1850 palabras restantes".
* `'`: Avanzar narración de audio.
* `;`: Retroceder narración de audio.
* `Shift+'`: Aumentar la cantidad de búsqueda de audio.
* `Shift+;`: Disminuir la cantidad de búsqueda de audio.
* `Ctrl+Shift+.`: Acelerar narración de audio.
* `Ctrl+Shift+,`: Desacelerar narración de audio.
* `Ctrl+'`: Aumentar volumen de narración de audio.
* `Ctrl+;`: Disminuir volumen de narración de audio.

### Menú Herramientas

* `Ctrl+W` (macOS: `Control+W`, es decir, la tecla Control física en lugar de Cmd): Mostrar conteo de palabras del documento actual.
* `Ctrl+I`: Mostrar información del documento.
* `Ctrl+Shift+O`: Reconocer un rango de páginas PDF escaneadas con OCR.
* `Ctrl+Shift+R`: Reconocer la página PDF o cómic en la que se encuentra el cursor con OCR, reemplazando cualquier texto que ya tenga.
* `Ctrl+Shift+S`: Activar/desactivar temporizador de reposo.
* `Ctrl+,`: Abrir Configuración (macOS: en el menú de la aplicación).

### Menú Ayuda

* `Ctrl+F1`: Mostrar diálogo Acerca de.
* `F1`: Ver ayuda en su navegador predeterminado.
* `Shift+F1`: Ver ayuda en Paperback.
* `Ctrl+Shift+U`: Buscar actualizaciones.
* `Ctrl+D`: Abrir la página de donaciones en su navegador predeterminado.

### Teclas adicionales para la vista de documento

* `Delete` / `Numpad Delete` en el control de pestaña: Cerrar la pestaña del documento seleccionado.
* `Ctrl+1` a `Ctrl+9` (macOS: `Cmd+1` a `Cmd+9`) en el texto del documento o en el control de pestaña: Ir a los primeros nueve documentos abiertos, en el orden en que se abrieron.
* `Ctrl+Tab` y `Ctrl+Shift+Tab`: Ir al siguiente o anterior documento abierto, ajustándose en cualquiera de los extremos.
* `Enter` o `Space` en el texto del documento: Seguir un enlace o abrir una vista de tabla o fórmula en el cursor.
* `Enter` en una página PDF escaneada: Reconocer la página con OCR.
* `Enter` en una imagen que no sea un enlace: Mostrar el texto reconocido en la imagen, en una vista que `Escape` cierra. La imagen en sí se deja sin cambios y el texto del documento no se modifica.
* `Shift+F10` o la tecla Menú/Aplicación en el texto del documento: Abrir el menú contextual. En una imagen en un PDF, EPUB, HTML, Markdown, CHM, FB2 o cómic, también ofrece guardar la imagen en un archivo y, en Windows y macOS, leer el texto que contiene, que es la forma de leer una imagen que también es un enlace.

## Actualizaciones

Paperback busca actualizaciones al iniciarse, a menos que lo desactives en la pestaña General de Configuración. Si rechazas una actualización, espera 12 horas antes de volver a preguntar al iniciarse. En la misma pestaña, puedes cambiarlo a 1 hora o 1 día, o hacer que pregunte la próxima vez que se inicie. Buscar actualizaciones, en el menú Ayuda, siempre busca de inmediato.

## Scribe para Documentos

Scribe para Documentos es el servicio en línea de Pneuma Solutions para hacer documentos accesibles: lee páginas escaneadas y describe imágenes. En Windows y macOS, Paperback puede enviarle un documento y leer lo que devuelve. Necesita una cuenta de Scribe, y cada conversión usa una de sus páginas de Scribe por cada página del documento.

* **Iniciando sesión:** en la pestaña Scribe de Configuración, Iniciar sesión abre su navegador. Inicie sesión allí y luego vuelva a Paperback. La pestaña muestra entonces su cuenta y cuántas páginas le quedan, y Administrar cuenta abre su cuenta en el sitio web de Scribe. Paperback guarda el inicio de sesión en Administrador de credenciales en Windows y en Keychain en macOS, y Cerrar sesión lo olvida.
* **Valores predeterminados de conversión:** la pestaña Scribe también establece los valores predeterminados de su cuenta para las nuevas conversiones: el idioma y dialecto, la voz, su género y velocidad de locución, y la tabla braille y celdas por línea. El sitio web y las aplicaciones de Scribe comparten estos valores predeterminados. Se guardan cuando elige Aceptar.
* **Servicios > Scribe > Convertir documento** convierte el documento abierto u otro que elijas. Antes de comenzar, Paperback indica cuántas páginas usará y cuántas te quedan. Si no tienes suficientes, Scribe convierte una vista previa gratuita de las primeras páginas. La conversión se rellena a medida que Scribe envía las páginas, por lo que puedes comenzar a leer antes de que termine. En un PDF, la barra de estado muestra cuánto se ha convertido. Una conversión del documento abierto aparece en la pestaña de ese documento.
* **Servicios > Scribe > Mis documentos** lista los documentos de tu cuenta de Scribe, para abrir uno de nuevo, guardarlo en un archivo o moverlo a la papelera. "Guardar como" guarda un libro EPUB, un documento de Word, un PDF, una página web, un archivo braille, un libro hablado DAISY, un audio MP3 o un libro MOBI, y después ofrece abrirlo. Crear el archivo puede tardar un poco. Si cancelas, Scribe continúa, y al elegir "Guardar como" de nuevo se retoma desde ese punto. Scribe elimina un documento de la papelera definitivamente después de 7 días.

Paperback no guarda ninguna copia de una conversión: permanece en tu cuenta de Scribe. Para conservar la posición de lectura y los marcadores en una conversión, guárdala como archivo y lee ese archivo.

## iOS y Android

Las aplicaciones de iOS y Android utilizan el mismo motor de lectura que la versión de escritorio, por lo que abren los mismos formatos y recuerdan tu lugar de la misma manera. Están diseñadas para usarse con VoiceOver en iOS y TalkBack en Android.

### Abriendo documentos

* Usa el botón Libro abierto, o abre un documento desde la aplicación Archivos u otra aplicación y elige Paperback.
* Sin ningún documento abierto, Probar un libro de muestra abre la edición ilustrada de *Alice's Adventures in Wonderland* que viene con la aplicación. En iOS se guarda en la carpeta de Paperback en la aplicación Archivos, por lo que puedes eliminarlo allí.
* En Android, puedes activar el navegador de archivos en la aplicación en Configuración. Requiere el permiso Acceso a todos los archivos y abre archivos grandes directamente sin copiarlos primero.
* Mantén presionado el botón Abrir libro, o usa sus acciones del lector de pantalla, para importar o exportar los datos de un documento (`.paperback`), los mismos archivos que usa la aplicación de escritorio. En iOS, también abren Documentos recientes, y en Android también abren un documento desde un enlace web.

### Leyendo y escuchando

Cada aplicación tiene dos formas de leer un documento. En modo texto, lees el texto con tu lector de pantalla. En modo lectura en voz alta, Paperback lee el texto por ti con la voz que selecciones en Configuración, y continúa en segundo plano y desde la pantalla de bloqueo. El interruptor Escuchar y Leer bajo las pestañas cambia entre ellos.

Los audiolibros, como DAISY, M4B y libros MP3, reproducen su propia grabación en su lugar.

En modo lectura en voz alta, el capítulo en el que estás aparece nombrado en la parte superior de la pantalla, y un control deslizante Progreso del libro muestra qué tan avanzado estás en el libro. Desliza hacia arriba o hacia abajo sobre él, o arrástralo, para moverte por el libro un porcentaje a la vez, o por la grabación en un audiolibro. En Android, Mostrar progreso del capítulo bajo el control deslizante muestra qué tan avanzado estás en el capítulo y cuántas palabras quedan, por ejemplo "Capítulo 3, 42%, 1.850 palabras restantes". En un audiolibro muestra la hora, por ejemplo "Capítulo 3, 4:10 de 12:00, 7:50 restantes". Tócalo de nuevo para ocultarlo.

### La barra de lectura

La barra en la parte inferior de la pantalla tiene, de izquierda a derecha:

* La unidad de navegación, como párrafo, encabezado, página o enlace. Desliza hacia arriba o hacia abajo en ella para cambiarla.
* Botones anterior, reproducir y siguiente. Anterior y siguiente se mueven por la unidad de navegación.
* La velocidad de habla. Desliza hacia arriba o hacia abajo en ella para cambiar la velocidad a la que Paperback lee.

También puedes deslizar hacia arriba o hacia abajo en el botón reproducir para moverte por la unidad de navegación, sin necesidad de alcanzar los botones anterior y siguiente. Si eso es todo lo que usas, la configuración Ocultar botones anterior y siguiente los quita del camino de tu lector de pantalla. La configuración Deslizar hacia arriba avanza elige hacia dónde va un deslizamiento.

### Marcapáginas y notas

El botón de marcador en la parte superior de la pantalla marca tu lugar. Tócalo para marcar el párrafo en el que estás, y tócalo de nuevo para eliminar el marcador. Tu lector de pantalla dice Selected cuando el párrafo ya tiene uno. Eliminar un marcador que tiene una nota te pregunta primero.

* En el modo leer en voz alta, el marcador va al inicio del párrafo que se está leyendo, por lo que volver a él lee ese párrafo de nuevo desde el principio. En el modo texto, va en el párrafo en el que estás.
* En un audiolibro sin texto, como un libro MP3, el marcador guarda la hora exacta, como lo hace en el escritorio.
* Mantén presionado el botón de marcador, o usa sus acciones del lector de pantalla, para agregar o editar una nota, o para abrir la lista de Marcadores. Mientras escribes una nota, la lectura se pausa y se reanuda cuando cierras la nota.
* En el modo leer en voz alta, la nota de un párrafo se muestra debajo de él. Toca la nota para editarla.
* En el modo texto, cada párrafo tiene acciones del lector de pantalla para agregar o eliminar un marcador y para agregar o editar una nota. En iOS, un párrafo marcado dice Bookmark, o su nota, después de su texto, y el rotor de Marcadores se mueve entre ellos.
* **Marcadores** en el menú Más opciones lista cada marcador y nota, con Todos, Marcadores y Notas para filtrarlos. Se abre en el que está más cerca de donde estás. Elige uno para ir a él. Desliza sobre un marcador en iOS, o mantenlo presionado en Android, o usa las acciones del lector de pantalla, para editar su nota o eliminarlo.
* Una vez que un documento tiene marcadores, Marcador se une a las unidades de navegación en la barra de lectura, por lo que anterior y siguiente se mueven entre ellos.

Los marcapáginas y notas son los mismos que usa el escritorio, por lo que viajan entre ellos en el archivo `.paperback` de un documento.

### Más opciones

El menú Más opciones es donde vive todo lo demás, agrupado en Navegar y Este libro. Algunos elementos funcionan un poco diferente en cada aplicación.

* **Lectura en voz alta (Android, en Leer):** inicia y pausa la lectura en voz alta sin salir de Leer.
* **Tabla de Contenidos:** los capítulos del libro, abiertos en el que estás leyendo. Elige uno para ir directamente a él. Las entradas que tienen capítulos bajo ellas pueden expandirse y colapsarse con las acciones del lector de pantalla.
* **Marcadores:** tus marcadores y notas en este documento, descritos arriba.
* **Elementos:** una lista de los encabezados o enlaces del documento. Cambia entre los dos con el selector de Tipo en iOS, o las pestañas en Android, luego elige uno para ir a él.
* **Buscar:** escribe qué buscar, o elige una búsqueda anterior en el Historial de búsquedas, y elige si deseas coincidir mayúsculas y minúsculas, coincidir solo palabras completas, o usar una expresión regular. Buscar anterior y Buscar siguiente saltan a una coincidencia y dicen dónde aterrizó, y Buscar permanece abierto para que puedas continuar. En modo de lectura en voz alta, Buscar también aparece como una unidad de navegación en la barra de lectura, para que puedas recorrer las coincidencias desde allí también. **Dejar de leer después de coincidencias de búsqueda** en Configuración bajo Síntesis de voz está activado por defecto y se detiene después de leer el párrafo que contiene una coincidencia. Desactívalo para continuar leyendo desde la coincidencia mientras los controles anterior y siguiente de la barra de lectura todavía navegan por Buscar.
* **Ir a:** salta a una línea, una página, o un porcentaje a través del documento. Elige cuál con el selector de Modo.
* **Documentos recientes** (en iOS, con una pulsación larga en el botón Abrir libro; sin ningún documento abierto, los últimos también aparecen en la pantalla principal)**:** cada documento que has abierto, cada uno marcado como actualmente abierto, cerrado o archivo faltante. Cada uno tiene dos acciones del lector de pantalla: Eliminar lo quita de la lista y Localizar te permite encontrar un documento cuyo archivo se ha movido. Borrar documentos recientes vacía la lista sin eliminar ningún documento.
* **Cerrar todo** (en iOS, con una pulsación larga o una acción del lector de pantalla en cualquier pestaña, si hay más de una abierta)**:** cierra todos los documentos abiertos.
* **Reabrir con codificación** (Android, en documentos de texto plano, HTML, Markdown y reStructuredText)**:** vuelve a leer el documento con la codificación de caracteres que elijas, para uno cuyas letras se ven mal, y la recuerda para ese documento.
* **Información del Documento:** el título, el autor, el nombre del archivo, qué tan lejos estás en el documento, y los recuentos de palabras, líneas y caracteres. Para un audiolibro, también muestra cuántos archivos tiene y, cuando Paperback puede determinarlo, cuánto tiempo se ejecutan en total y en promedio.
* **Exportar:** guarda el documento como texto sin formato, HTML, o Markdown.
* **Temporizador de Reposo:** detiene la lectura después de 5, 10, 15, 30, 45, o 60 minutos, o un tiempo propio. Ábrelo de nuevo mientras se está ejecutando para ver cuánto tiempo queda, o para cancelarlo.
* **Ayuda:** abre este archivo léeme.
* **Configuración:**
    * **Síntesis de voz:** la voz, la velocidad del habla, y el tono, un botón Reproducir muestra para escucharlos, y la pausa entre párrafos. Android también te permite elegir el motor de síntesis de voz. En iOS, aquí también está el diccionario de voz: reglas que cambian cómo se pronuncian las palabras, para cada voz o solo algunas.
* **Legibilidad:** tamaño del texto, espaciado de líneas, espaciado de párrafos, alineación, texto de alto contraste, una fuente con serifa y una Página de papel cálida, activada de forma predeterminada. iOS también tiene apariencia clara y oscura. Ambas aplicaciones dibujan las imágenes de un libro en Leer, donde tu lector de pantalla sigue leyendo sus descripciones.
    * **Comportamiento:** si reabrirás tus documentos cuando la aplicación se inicia, en qué dirección un deslizamiento en el botón de reproducción se mueve, y si ocultar los botones anterior y siguiente. Android también tiene el navegador de archivos en la aplicación aquí.

### Teclados y auriculares

Con un teclado, los atajos de escritorio para abrir libros, documentos recientes, Buscar, Ir a, la tabla de contenidos, el recuento de palabras (en Android), la información del documento, exportar y el temporizador de suspensión funcionan todos, usando `Cmd` en lugar de `Ctrl` en iOS. También funcionan las teclas de una sola letra para moverse por encabezado, página, enlace y el resto, y `Space` reproduce y pausa. Las teclas de marcador coinciden con las del escritorio: `B` y `Shift+B` se mueven al siguiente marcador y al anterior, `N` y `Shift+N` a la siguiente nota y a la anterior, `Ctrl+Shift+B` añade o elimina un marcador, `Ctrl+Shift+N` añade o edita una nota, y `Ctrl+B` abre la lista de Marcadores. En iOS, las teclas de una sola letra solo llegan a Paperback mientras la Quick Nav de una sola letra de VoiceOver esté desactivada.

En Android, un botón de auriculares reproduce y pausa con una pulsación, avanza con dos y retrocede con tres.

## Idiomas compatibles

Paperback está traducido a muchos idiomas diferentes, y se añaden más constantemente. A continuación se proporciona una lista completa.

Para aprender cómo contribuir, consulte nuestra [Guía de traducción](translating.md).

* Bosnio
* Checo
* Holandés
* Finlandés
* Francés
* Alemán
* Húngaro
* Japonés
* Polaco
* Portugués (Brasil)
* Ruso
* Chino simplificado
* Serbio
* Español
* Ucraniano
* Vietnamita

## Créditos

### Desarrollo
* Quin Gillespie: desarrollador principal y fundador del proyecto.
* Aryan Choudhary: colaborador principal.

### Donaciones
Las siguientes personas han realizado donaciones de algún tipo al desarrollo de Paperback. Si haces una donación, tu nombre no se añadirá automáticamente aquí; solo añado a las personas que quieren que su donación sea pública.

Nota: Considero que ser patrocinador público en GitHub es motivo para inclusión automática en esta lista.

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

## Registro de cambios

El [registro de cambios](https://paperback.dev/changelog-es.html) recoge las novedades de cada versión.
