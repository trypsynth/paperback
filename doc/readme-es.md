<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,f997a1b8); please review and edit as needed -->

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

### Versión 1.3

#### Añadido

##### iOS
* Un interruptor Escuchar y Leer bajo las pestañas sustituye los elementos de modo del menú. Escuchar muestra el capítulo y un pasaje más largo, con un control deslizante a lo largo del libro, y los controles de la barra de lectura parecen botones.
* Leer dibuja las imágenes de un libro, con sus descripciones como pies de imagen.
* Los colores propios de Paperback, una cálida Página de papel y una fuente con serifa a elegir para el texto de los libros. En un iPad, las líneas mantienen un ancho cómodo.
* Sin ningún libro abierto, Paperback explica qué hace, ofrece Abrir un libro y ofrece Probar un libro de muestra, que abre una edición ilustrada de Alicia en el país de las maravillas.

##### Escaneando
* Guardar escaneo como también guarda un escaneo como imágenes JPEG o como PDF. Estos conservan solo las imágenes, no el texto reconocido.
* En Windows, Escanear documento funciona con cámaras de documentos, como PEARL de Freedom Scientific. Cada pulsación de Escanear siguiente página toma una foto, y la imagen se aclara para el OCR.

##### Leer en voz alta
* En Windows, las voces de 32 bits también leen en voz alta. Los sintetizadores SAPI 4, como Microsoft Sam, Mary y Mike, TruVoice e IBM ViaVoice, tienen su propio motor en la pestaña Audio de Configuración una vez instalados, y las voces SAPI 5 de 32 bits aparecen junto con las demás en SAPI 5. El nombre de cada voz SAPI 5 indica si es de 32 o de 64 bits, y una casilla de verificación oculta las voces de 32 bits que también tienen una versión de 64 bits. Si un sintetizador antiguo se bloquea, tu libro sigue abierto y la lectura continúa.

##### Nuevos Formatos
* Archivos braille japoneses de BES y de los editores que lo escriben (`.bes`, `.bet`), retrotraducidos a kana, con los encabezados que marcó el transcriptor.

##### General
* En Windows y macOS, las imágenes se dibujan en el texto, bajo el párrafo al que pertenecen.
* En macOS, VoiceOver dice "link" en los enlaces de un documento y los enumera en su rotor Enlaces, y hacer clic en un enlace lo sigue, como lo hace `Enter`.
* Los libros de Kindle comprados en Amazon y los libros EPUB bloqueados por Adobe, Apple o Readium LCP indican que están protegidos por DRM, en lugar de fallar como si estuvieran dañados.
* Una disposición de página que mantiene cada línea separada en el orden propio del PDF, sin buscar columnas, de modo que una tabla cuyas celdas se ajustan en varias líneas mantiene cada celda unida. Está en la pestaña Documentos de Configuración y en Ver > Disposición de página, y el antiguo ajuste que mantenía las líneas separadas ahora se transfiere a ella. `pb --layout drawn-lines` hace lo mismo.
* Reabrir con codificación, en el menú Ver y en Más opciones en Android, establece la codificación de caracteres de un documento de texto, HTML, Markdown o reStructuredText cuyas letras salen mal. `pb --encoding` hace lo mismo, y `pb --list-encodings` enumera las codificaciones.

#### Cambiado
* Los archivos de texto en una codificación antigua, como Windows-1250 o Windows-1251, se reconocen con más frecuencia cuando están en el idioma que tienen configurado Paperback o tu sistema.
* La vista de lectura tiene un nuevo aspecto predeterminado: ajuste de línea, una fuente más grande, encabezados en negrita, márgenes y un espacio entre párrafos.
* Después de responder No a una actualización, Paperback espera 12 horas antes de volver a preguntar, en lugar de preguntar en cada inicio. Elige 1 hora, 1 día o el siguiente inicio en la pestaña General de Configuración. Buscar actualizaciones sigue comprobando siempre.
* iOS: Más opciones está agrupado, Documentos recientes está en Abrir libro, Cerrar todo está en las pestañas y Recuento de palabras ya no está en el menú. Información del documento sigue mostrando las palabras.
* iOS: la velocidad y el tono del habla en Configuración, y la velocidad de la barra de lectura, son cada uno un control ajustable para VoiceOver, y el control deslizante de progreso dice solo su porcentaje.
* Linux: la instalación hace las mismas preguntas que el instalador de Windows, Paperback aparece en Abrir con para todos los formatos que lee, y los gestores de archivos ahora reconocen los archivos braille, Info, OS/2 y Kindle.

#### Corregido
* Los libros chinos y japoneses cuentan cada carácter y kana como una palabra, por lo que sus recuentos de palabras y tiempos de lectura ya no son mucho más bajos de lo real.
* Un zip de partes de audiolibro creado en un Mac ya no enumera los archivos ocultos del Mac como pistas, y se abre mucho más rápido.
* iOS: los párrafos largos se leen hasta el final en iOS 27.2, en lugar de saltar al siguiente párrafo.
* iOS: la pantalla de bloqueo muestra cuánto has avanzado en un audiolibro y cuánto dura.
* iOS: los libros reabiertos al iniciar aparecen como abiertos en Documentos recientes, cada libro aparece una sola vez, y un libro en la carpeta propia de Paperback se vuelve a encontrar tras una reinstalación.
* Linux: el espaciado de línea y de párrafo funciona.
* Páginas PDF leídas por columnas: un superíndice, como el 2 en O(n²), permanece en su línea en lugar de leerse en una línea aparte, y un número de página situado junto a la última línea de texto se elimina en lugar de leerse en mitad de una frase.

### Versión 1.2

#### Añadido

##### Escaneando
* Archivo > Escanear documento escanea papel desde un escáner de cristal o con alimentador de documentos, por una cara o por ambas, a través del soporte de escaneo propio del sistema, incluidos los escáneres de red. Paperback anuncia cada paso en voz alta, lee todas las páginas con OCR a medida que llegan, gira las páginas que se insertaron al revés o de lado, y abre el escaneo como un documento que puedes leer, buscar y exportar.
* Escanear de nuevo reemplaza una página que salió mal, los lados en blanco se pueden omitir en escaneos de dos caras, y Guardar escaneo como mantiene el escaneo, con su texto, donde elijas. Un escaneo interrumpido por un fallo se recupera hasta su última página completa.

##### Leer en voz alta
* Leer cualquier documento en voz alta, con voces de OneCore o SAPI 5 en Windows y con las voces propias del sistema en macOS. `Ctrl+Space` inicia y detiene la lectura, las teclas de búsqueda saltan párrafos, y las teclas de velocidad y volumen funcionan como lo hacen para los libros de audio.
* Elige la voz, velocidad, tono y pausa entre párrafos en la pestaña Audio de Configuración, pruébalos con un botón de muestra y asigna a un libro su propia voz.
* La lectura comienza en la posición del cursor, comienza de nuevo dondequiera que lo muevas, y mueve el cursor a cada palabra conforme se pronuncia.
* Un diccionario de pronunciación, desde la pestaña Audio de Configuración, cambia cómo se leen las palabras en voz alta: cada regla reemplaza una palabra o un patrón, puede coincidir solo con palabras completas o ser una expresión regular, y puede activarse y desactivarse.

##### Braille
* Los archivos Braille Ready (`.brf`) y los libros PEF se abren retro-traducidos a impresión, en el código braille que elijas en Configuración.
* Los libros eBraille (`.ebrl`) se abren en impresión cuando la incluyen, y de lo contrario se retro-traducen con el código braille que especifican.
* Los libros braille NLS BARD, del zip o su `.bopf`, se abren como un único libro de todos sus volúmenes, en el código braille que especifican los nombres de su paquete.
* Para leer libros braille en una pantalla braille, un ajuste en la pestaña Documentos de Configuración los mantiene en braille, como braille Unicode, para que el lector de pantalla muestre el braille del transcriptor en lugar de traducir la impresión de nuevo a braille. `pb --keep-braille` hace lo mismo.
* Se reconocen los archivos braille escritos en ASCII braille de otro país, como noruego, danés, francés, español, eslovaco, checo o húngaro.

##### Scribe para Documentos
* Convierte documentos con Scribe para Documentos de Pneuma Solutions, en Windows y macOS, desde Servicios > Scribe > Convertir documento, y comienza a leer mientras llegan las páginas. Una conversión del documento abierto aparece en su pestaña.
* Inicia sesión en Scribe en la pestaña Scribe de Configuración, donde también puedes ver las páginas que te quedan y establecer los valores predeterminados de conversión de tu cuenta.
* Servicios > Scribe > Mis documentos abre de nuevo tus conversiones anteriores, o las mueve a la papelera.

##### Nuevos Formatos
* Documentos XPS y OpenXPS.
* Archivos RAR y cómics RAR (`.cbr`).
* Manuales GNU Info, comprimidos o divididos, con sus menús, referencias cruzadas e índice.
* Archivos de ayuda y libros OS/2 (`.inf`, `.hlp`), con sus imágenes y enlaces.
* Libros PalmDOC.
* Páginas `.shtml` y libros EPUB que no están comprimidos, abiertos por su `.opf`.
* Un archivo zip de partes MP3 o M4B se abre como un único audiolibro.
* Archivos de ayuda Qt (`.qch`), la documentación que Qt Assistant y Qt Creator leen, como los propios de Qt y CMake.
* Libros QRead (`.qrd`), las copias que QRead guardó de cada libro que abrió, que se abren donde QRead lo dejó la primera vez.

##### Audiolibros
* Ir a Hora (`Ctrl+J`) salta a una hora, como `1:23:45` o `+5:00`.
* `=` también dice cuánto has avanzado en el libro y cuánto dura, y `Shift+=` dice lo mismo para el capítulo, también en el menú Audio como Announce Chapter Time.
* Ir a Porcentaje reproduce desde ese punto, no desde el inicio del capítulo en el que se encuentra.
* Los botones de reproducir, pausar y saltar de un auricular controlan el libro, y la reproducción se mueve a un nuevo dispositivo de salida predeterminado cuando cambia.

##### General
* Informar de un problema, en el menú Ayuda, envía un informe de qué salió mal, y se ofrece al siguiente inicio después de que Paperback se cierre inesperadamente.
* `Shift+=` en un libro de texto dice cuánto has avanzado en el capítulo y cuántas palabras quedan.
* Las imágenes con una descripción vacía en libros EPUB e HTML se muestran cuando son lo suficientemente grandes para ser contenido, como cartas escaneadas y figuras.
* Las fórmulas dentro de enlaces y celdas de tabla se pueden navegar.
* La exportación HTML conserva las citas en bloque, figuras, listas de definiciones, apartados, saltos de línea, superíndices y subíndices.
* En Windows, los lectores de pantalla dicen "link" en los enlaces de un documento mientras lees, y hacer clic en un enlace lo sigue, como lo hace `Enter`.
* Una configuración de disposición de página para PDF leídos fuera de orden, en la pestaña Documentos de Configuración y para un documento en Vista > Disposición de Página: por columnas encuentra las columnas desde donde se encuentra el texto en lugar de seguir el documento, y puede mantener cada línea separada. Reemplaza la configuración que mantenía las líneas separadas. `pb --layout` hace lo mismo.

##### iOS y Android
* Ir a tiene un modo Tiempo para libros de audio, con `Cmd+J` en un teclado iPad, y la pantalla de reproducción muestra cuánto tiempo lleva y cuánto dura el libro.
* Cada libro recuerda su unidad de navegación.
* Cerrar todo, en el menú Más opciones, cierra todos los documentos abiertos.
* Marcapáginas y notas, desde un botón en la barra superior del lector: mantenlo pulsado, o usa las acciones del lector de pantalla, para añadir una nota o abrir la lista de Marcadores. Son los mismos marcapáginas que guarda el escritorio, así que viajan en archivos `.paperback`, y las teclas de marcapáginas del escritorio funcionan con un teclado.
* Al pulsar el progreso debajo de la barra de lectura en voz alta, se cambia al del capítulo: su nombre, porcentaje y palabras restantes, o sus tiempos en un libro de audio.
* La configuración de Disposición de Página para PDFs leídos fuera de orden está en Configuración, y en el menú Más opciones para un documento PDF o XPS.
* Android tiene un diccionario de voz, en Configuración, y ambas aplicaciones ahora leen sus reglas exactamente como lo hace el escritorio. Las reglas guardadas en iOS se transfieren la primera vez que se abre.

##### pb
* pb es de dos a cuatro veces más rápido en la mayoría de formatos de texto, y convierte tantos documentos a la vez como procesadores haya, o tantos como indique `--jobs`.
* `--braille-table` elige el código de un libro braille, `--list-braille-tables` enumera los códigos, e `--version` indica qué versión de pb es.

#### Changed
* Settings is split into six tabs, one for each kind of setting.
* PDFs, big CHM references, and MOBI books open faster.
* The Windows installer asks about less: Paperback shows in Open with for every format it reads, and setup only offers to make it the default app for EPUB books and PDFs. The Start Menu shortcut is now on by default.
* The Windows installer opens in your Windows display language when Paperback is translated into it, and asks which language to use when it isn't.

#### Corregido

##### General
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

##### Documentos
* Las páginas que utilizan una tabla para su diseño se leen como texto, por lo que Buscar, `Enter` y los encabezados funcionan en ellas.
* Las listas de palabras que reinician su numeración numeran igual cada vez, a partir de su valor de reinicio.
* Las filas de tabla de OpenDocument dentro de filas de encabezado y grupos de filas ya no se descartan.
* Las listas anidadas en libros DTBook mantienen sus niveles.
* Los archivos MOBI dañados ya no causan bloqueos.
* Una página de manual que redirige a una que no está instalada indica qué página.
* Los archivos de texto en una página de códigos de Europa Central u otra página de códigos nacional, y los archivos de texto DOS, se abren con los caracteres correctos en lugar de símbolos dentro de las palabras.
* Una entrada de contenido cuyo anclaje cae dentro de su línea de título, como después de una letra capital, llega al inicio de esa línea, y su encabezado se lee tal como está escrito.
* La exportación de Markdown ya no escribe marcadores de negrita o cursiva vacíos.

##### iOS y Android
* iOS: la lectura en voz alta ya no se detiene después del primer párrafo en iOS 27.3.
* iOS: cerrar un libro descargado lo mantiene cerrado.
* Android: los enlaces, las imágenes y las tablas ya no se colocan incorrectamente después de un emoji en la misma línea.
* Eliminar un documento abierto de Documentos recientes lo cierra, como en Windows.
* iOS: VoiceOver ya no ofrece Eliminar dos veces en Documentos recientes, y Tamaño de texto y Pausa entre párrafos en Configuración son cada uno un control ajustable.

##### Linux
* La compilación de Linux se ejecuta en Ubuntu 24.04 y otros sistemas con su glibc, nuevamente.
* Un archivo enviado a una copia en ejecución se abre inmediatamente.

### Versión 1.1

#### Añadido

##### General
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

##### Nuevos Formatos
* Word para Windows 1 y 2, Word para DOS, Word para Mac 4 y 5, y las ediciones Unicode de Word 6 y 95.
* PowerPoint 95.
* FictionBook comprimido (`.fb2.zip`).
* Libros DAISY 3 que son solo un DTBook en un zip, o solo audio.

##### OCR
* OCR en Linux, a través de Tesseract.
* Reconocer página actual (`Ctrl+Shift+R`) lee de nuevo la página en la que estás, incluso si tiene texto.
* `Enter` en una imagen lee su texto.
* El texto reconocido sigue la disposición de la página y se recuerda, por lo que un documento escaneado se abre con su texto.
* OCR por lotes puede rehacer páginas que tienen texto, lee varias páginas a la vez y se detiene cuando cierras el documento.

##### Libros de Audio
* Velocidades hasta 4x en todas partes, recordadas entre sesiones.
* Controles de volumen.

##### Documentos PDF
* Un nuevo motor PDF: más rápido, utiliza todos los núcleos de CPU y no requiere biblioteca pdfium.
* Encabezados encontrados en páginas sin etiquetar, y títulos mejorados.
* Una configuración para mantener encabezados y pies de página repetidos.

##### Otros documentos
* Word: listas numeradas y con viñetas, notas al pie, notas finales, comentarios, texto alternativo de imágenes, navegación de listas y páginas propias de Word.
* OpenDocument: notas al pie y comentarios después del texto.
* Títulos y autores de los metadatos del documento en Word, PowerPoint, OpenDocument, RTF, Markdown y reStructuredText.
* Comics: título, escritor, tipos de página y marcadores de ComicInfo.xml.
* FB2: encabezados, tabla de contenidos y líneas de verso separadas.
* Las imágenes en libros MOBI, KF8 y DAISY comprimidos se pueden guardar y leer con OCR.
* Matemáticas delimitadas por dólar en Markdown.
* Directivas Sphinx en reStructuredText.
* Las imágenes sin descripción se muestran como [Image].

##### iOS y Android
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

##### macOS
* Una aplicación universal, nativa en Intel y Apple silicon.
* pb se incluye en la aplicación.

##### pb
* Convertir por página, una carpeta completa, una lista de archivos (`--files-from`), o un enlace.

#### Changed
* The menu bar is reorganized into eight menus.
* The status bar says "Progreso" instead of "Leyendo".
* Menu commands announce what they did, instead of being drowned out as the menu closes.
* Updates close Paperback normally and bring it back to the front.
* Huge text files open with a fraction of the memory, and the 4 GB limit is gone.
* MOBI, Word, and HTML conversion, Buscar todo, and Todos los documentos search are faster.
* The Windows executable is 3 MB smaller.

#### Correcciones

##### General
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

##### Documentos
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

##### macOS
* Navegación al inicio de línea, activación por teclado y anuncios de copias.
* El comando del menú de contexto de VoiceOver abre el propio de Paperback.
* Los atajos de menú ya no se anuncian sobre lo que hacen.

##### iOS y Android
* iOS: el lanzamiento ya no se detiene al restaurar libros grandes.
* iOS: se reabre en la pestaña que estabas leyendo, cerrar una pestaña ya no lee el libro anterior, y los Documentos recientes mantienen su orden.
* iOS: los audiolibros ya no se extraen nuevamente en cada lanzamiento.
* iOS: las reglas de expresión regular del diccionario de voz aceptan `\1`.
* Android: leer en voz alta desde documentos protegidos con contraseña.
* Android: la opción Anterior en la parte superior ya no relee el primer párrafo, y el modo de texto ya no ajusta su desplazamiento.
* Android: menor consumo de batería mientras se lee y en pausa.

### Versión 1.0

1.0 es el primer lanzamiento en las cinco plataformas: Windows, macOS, Linux, iOS y Android, con las aplicaciones de iOS y Android en la App Store y Google Play.

#### Añadido

##### General
* Compatibilidad con Linux, como AppImage o tar.gz, con integración de escritorio para que los documentos se abran desde el administrador de archivos.
* Marca el inicio de una selección con `Alt+F9`, copia todo desde allí hasta donde hayas llegado con `Alt+F10`, y vuelve a la marca con `Alt+Shift+F9`, para copiar un largo tramo de texto sin pasar por él con Shift+flecha. Los tres están en Herramientas > Seleccionar y copiar.
* El atajo `=` ahora anuncia la página además del porcentaje, p. ej. "15%, página 30", y permanece como estaba para documentos sin números de página.
* El cuadro Acerca de ahora muestra la licencia de Paperback y todos los traductores.
* Una traducción al ucraniano.

##### Nuevos Formatos
* Archivos de cómics (`.cbz`).
* Audiolibros M4B, divididos en sus capítulos.
* Páginas de manual, tanto `man` como BSD `mdoc`, comprimidas o no.
* Audiolibros MP3, divididos en capítulos cuando el archivo los contiene.
* Documentos reStructuredText.
* Archivos de Windows Write (`.wri`).
* Archivos de WinHelp (`.hlp`).
* Documentos de Word 6 y Word 95.

##### OCR
* Las páginas PDF escaneadas ahora se pueden reconocer con el OCR integrado en Windows y macOS. Presiona `Enter` en una página escaneada para reconocerla, o utiliza Batch OCR (`Ctrl+Shift+O`) para un rango de páginas.

##### Navegación
* Las fórmulas MathML en EPUB y HTML se renderizan como AsciiMath utilizando MathCAT. Utiliza `M` o `Shift+M` para navegar por fórmulas, luego `Enter` o `Space` para abrir el MathML original en Vista de fórmula.
* Un botón Buscar todo en el diálogo Buscar, que enumera cada línea con una coincidencia para que puedas saltar directamente a la que desees.
* Vistas de Tablas, Listas y Páginas en la lista de elementos (`F7`).
* Ir a la línea, Ir a la página e Ir al porcentaje ahora aceptan `+n` y `-n` para moverte en relación con donde estás.
* Los libros EPUB, MOBI y CHM sin encabezados propios ahora obtienen navegación por encabezados a partir de su tabla de contenidos.
* Los libros KF8 (AZW3) ahora admiten navegación por secciones.
* Las páginas EPUB que son solo una imagen ahora muestran una línea para ella, para que puedas aterrizar en ellas en lugar de saltarlas directamente.

##### Audiolibros
* Controles de velocidad de reproducción, desde media velocidad hasta tres veces más rápido. Use `Ctrl+Shift+.` y `Ctrl+Shift+,`, o el menú Herramientas.
* Marcapáginas y notas en libros solo de audio ahora recuerdan la hora exacta en la que los configuró.
* Posición siguiente y anterior (`Alt+Left` y `Alt+Right`) ahora funcionan en audiolibros.
* El progreso a través de un audiolibro ahora se mide por su grabación, por lo que Ir a Porcentaje y la barra de estado coinciden con qué tan avanzado realmente está.

##### Documentos recientes
* Un elemento Limpiar documentos recientes en el submenú Documentos recientes.

##### Documentos PDF
* Una configuración para mantener cada línea de un PDF separada, en lugar de agruparlas en párrafos.
* Las imágenes y figuras en PDF ahora se anuncian.
* Los PDF que contienen estructura de lectura pero no etiquetan sus imágenes ahora anuncian esas imágenes, en lugar de omitirlas completamente del libro.

##### Vista web
* Ahora cualquier documento puede abrirse en la vista web, no solo EPUB, HTML y Markdown.

##### Legibilidad
* Los encabezados ahora se dibujan con un tamaño que coincide con su nivel, y las imágenes y tablas se separan del texto que las rodea.

##### pb
* `pb --list-formats` enumera todos los formatos que pb puede leer.
* pb ahora indica qué archivo no pudo leer y por qué.

#### Corregido

##### General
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

##### Navegación
* `Alt+Left` ahora vuelve a donde saltaste, en lugar de ir a una posición anterior.
* Los sonidos de marcapáginas ahora solo se reproducen cuando te mueves sobre un marcador, no cuando llegas a la línea en la que está.
* Cerrar la tabla de contenidos, la lista de elementos y los diálogos Ir a ahora te lleva directamente a la línea en la que llegas, en lugar de hacerte esperar a que el lector de pantalla vuelva a leer la ventana.
* Ir a la línea, Ir a la página e Ir al porcentaje ahora rechazan números fuera del documento en lugar de ir silenciosamente a otro lugar.
* NVDA ya no corta el anuncio cuando un documento no tiene páginas.
* Presionar Aceptar en la tabla de contenidos sin moverte ahora va a la entrada que ya estaba seleccionada.
* La tabla de contenidos, la lista de elementos y la lista de marcadores ya no se ralentizan ni se bloquean en libros con miles de entradas.
* Las flechas Arriba y Abajo ahora recuerdan su columna por documento, en lugar de mantenerla cuando cambias de pestañas.

##### Libros de Audio
* La reproducción de Audio ahora usa `Control+Space` en macOS, ya que `Command+Space` pertenece a Spotlight.

##### Documentos PDF
* Se corrigió que los PDF exportados desde Apple Pages se leyeran como texto sin formato, sin los encabezados ni las listas con los que fueron escritos.
* Se corrigió que los párrafos y encabezados de PDF se dividieran en cada línea, y que las palabras se dividieran en espacios.
* Se corrigió que los encabezados numerados de PDF se ejecutaran juntos en un único encabezado.
* Se corrigió que los PDF cuyo árbol de estructura no lleva a texto abrieran vacíos.
* Las líneas establecidas en una fuente monoespaciada, como código, ya no se unen en párrafos.
* Los encabezados y pies de página ya no se leen en cada página de PDF sin etiquetar.
* Los PDF que etiquetan sus encabezados y pies de página como texto ordinario ya no repiten el título y el número de página entre dos párrafos en cada página.
* Los PDF ahora muestran su título real, en lugar de su nombre de archivo.

##### Libros MOBI/AZW3
* Los libros MOBI grandes ya no se quedan sin memoria y ya no se cortan después de 20 MB.
* Los libros MOBI y AZW3 ahora se abren mucho más rápido.
* Se corrigió el problema de los libros MOBI que perdían su lista de capítulos.
* Se corrigió el texto distorsionado donde los libros MOBI pasan de un registro a otro.

##### Vista web
* La vista web ya no carga la totalidad de un libro enorme de una sola vez.
* La vista web ahora muestra documentos completos cuando el lector los muestra completos, en lugar de solo una parte de ellos.

##### Otros formatos
* Los libros FictionBook (.fb2) escritos en windows-1251, que es la mayoría, ahora se abren en lugar de no poder leerse.
* Los libros FictionBook que usan un espacio de nombres o una entidad HTML que nunca declararon ahora se abren, en lugar de ser rechazados como rotos.
* Los libros en codificaciones heredadas ahora se abren mucho más rápido.
* Se corrigió que algunos archivos de texto en chino se abrieran como texto ilegible.
* Los archivos OpenDocument protegidos con `Contraseña` ahora solicitan su contraseña, en lugar de ser reportados como rotos.
* Los archivos PowerPoint heredados protegidos con contraseña ahora se abren, y las diapositivas de PowerPoint heredadas ya no pierden su texto.
* Los archivos de texto sin formato guardados con la extensión `.rtf` ahora se abren como texto, en lugar de fallar con un error.
* Las palabras de control RTF ya no aparecen como texto.

#### iOS y Android

Las aplicaciones iOS y Android abren todos los formatos que lo hace la versión de escritorio, e incluyen:

* Lectura en voz alta, con tu elección de voz, velocidad y tono; un control de velocidad del habla en la propia barra de lectura; y una pausa opcional entre párrafos.
* Reproducción de audiolibros DAISY, M4B y MP3, que continúa en segundo plano y desde la pantalla de bloqueo.
* Navegación por encabezados, páginas, enlaces, tablas, listas y más desde la barra de lectura, además de la tabla de contenidos y Buscar.
* Un temporizador de sueño, recuento de palabras y exportación de documentos, además de un diccionario de voz en iOS. En iOS, la exportación se realiza a través de la hoja de contenido compartido, por lo que un libro puede ir a otra aplicación o a Archivos, en otro formato o exactamente como está.
* Opciones de tamaño de texto, espaciado y texto de alto contraste.
* Atajos de teclado que coinciden con la versión de escritorio.

### Versión 0.9.2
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

### Versión 0.9.1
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

### Versión 0.9.0

#### Añadido

##### General
* Una herramienta CLI, llamada pb, para convertir rápidamente cualquiera de los formatos compatibles de Paperback a HTML, Markdown o texto sin formato.
* Una opción para recargar documentos que han sido modificados por otros programas en el disco.
* Una opción Ver Código Fuente para abrir el código fuente de un documento en una nueva pestaña, útil para editar Markdown por ejemplo.
* El texto del documento ahora está paginado, lo que significa que puede cargar libros con decenas de millones de palabras en solo un par de segundos. Por favor, Informar de un problema si encuentra alguna anomalía con esto.

##### Compatibilidad con plataformas
* ¡Compatibilidad con Windows ARM64!
* ¡Compatibilidad nativa con macOS!
* Un botón para alternar pantalla completa.

##### Diálogo Todos los documentos
* Un botón de localización para localizar libros faltantes que acaban de cambiar su ruta.
* Un filtro de estado y una barra de estado, para que puedas filtrar por estado del documento y ver cuántos documentos se muestran y se seleccionan.
* El atajo `Ctrl+Shift+A` para deseleccionar todos los documentos.

##### Opciones y Legibilidad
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

##### Navegación
* Soporte para navegar por contenedor.
* Una opción para mover automáticamente el cursor al inicio de la línea al navegar entre líneas, similar al modo de exploración en lectores de pantalla.
* El atajo de teclado igual para anunciar tu porcentaje actual en un documento.

##### Marcadores
* Marcadores temporales: puedes tener uno por documento, y persisten. Usa barra inclinada para establecer uno e invertida para ir a él.

##### Recuento de palabras
* Tiempo de lectura estimado en el diálogo de recuento de palabras, así como la capacidad de establecer tu velocidad de lectura para hacer que esta métrica sea realmente útil.
* Si hay una selección activa cuando abres el diálogo de recuento de palabras, ahora se mostrará cuántas palabras tienes seleccionadas.

##### Atajos de teclado
* La capacidad de personalizar cada atajo de teclado en la aplicación a través de un diálogo simple.
* Un atajo de teclado configurable para restaurar Paperback desde la bandeja del sistema.

##### Idioma
* Holandés, finlandés y polaco.

##### Exportar
* Se amplió el elemento de menú Exportar para permitir la exportación a HTML y Markdown, además de texto sin formato.

##### Actualizador
* Un botón Cancelar en el diálogo de actualización en progreso.
* El actualizador ahora valida que el archivo descargado no haya sido alterado.

##### Vista web
* La vista web ahora se abre en tu posición de lectura actual.

##### Libros DAISY
* Compatibilidad con libros DAISY 2.0.
* Compatibilidad con reproducción de audio DAISY 2.02.

##### Libros de audio
* La capacidad de reproducir libros de audio, compatibles actualmente con DAISY de audio (incluyendo DAISY de audio + texto) y archivos comprimidos de audio.
* Atajos de teclado y elementos de menú para reproducir/pausar la narración, desplazarse hacia adelante y hacia atrás, y ajustar la cantidad de desplazamiento.
* Opciones para sincronizar el cursor de lectura con la reproducción de audio, establecer la cantidad de desplazamiento de audio y elegir si desplazarse pasado el final de un capítulo continúa hacia el siguiente.

##### Documentos CHM
* Soporte para listas, elementos de lista, figuras e imágenes.

##### PowerPoint
* Los documentos de PowerPoint ahora admiten tablas.

#### Corregido

##### General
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

##### Diálogo Todos los documentos
* Escape no cerraba los diálogos Información del documento y Todos los documentos.
* La barra de título no se actualizaba después de cerrar un documento desde el diálogo de todos los documentos.
* Readme.html ya no se añadirá a tu lista de todos los documentos cuando se abra a través de Shift+F1.
* Eliminar documentos del diálogo de recientes ahora también cerrará su pestaña activa.
* Tu filtro de búsqueda ahora se conserva después de eliminar un documento.

##### Navegación
* Navegación de página anunciando texto de línea incorrecto en algunas situaciones.
* Ir a Línea, Ir a Página e Ir a Porcentaje colocando el cursor en la posición incorrecta en documentos grandes.
* Buscar y Buscar el siguiente no respetando la ventana del documento cargado en documentos grandes.

##### Marcadores
* Los sonidos de Marcador/nota ahora deberían reproducirse correctamente de forma exclusiva cuando navegue sobre una palabra que contiene uno.

##### Legibilidad
* Aplicar Ajuste de texto te lleva al inicio de tu documento.

##### Vista web
* El diálogo de Vista web no es redimensionable y aparece con un tamaño inicial muy pequeño.
* Las imágenes ahora deberían mostrarse correctamente en la Vista web incrustada.

##### Updater
* El actualizador ahora muestra correctamente el contenido de las etiquetas de código Markdown en las notas de la versión.

##### Libros DAISY
* Los libros DAISY muestran información incorrecta en la barra de estado.
* Carga de libros DAISY con declaraciones de codificación falsas.

##### Documentos RTF
* Análisis de documentos RTF con caracteres no latinos.
* Grupos RTF `\pict` para que los datos de imágenes incrustadas ya no se filtren al texto del documento.

##### Libros Mobi/AZW3
* Las anclas de Filepos en libros Mobi dividen etiquetas HTML e introducen basura en el texto del libro.
* Enlaces en libros Mobi heredados.
* Análisis de AZW3 muy mejorado.

##### Documentos de Word
* Documentos de Word con nombres de estilos específicos de la configuración regional que no renderizan correctamente sus encabezados.

##### Documentos HTML/XHTML
* Los elementos dl, dt y dd no producen saltos de línea en documentos XHTML.

##### Documentos PDF
* Paperback ahora recurre a la extracción de texto sin formato para PDF etiquetados incorrectamente.
* Los documentos PDF que contienen caracteres de control en sus títulos y/o marcadores ya no harán que Paperback se bloquee al abrirse.

### Versión 0.8.5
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

### Versión 0.8.2
* ¡Se añadió compatibilidad de páginas a documentos RTF!
* Se corrigió un error donde abrir la vista web en EPUB que contienen enlaces externos los activaría automáticamente.
* Se corrigió un error donde el analizador RTF no insertaría un espacio entre palabras en casos raros.
* Se corrigieron párrafos divididos en múltiples líneas cortas en algunos documentos PDF.
* ¡Los documentos PDF ahora tienen compatibilidad básica con navegación de enlaces y encabezados!
* Las tabulaciones y saltos de línea RTF ahora se renderizan exactamente como aparecen en el documento.
* Se volvió a cambiar a la comprobada biblioteca pdfium para analizar PDF, haciendo que el renderizado de PDF sea mucho más confiable nuevamente.

### Versión 0.8.1
* Se añadió Ctrl+Shift+T para Reabrír último cerrado.
* El diálogo Todos los documentos ahora permite seleccionar varios documentos para abrir a la vez.
* Se corrigieron algunos errores del analizador RTF.
* Se corrigió la corrupción de rutas de archivo que contienen caracteres no ASCII (como š, č, ć, ž bosnios) al abrir un archivo a través de una segunda instancia de Paperback.
* Se corrigió la lectura del texto PDF en orden incorrecto y el espaciado incorrecto alrededor de palabras en mayúsculas.
* Se corrigió la carga lenta de documentos al abrir archivos grandes.
* Se corrigió la localización de los botones Sí/No en los diálogos de confirmación.

### Versión 0.8.0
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

### Versión 0.7.0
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

### Versión 0.6.1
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

### Versión 0.6.0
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

### Versión 0.5.0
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

### Versión 0.4.1
* Se agregó un icono de menú de inicio opcional al instalador.
* La tabla de contenidos ahora debería ser más limpia en algunos casos; por ejemplo, si tiene un elemento secundario y un elemento principal con el mismo texto en la misma posición, ahora solo verá el elemento principal.
* Se corrigió la tabla de contenidos en ciertos documentos CHM.
* Se corrigió la tabla de contenidos en libros Epub 3 con rutas absolutas.
* Los documentos CHM ahora deberían mostrar su título según se establece en el archivo de metadatos.

### Versión 0.4.0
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

### Versión 0.3.0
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

### Versión 0.2.1
* Se añadió el número total de páginas a la etiqueta de página en el diálogo Ir a Página.
* Se permite tabular desde el contenido del documento a tu lista de documentos abiertos.
* Se corrigió que las pulsaciones de tecla de encabezados abrieran documentos recientes a veces si tenías suficientes.
* Paperback ahora eliminará los guiones blandos innecesarios de la salida de texto.
* Se corrigió que la navegación de encabezados a veces te pusiera en el carácter incorrecto.

### Versión 0.2.0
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

### Versión 0.1.0
* Versión inicial.
