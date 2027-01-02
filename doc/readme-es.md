<!-- machine-translated from doc/readme.md (source-hash: d86cceecefa7505d; sections: dac496c9,e2725f20,105e592c,0866bac8,7e568c6e,022141e0,b7f93f8c,899c0816,b17aa0a9,0136544f,2671102b,7e5b8f6f,6c77e381,cc45f088,9e2ee66c,19306b0d,173d3ab6,2d4a0ff2,8de6fa85,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback - versión 1.3

## Introducción

Paperback abre libros electrónicos, documentos y audiolibros, en más de treinta formatos. Cada uno se abre en su propia pestaña, y puedes moverte, buscar y añadir marcadores en todos con los mismos comandos. Paperback también puede leer en voz alta, y escanear papel para convertirlo en texto. Funciona por completo con lectores de pantalla, y si lees con la vista, puedes cambiar la fuente, los colores y el espaciado.

Lo hice porque necesitaba una aplicación distinta para cada cosa que leía. En la universidad, mis profesores enviaban archivos de PowerPoint y Word, mis PDF se abrían en un navegador web, y mis propios libros eran en su mayoría EPUB, que requerían otra aplicación más. Soy ciego, así que cada vez también tenía que aprender un conjunto de comandos diferente. Un verano me puse a trabajar un par de días en algo mejor, y acabó convirtiéndose en el lector que quería. Si un libro no se abre bien en él, [envíamelo](https://paperback.dev/support) y lo arreglaré.

## Primeros pasos

### Instalar Paperback

Descarga Paperback desde [paperback.dev/downloads](https://paperback.dev/downloads). Es gratis en Windows 10 y posteriores, macOS 15 y posteriores, y la mayoría de los sistemas Linux.

* En Windows, ejecuta el instalador. Pregunta si Paperback debe ser tu aplicación predeterminada para libros EPUB y archivos PDF. Si Windows advierte que no reconoce la aplicación, elige "Más información" y después "Ejecutar de todas formas".
* En macOS, abre el archivo `.dmg` y arrastra Paperback a la carpeta Aplicaciones.
* En Linux, descarga la AppImage, hazla ejecutable y ejecútala. La primera vez, hace las mismas preguntas que el instalador de Windows.

También hay una versión portátil, que puedes guardar en una unidad USB. Descomprime el archivo `.zip` en Windows, o el `.tar.gz` en Linux, y ejecuta Paperback desde esa carpeta. La configuración, las posiciones de lectura y los marcadores se guardan allí mismo. No la pongas en Program Files, porque Paperback no puede guardar nada allí.

### Abrir tu primer libro

Presiona `Ctrl+O`, elige un archivo y empieza a leer con las teclas de flecha o con el comando de lectura continua de tu lector de pantalla. En Mac, usa `Cmd` donde esta guía diga `Ctrl`, salvo que se indique lo contrario.

Paperback siempre recuerda dónde te quedaste y vuelve a abrir lo que tenías abierto la próxima vez que se inicia. Si prefieres que se inicie vacío, desactiva "Restaurar los documentos abiertos anteriormente al iniciar" en la pestaña General de Configuración.

Puedes tener abiertos tantos documentos como quieras, cada uno en su propia pestaña. `Ctrl+Tab` permite moverse entre ellos, y `Ctrl+R` muestra todos los documentos que has abierto alguna vez.

### Diez teclas para aprender primero

Muchos de los atajos de Paperback son letras sueltas, como las que usa tu lector de pantalla en las páginas web. Con estas diez teclas podrás recorrer la mayoría de los libros, y el resto aparecen en [Atajos de teclado](#keyboard-shortcuts):

* `Ctrl+T` abre la tabla de contenidos.
* `H` va al siguiente encabezado.
* `]` va a la siguiente sección, que en la mayoría de los libros electrónicos es el siguiente capítulo.
* `K` va al siguiente enlace, y `Enter` lo sigue.
* `Alt+Left` (`Cmd+[` en macOS) vuelve al lugar en el que estabas antes de seguir un enlace o saltar a otro punto.
* `Ctrl+F` busca texto, y `F3` (`Cmd+G` en macOS) vuelve a buscarlo.
* `=` indica cuánto llevas leído del libro.
* `Ctrl+Shift+B` establece un marcador.
* `Ctrl+Space` (`Control+Space` en macOS) lee el libro en voz alta, o lo reproduce si es un audiolibro.
* `Ctrl+F4` (`Cmd+W` en macOS) cierra el libro.

Añade `Shift` a una letra para ir en sentido contrario. En el caso de las secciones, es `[`.

Si oyes algo como "Sin encabezados.", el libro no tiene ninguno. Muchos no lo tienen.

Puedes cambiar cada atajo de Paperback con Personalizar atajos de teclado, en la pestaña General de Configuración.

## Orientarse en el documento

### Moverse por letra

Estas letras van al siguiente elemento de su tipo y, con `Shift`, al anterior:

* `H` para encabezados, o `1` a `6` para encabezados de ese nivel.
* `K` para enlaces.
* `P` para páginas.
* `L` para listas, e `I` para elementos de una lista.
* `T` para tablas.
* `G` para imágenes, y `F` para figuras.
* `M` para fórmulas.
* `S` para separadores.

`]` y `[` van a la sección siguiente y anterior. En una lista o tabla, `,` lleva más allá de su final, y `Shift+,` a su inicio.

Paperback se detiene en el último elemento de cada tipo. Para que vuelva a empezar desde el principio del documento, activa «Navegación cíclica» en la pestaña Leyendo de Configuración.

### Enlaces, tablas y fórmulas

`Enter` sigue un enlace y abre una tabla o una fórmula en una ventana propia, donde funcionan los comandos de tablas y de matemáticas del lector de pantalla. Los enlaces web se abren en el navegador.

`Alt+Left` (`Cmd+[` en macOS) vuelve atrás después de seguir un enlace, y `Alt+Right` (`Cmd+]` en macOS) vuelve a avanzar.

### La tabla de contenidos y la lista de elementos

`Ctrl+T` abre la tabla de contenidos, en el capítulo donde estás. Los documentos HTML y Markdown no tienen una, así que Paperback crea una a partir de sus encabezados.

`F7` muestra una lista de todos los encabezados, enlaces, páginas, tablas o listas del documento. Elige cuál con Ver. Es la forma más rápida de encontrar un enlace cuando solo recuerdas lo que decía.

### Ir a una página, línea o porcentaje

* `Ctrl+P` va a una página.
* `Ctrl+G` (`Cmd+L` en macOS) va a una línea.
* `Ctrl+Shift+G` (`Cmd+Shift+L` en macOS) va a un porcentaje.

Los números de página provienen del documento, así que muchos libros electrónicos no tienen ninguno.

### Buscar

`Ctrl+F` abre Buscar, y `F3` y `Shift+F3` (`Cmd+G` y `Cmd+Shift+G` en macOS) van a la coincidencia siguiente y anterior sin volver a abrirlo. Presiona la flecha abajo en el cuadro de búsqueda para ver tus búsquedas anteriores.

Buscar todo muestra todas las líneas con una coincidencia. Elige una y presiona `Enter` para ir a ella.

Puedes coincidir mayúsculas/minúsculas, buscar palabras completas o usar una expresión regular. Paperback selecciona lo que encuentra. Si prefieres que solo mueva el cursor hasta allí, desactiva "Resaltar texto encontrado" en la pestaña Leyendo de Configuración.

### Seleccionar y copiar

Funcionan todas las teclas de selección habituales, y `F6` selecciona más cada vez que se presiona: la palabra, luego la oración, la línea, el párrafo, la página y el documento completo. `Shift+F6` retrocede un paso y `Ctrl+F6` lee lo seleccionado.

Para un pasaje largo, presiona `Alt+F9` (`Cmd+F9` en macOS) donde empieza, ve hasta donde termina y presiona `Alt+F10` (`Cmd+F10` en macOS) para copiar todo lo que hay en medio.

## Marcadores y notas

### Establecer un marcador

Presiona `Ctrl+Shift+B` para marcar la posición actual. Si seleccionas texto antes, el marcador abarca solo ese texto. En un audiolibro sin texto, guarda la hora exacta.

Para eliminar un marcador, presiona `B` o `Shift+B` hasta llegar a él y luego presiona `Ctrl+Shift+B` de nuevo. Si estaba en texto seleccionado, elimínalo de la lista de marcadores.

### Añadir una nota

`Ctrl+Shift+N` establece un marcador con una nota adjunta. Si ya hay un marcador en la posición actual, añade una nota a ese marcador o permite editar la nota que ya tiene. `Ctrl+Shift+W` (`Control+Shift+W` en macOS) abre la nota en su propia ventana, lo que resulta útil para las notas largas.

### Volver a ellos

`B` y `Shift+B` se mueven por los marcadores, y `N` y `Shift+N` se mueven por los que tienen notas. Paperback lee primero la nota y después la línea en la que está.

`Ctrl+B` los muestra todos en una lista, empezando por el más cercano. Presiona `Enter` para ir a uno, o `Delete` para eliminarlo. Desde aquí también puedes editar notas. `Ctrl+Alt+B` abre la misma lista solo con marcadores simples, y `Ctrl+Alt+M` solo con notas.

Suena un sonido al llegar a un marcador, y otro distinto al llegar a una nota. En Windows, también puede sonar cuando hay un marcador en cualquier parte de la palabra, línea o párrafo al que te moviste. Cambia esto, o desactiva los sonidos, con "Sonidos de marcadores y notas" en la pestaña Audio de Configuración.

### Marcadores temporales

A veces solo quieres ir a comprobar algo sin perder tu lugar, y un marcador normal resulta excesivo. Presiona `/` para establecer un marcador temporal, desplázate todo lo que quieras y luego presiona `\` para volver directamente. Tienes uno por documento, y sigue ahí después de reiniciar Paperback.

### Exportar e importar

`Ctrl+Shift+E` guarda los marcadores, las notas y la posición de lectura en un archivo `.paperback`, y `Ctrl+Shift+I` importa uno. Las aplicaciones para teléfono usan los mismos archivos. Si hay uno junto a un libro, con el mismo nombre, Paperback ofrece importarlo al abrir el libro. La importación reemplaza los marcadores que ya existan en ese libro.

`Ctrl+Alt+E` guarda los marcadores y las notas como un archivo de texto o HTML para leerlo o enviárselo a alguien.

## Escucha

Paperback puede leerte cualquier documento en voz alta y también reproduce audiolibros. `Ctrl+Space` (`Control+Space` en macOS) inicia y detiene ambas funciones.

### Lectura en voz alta

Presiona `Ctrl+Space` y Paperback empieza a leer desde el cursor. Esto funciona en Windows y macOS, pero todavía no en Linux.

El cursor avanza con la lectura y, si lo mueves, la lectura continúa desde ahí. Puedes presionar `H` o usar Buscar en mitad de una frase y seguir escuchando.

* `'` salta al siguiente párrafo, y `;` retrocede uno.
* `Ctrl+Shift+.` lee más rápido, y `Ctrl+Shift+,` lee más despacio.
* `Ctrl+'` sube el volumen, y `Ctrl+;` lo baja.

En Windows, los botones de reproducir, pausar y saltar de unos auriculares o de un teclado también funcionan. La lectura se detiene al cambiar a otro documento.

### Elegir una voz

Las voces están en el grupo Lectura en voz alta de la pestaña Audio de Configuración, junto con su velocidad y tono. Reproducir muestra permite escuchar lo que has elegido. También puedes añadir una pausa de hasta un segundo después de cada párrafo.

En Windows, también hay una lista de motores:

* OneCore es el predeterminado y tiene las voces que vienen con Windows.
* SAPI 5 tiene la mayoría de las voces que has comprado o instalado tú mismo, incluidas las antiguas de 32 bits. Si tienes la misma voz en 32 y en 64 bits, puedes ocultar la de 32 bits.
* SAPI 4 tiene sintetizadores muy antiguos, como Microsoft Sam. Solo aparece en la lista si lo tienes instalado.

Para dar a un libro su propia voz, abre Configuración mientras estás en ese libro, elige la voz y marca "Usar esta voz, velocidad y tono solo para este libro".

### El diccionario de voz

Si una voz se equivoca una y otra vez con una palabra, puedes corregirlo con Diccionario de voz, en la pestaña Audio de Configuración. Elige Añadir, escribe la palabra en Patrón y escribe cómo debe sonar en Sustitución. Las mayúsculas y minúsculas tienen que coincidir. Si dejas la sustitución vacía, la palabra se omite.

Una regla puede aplicarse a todas las voces o solo a algunas. Con "Coincidir solo palabras completas" activada, una regla para "Ann" no afecta a "Annual".

Las expresiones regulares también funcionan. Establece "Se aplica a" en "Párrafos completos" y después activa "Expresión regular". En la sustitución, `\1` es lo que coincidió con el primer grupo.

### Audiolibros

Paperback reproduce archivos M4B, MP3, FLAC, Ogg, Opus, WAV y AIFF, libros DAISY y archivos zip de archivos MP3 o M4B. Recuerda el momento exacto en que te detuviste.

* `'` y `;` avanzan y retroceden 10 segundos. `Shift+'` y `Shift+;` lo cambian a cualquier valor entre 5 segundos y una hora.
* `Ctrl+Shift+.` y `Ctrl+Shift+,` cambian la velocidad, de 0.5x a 4x. Es la misma para todos tus audiolibros.
* `Ctrl+'` y `Ctrl+;` cambian el volumen, del 10% al 200%. Cada libro tiene el suyo.
* `Ctrl+J` va a una hora, como `1:23:45`. También puedes escribir `+5:00` para avanzar cinco minutos, o `-5:00` para retroceder. Esto no funciona en algunos libros DAISY, porque no indican la duración de sus grabaciones.
* `=` indica cuánto has avanzado en el libro, y `Shift+=` cuánto has avanzado en el capítulo.

Algunos libros DAISY incluyen el texto completo además de la grabación. En ellos, el cursor sigue la narración, e ir a un encabezado mueve la grabación hasta ese punto. Puedes desactivar esto con «Sync caret to audio playback» en la pestaña Audio de Configuración.

Si el avance se detiene al final de un capítulo, activa «Seeking past the end of a chapter continues into the next», en la misma pestaña.

### El temporizador de suspensión

`Ctrl+Shift+S` establece un temporizador de suspensión. Cuando se acaba el tiempo, Paperback guarda la posición de lectura y se cierra. Presiona `Ctrl+Shift+S` de nuevo para cancelarlo. La barra de estado muestra el tiempo restante.

## Escaneo y OCR

El OCR convierte una imagen de texto en texto que puedes leer. Paperback usa el OCR integrado en Windows y macOS, que reconoce los idiomas que has añadido en la configuración del sistema. En Linux, instala Tesseract y sus paquetes de idioma desde el gestor de paquetes.

### PDF escaneados

Algunos PDF son solo imágenes de sus páginas. Paperback muestra "[Solo imagen. Presiona Enter para hacer OCR.]" en cada una, y al presionar `Enter` ahí se lee esa página.

Para leerlas todas, presiona `Ctrl+Shift+O` para OCR por lotes y elige OCR. Puedes indicar un rango de páginas en su lugar. Omite las páginas que ya tienen texto, a menos que marques "Incluir también páginas con texto". Para detenerlo, presiona `Ctrl+Shift+O` de nuevo.

Algunos PDF tienen texto sin sentido, normalmente por un mal OCR hecho por otra persona. `Ctrl+Shift+R` vuelve a leer la página en la que estás y reemplaza lo que había. También funciona en cómics.

Paperback guarda el texto que reconoce, y sigue ahí la próxima vez que abras el documento.

### Texto en imágenes

Presiona `Enter` sobre una imagen para leer el texto que contenga. Si la imagen también es un enlace, `Enter` sigue el enlace, y el menú contextual (`Shift+F10`) tiene el comando para leerla. El mismo menú guarda la imagen en un archivo.

### Escaneo de papel

Archivo > Escanear documento escanea papel con el escáner y lo abre como documento. Paperback indica en voz alta cada paso, y la ventana propia del escáner no se abre.

Cualquier escáner que funcione en la aplicación de escaneo del propio sistema debería funcionar aquí, incluidos los de red. En Linux, instala `sane-utils`, y `sane-airscan` para escáneres de red.

La primera vez, Paperback busca escáneres y los muestra en una lista. Después usa el último que utilizaste. Buscar otros escáneres vuelve a buscar. Puedes elegir:

* Origen: el cristal, o una o ambas caras de cada hoja en el alimentador de documentos.
* Color: escala de grises o color. El OCR lee ambos igual de bien, y los archivos en escala de grises ocupan un tercio.
* Resolución: 300 DPI es lo mejor para OCR.
* Omitir páginas en blanco: es para el alimentador de documentos, y al principio está desactivada. Una página con solo una firma tenue puede parecer vacía.

Paperback recuerda estas opciones para cada escáner.

### Uso del cristal

Coloca una página boca abajo sobre el cristal y elige Escanear. Paperback la lee, la abre como documento y te dice lo que obtuvo, por ejemplo "Página 1: 245 palabras." El foco queda entonces en Escanear siguiente página, debajo del texto. Coloca la siguiente página y presiona `Enter`, o presiona `Shift+Tab` para leer lo que llevas hasta ahora.

Si una página parece vacía, probablemente esté al revés. Dale la vuelta y elige Volver a escanear, o elige Omitir para dejarla fuera. Si una página tiene muy poco texto, o el texto se sale del borde, probablemente no está recta, y Paperback ofrece también Volver a escanear en ese caso.

### Usar el alimentador de documentos

Carga las páginas y elige Escanear. El documento se abre en cuanto se lee la primera página, y puedes empezar a leer mientras se escanean las demás. Las páginas nuevas se añaden al final y no te mueven de donde estás. Cuando el alimentador se vacía, Paperback indica cuántas páginas escaneó y cuáles tuvieron problemas. Para añadir más, cárgalas, presiona `Tab` para llegar a Escanear más debajo del texto y presiona `Enter`. Detener está en el mismo lugar mientras se escanean páginas.

Las páginas que estaban al revés o de lado se giran a la posición correcta, tanto desde el cristal como desde el alimentador.

Con "Omitir páginas en blanco" activada, una página con tinta se conserva siempre, aunque el OCR no pueda leerla. Las fotos y la escritura a mano se mantienen. Sin esta opción, se conservan las páginas en blanco y Paperback indica cuáles eran.

No se puede guardar ni cerrar un escaneo hasta que se haya leído su última página.

### Añadir páginas después

Todo documento que hayas escaneado con Paperback tiene un botón Escanear más debajo de su texto, incluso uno que hayas guardado y vuelto a abrir. Así puedes mantener un montón de correo en un solo documento. Las páginas añadidas a un escaneo guardado se guardan a medida que se escanean.

Archivo > Escanear más páginas hace lo mismo desde cualquier punto del documento. No tiene atajo hasta que le asignes uno con Personalizar atajos de teclado, en la pestaña General de Configuración.

### Guardar un escaneo

Archivo > Guardar escaneo como, o Guardar debajo del texto, guarda un archivo de cómic (`.cbz`) con las páginas y su texto incluido. Paperback lo abre en cualquier equipo sin volver a ejecutar OCR, y otros lectores de cómics muestran las páginas.

También puedes guardar un PDF, o un JPEG de cada página, para imprimirlo o enviarlo a alguien. Estos solo contienen las imágenes y no el texto, por lo que Paperback sigue tratando el escaneo como no guardado. Para obtener solo el texto, usa Archivo > Exportar.

Paperback pregunta antes de cerrar un escaneo que no has guardado. Si sales con uno abierto, o Paperback se cierra inesperadamente, el escaneo seguirá ahí la próxima vez que lo inicies.

## Libros en braille

Paperback abre archivos BRF, PEF, eBraille y BES, así como libros en braille de BARD, y los retrotraduce a texto impreso. Funcionan con síntesis de voz, Buscar y todo lo demás, como cualquier otro libro.

Los archivos BRF en inglés no indican si están en EBAE o en UEB, así que Paperback lo deduce a partir del texto. Si se equivoca con un libro, elige el código correcto en Ver > Código braille. Para otros idiomas, elige el código en "Código braille de los libros BRF y PEF" en la pestaña Documentos de Configuración. Los libros de eBraille y de BARD indican en qué código están.

Los libros en japonés se muestran en kana, porque el braille no registra los kanji.

Si lees en una pantalla braille, activa "Mantener los libros braille en braille, para leerlos en una pantalla braille" en la pestaña Documentos. Así obtienes el braille tal como se escribió.

## Cambiar el aspecto de los libros

Todo esto está en la pestaña Apariencia de Configuración:

* Fuente, con su tamaño y color. Elegir fuente abre la ventana de fuentes del sistema.
* Color de fondo. Usar color de papel da un blanco roto cálido, o un casi negro cálido si el texto es claro.
* Ajuste de línea, que también se puede activar y desactivar con `Ctrl+Alt+W`.
* Limitar longitud de línea mantiene las líneas en torno al número de caracteres que elijas, de 20 a 200. Requiere tener activado el ajuste de línea. El lector de pantalla también lee las líneas más cortas.
* Espaciado de línea, de párrafo y de letra.
* Alineación del texto.

`F11` (`Control+Cmd+F` en macOS) activa la pantalla completa.

## Cambiar cómo se leen los documentos

### PDF que se leen desordenados

Un PDF puede almacenar su texto en cualquier orden, y algunos colocan la segunda columna en medio de la primera. Abre Ver > Disposición de página y prueba estas opciones:

* Automática sigue el orden que da el PDF y une sus líneas en párrafos. Es la opción predeterminada.
* Por columnas ignora ese orden y deduce las columnas a partir de la posición del texto en la página.
* Por columnas, cada línea por separado hace lo mismo, sin unir las líneas. Es útil para poesía y código.
* Cada línea por separado, en el orden del documento sigue el orden del PDF sin unir las líneas.

Paperback recuerda tu elección para ese documento. Para cambiarla en todos, usa la pestaña Documentos de Configuración. Los archivos XPS funcionan de la misma manera.

Paperback también elimina los encabezados y pies de página que se repiten en cada página. Si eso elimina algo que querías conservar, desactiva "Remove repeated page headers and footers" en la pestaña Documentos.

### Archivos de texto llenos de letras incorrectas

Es posible que un archivo de texto antiguo no indique qué codificación de caracteres usa, y Paperback a veces se equivoca al detectarla. Elige la correcta en Ver > Reabrir con codificación, y Paperback la recuerda para ese archivo. Esto funciona con texto plano, HTML, Markdown y reStructuredText.

### Líneas en blanco en archivos de texto

Cuando un archivo TXT o RTF tiene varias líneas en blanco seguidas, Paperback muestra solo una. Para no mostrar ninguna, activa "Eliminar líneas en blanco de documentos TXT y RTF" en la pestaña Documentos. Déjalo desactivado en los libros cuyas líneas se cortan a un ancho fijo, como los del Proyecto Gutenberg, donde una línea en blanco marca el final de un párrafo.

### Matemáticas

"Mostrar matemáticas como" en la pestaña Documentos de Configuración elige cómo se escriben las fórmulas en el texto: AsciiMath (`x^2 + 1/2`), palabras, braille Nemeth o Braille inglés unificado. La lectura en voz alta siempre las dice con palabras. `Enter` sobre una fórmula la abre para los comandos matemáticos propios de tu lector de pantalla.

Paperback lee como matemáticas el texto entre signos de dólar en Markdown. Si tus archivos usan signos de dólar para precios, desactívalo en la misma pestaña.

### Enlaces, imágenes y tablas

Estas opciones también están en la pestaña Documentos:

* "Marcar enlaces en el texto" es lo que hace que el lector de pantalla diga "enlace". Viene activada de forma predeterminada en Windows y macOS.
* "Ocultar imágenes y figuras" quita del texto las imágenes y sus descripciones. Las páginas escaneadas y los cómics conservan las suyas.
* "Mostrar tablas en línea" coloca el texto de una tabla en el documento. Desactívala para tener un enlace a cada tabla.

### Libros con más de una versión

Algunos libros EPUB contienen más de una versión del mismo texto, como el original y una traducción. `F8` va a la siguiente versión y `Shift+F8` a la anterior. Permaneces en el pasaje que estabas leyendo, y Paperback indica de qué versión se trata.

`Ctrl+F8` (`Cmd+F8` en macOS) muestra la lista de versiones. Desmarca una allí y `F8` la omitirá en este libro.

Paperback abre un libro en la versión marcada para tu idioma o, si no la hay, en la primera. Una vez que has elegido una versión, el libro se abre en esa.

### Archivos que cambian y archivos de la web

Si un archivo cambia mientras lo tienes abierto, Paperback lo lee de nuevo y conserva tu posición. Puedes desactivarlo en la pestaña General de Configuración, y presionar `F5` para hacerlo tú mismo.

`Ctrl+L` (`Cmd+Option+O` en macOS) abre un documento desde un enlace web. `F5` lo descarga de nuevo. Al iniciar, Paperback vuelve a descargar los documentos que tenías abiertos si pesaban 2 MB o menos.

### El documento original

`Ctrl+Shift+V` abre lo que estás leyendo en Vista web, una pequeña ventana de navegador. `Escape` la cierra. `Ctrl+U` abre el código fuente del documento en una nueva pestaña.

## Exportar

`Ctrl+E` exporta el documento como texto plano. Archivo > Exportar también ofrece HTML y Markdown, que conservan los encabezados, los enlaces y las listas. Herramientas > Exportar selección exporta solo el texto seleccionado, en cualquiera de los tres formatos.

Para convertir muchos archivos a la vez, usa [pb](#pb-the-command-line-tool).

## Scribe for Documents

Scribe for Documents es el servicio en línea de Pneuma Solutions para hacer accesibles los documentos. Lee páginas escaneadas y describe imágenes. Necesitas una cuenta, y cada página que conviertas usa una de tus páginas de Scribe. Paperback funciona con él en Windows y macOS.

### Iniciando sesión

Elige Iniciar sesión en la pestaña Scribe de Configuración, inicia sesión con el navegador y vuelve a Paperback. La pestaña muestra entonces cuántas páginas te quedan y contiene la configuración de tu cuenta para las conversiones nuevas, como el idioma, la voz y la tabla braille. Se comparte con el sitio web de Scribe.

### Convertir un documento

Servicios > Scribe > Convertir documento convierte el documento abierto, u otro que elijas. Paperback indica cuántas páginas usará antes de empezar. Si no tienes suficientes, Scribe convierte una vista previa gratuita de las primeras.

Puedes empezar a leer mientras se convierte el resto. En un PDF, la barra de estado muestra cuánto se ha completado.

### Tus documentos de Scribe

Servicios > Scribe > Mis documentos muestra la lista de todo lo que hay en tu cuenta. Puedes abrir un documento, moverlo a la papelera o guardarlo como EPUB, Word, PDF, HTML, braille, DAISY, MP3 o MOBI. Crear el archivo puede tardar un poco. Si cancelas, Scribe sigue trabajando en él, y al elegir Guardar como de nuevo se retoma.

Una conversión permanece en tu cuenta de Scribe, y Paperback no guarda una copia. Guárdala como archivo si quieres conservar en él tu posición y tus marcadores. Scribe elimina definitivamente los documentos de la papelera después de 7 días.

## iPhone, iPad y Android

Paperback está en la App Store para iPhone y iPad (iOS 17 y posterior) y en Google Play para Android (7 y posterior). Abre los mismos formatos que en un equipo.

### Abrir un libro

Toca Abrir libro, o abre un archivo desde otra aplicación y elige Paperback. Si no tienes ningún libro a mano, Probar un libro de muestra abre una edición ilustrada de *Alice's Adventures in Wonderland*.

Mantén pulsado Abrir libro, o usa sus acciones del lector de pantalla, para importar y exportar archivos `.paperback`. Documentos recientes también está ahí en iOS, y Android tiene un comando para abrir un enlace web.

Android también tiene un explorador de archivos propio, que puedes activar en Configuración. Necesita el permiso de acceso a todos los archivos y abre archivos grandes sin copiarlos antes.

### Escuchar y leer

El interruptor bajo las pestañas tiene dos opciones. En Leer, el texto se lee con el lector de pantalla o a simple vista. En Escuchar, Paperback lee en voz alta, y continúa en segundo plano y con la pantalla bloqueada. Los audiolibros reproducen su propia grabación en Escuchar.

Escuchar muestra el capítulo en el que estás y un control deslizante de Progreso del libro, que avanza por el libro de un porcentaje en un porcentaje. En Android, Show Chapter Progress añade cuánto llevas del capítulo.

### La barra de lectura

La barra de la parte inferior de la pantalla incluye:

* La unidad de movimiento, como párrafo, encabezado o página. Desliza hacia arriba o hacia abajo sobre ella para cambiarla.
* Anterior, reproducir y siguiente.
* La velocidad del habla. Desliza hacia arriba o hacia abajo para cambiarla.

También puedes deslizar hacia arriba o hacia abajo sobre el botón de reproducir para moverte. Si lo haces siempre, activa "Ocultar botones anterior y siguiente" en Configuración. "Deslizar hacia arriba avanza" cambia la dirección de los deslizamientos.

### Marcadores y notas

El botón de marcador de la parte superior marca el párrafo actual como marcador, o elimina el marcador que ya tiene. En un audiolibro sin texto, guarda la hora exacta. Mantenlo pulsado, o usa sus acciones del lector de pantalla, para escribir una nota o abrir la lista de marcadores.

En Leer, cada párrafo tiene acciones del lector de pantalla para su marcador y su nota. En iOS, el rotor de VoiceOver también incluye Marcadores. En Escuchar, la nota de un párrafo se muestra debajo de él, y tócala para editarla.

Desliza sobre un marcador de la lista en iOS, o mantenlo pulsado en Android, para editar su nota o eliminarlo. Las acciones del lector de pantalla hacen lo mismo.

Cuando un libro tiene marcadores, puedes moverte por ellos en la barra de lectura.

### Versiones de un libro

Puedes cambiar entre las versiones de un libro que tiene más de una. Te quedas en el pasaje que estabas leyendo.

* Para elegir de una lista, elige Versiones en Más opciones. Toca Editar ahí para desactivar una versión. Los gestos de deslizar rápido y deslizar la omiten en este libro, pero aún puedes elegirla en la lista.
* En Escuchar, la versión está justo encima del control deslizante de Progreso del libro. Desliza hacia arriba o hacia abajo sobre ella para cambiarla, o pulsa dos veces para ver la lista.
* En Leer en iOS, desliza rápido hacia la izquierda con tres dedos para la versión siguiente, y hacia la derecha para la anterior. VoiceOver indica qué versión es.

### Más opciones

Este menú tiene todo lo demás:

* Tabla de contenidos se abre en el capítulo que estás leyendo.
* Versiones muestra las versiones de un libro que tiene más de una.
* Elementos muestra los encabezados o los enlaces del documento.
* Buscar funciona igual que en un equipo. Después de una búsqueda en Escuchar, también puedes moverte por las coincidencias en la barra de lectura. Paperback se detiene después de leer una coincidencia, a menos que desactives "Detener la lectura después de las coincidencias de búsqueda" en Configuración.
* Ir a salta a una línea, una página o un porcentaje.
* Documentos recientes muestra todo lo que has abierto. Si moviste un archivo, usa Localizar para encontrarlo de nuevo.
* Información del documento tiene el título, el autor, tu progreso y el recuento de palabras.
* Exportar guarda el documento como texto plano, HTML o Markdown.
* Temporizador de suspensión detiene la lectura después del tiempo que elijas. Ábrelo de nuevo para ver cuánto tiempo queda o para cancelarlo.
* Voz para este libro, en iOS, da a este libro su propia voz, velocidad o tono.
* Reabrir con codificación, en Android, corrige los archivos de texto con letras incorrectas.

Para cerrar todos los documentos en iOS, mantén presionada cualquier pestaña. En Android, Cerrar todo está en este menú.

### Configuración en teléfonos

Las voces, la velocidad del habla, el tono, la pausa entre párrafos y el diccionario de voz están en síntesis de voz. Android también permite elegir el motor de síntesis.

Legibilidad incluye el tamaño del texto, el espaciado, la alineación, una fuente con serifa, el texto de alto contraste y Página de papel, un fondo cálido que viene activado de forma predeterminada. En iOS también se puede elegir el modo claro u oscuro.

También puedes cambiar la disposición de página de los PDF, cómo se escriben las matemáticas y si se ocultan las imágenes. Funcionan igual que [en un equipo](#changing-how-documents-are-read).

### Teclados y auriculares

Si conectas un teclado, las letras para moverte por el documento y los atajos de marcadores, Buscar, Ir a, la tabla de contenidos y el temporizador de suspensión son los mismos que en un equipo de escritorio. En iOS, usa `Cmd` en lugar de `Ctrl`. `Space` reproduce y pausa. `F8` y `Shift+F8` van a la versión siguiente y anterior de un libro, y en Android `Ctrl+F8` muestra la lista de versiones. En iOS, las letras solo funcionan con la navegación rápida de una sola letra de VoiceOver desactivada.

En Android, presiona una vez el botón de los auriculares para reproducir o pausar, dos veces para avanzar y tres veces para retroceder.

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

## Atajos de teclado

Puedes cambiarlos todos con Personalizar atajos de teclado, en la pestaña General de Configuración. En un Mac, usa `Cmd` en lugar de `Ctrl`, salvo donde se indique otra tecla.

Los signos de puntuación se nombran según las teclas de un teclado estadounidense. En otra distribución, presiona la tecla que esté en la misma posición. En un teclado húngaro, por ejemplo, la tecla con la etiqueta `é` funciona como `;`.

Un atajo funciona desde cualquier programa en Windows y Linux: `Ctrl+Alt+P` muestra u oculta Paperback. Puedes cambiarlo en la pestaña En todo el sistema de Personalizar atajos de teclado.

### Archivo

* `Ctrl+O`: Abrir un documento.
* `Ctrl+L` (`Cmd+Option+O` en macOS): Abrir un documento desde un enlace web.
* `Ctrl+F4` (`Cmd+W` en macOS): Cerrar el documento.
* `Ctrl+Shift+F4` (`Cmd+Shift+W` en macOS): Cerrar todos los documentos.
* `Ctrl+Shift+T`: Reabrir el último documento cerrado.
* `Ctrl+R`: Mostrar la lista de todos los documentos que has abierto.
* `Ctrl+Shift+C`: Mostrar el archivo en su carpeta.
* `Ctrl+E`: Exportar a texto plano.
* `Ctrl+Shift+E`: Exportar marcadores, notas y posición de lectura a un archivo `.paperback`.
* `Ctrl+Shift+I`: Importar un archivo `.paperback`.
* `Ctrl+Alt+E`: Exportar marcadores y notas como texto o HTML.
* `Ctrl+Q`: Salir.

Escanear documento, Guardar escaneo como y la exportación a HTML y Markdown no tienen atajos hasta que les asignes uno.

### Editar

* `Ctrl+F`: Buscar.
* `F3` (`Cmd+G` en macOS): Buscar siguiente.
* `Shift+F3` (`Cmd+Shift+G` en macOS): Buscar anterior.
* `F6`: Seleccionar más: palabra, oración, línea, párrafo, página y, por último, todo el documento. macOS y Linux omiten la línea.
* `Shift+F6`: Seleccionar menos.
* `Ctrl+F6`: Leer la selección.
* `Alt+F9` (`Cmd+F9` en macOS): Marcar el inicio de la selección.
* `Alt+F10` (`Cmd+F10` en macOS): Copiar desde la marca hasta el cursor.
* `Alt+Shift+F9` (`Cmd+Shift+F9` en macOS): Volver a la marca.

### Ver

* `F5`: Recargar el documento.
* `F8` / `Shift+F8`: Siguiente o anterior versión de un libro que contiene más de una.
* `Ctrl+F8` (`Cmd+F8` en macOS): Mostrar las versiones del libro.
* `Ctrl+Alt+W`: Activar/desactivar el ajuste de línea.
* `F11` (`Control+Cmd+F` en macOS): Pantalla completa.
* `Ctrl+Shift+V`: Abrir en vista web.
* `Ctrl+U`: Ver código fuente.

### Ir

Añade `Shift` a las letras y los números para ir al anterior.

* `Ctrl+T`: tabla de contenidos.
* `F7`: lista de elementos.
* `Ctrl+G` (`Cmd+L` en macOS): ir a una línea.
* `Ctrl+Shift+G` (`Cmd+Shift+L` en macOS): ir a un porcentaje.
* `Ctrl+P`: ir a una página.
* `=`: indica cuánto has avanzado en el documento, y la página o el tiempo.
* `Alt+Left` (`Cmd+[` en macOS): ir atrás.
* `Alt+Right` (`Cmd+]` en macOS): ir adelante.
* `[` y `]`: sección anterior y siguiente.
* `H`: siguiente encabezado.
* `1` a `6`: siguiente encabezado de ese nivel.
* `P`: siguiente página.
* `K`: siguiente enlace.
* `L`: siguiente lista.
* `I`: siguiente elemento de lista.
* `T`: siguiente tabla.
* `G`: siguiente imagen.
* `F`: siguiente figura.
* `M`: siguiente fórmula.
* `S`: siguiente separador.
* `,`: ir más allá del final de una lista o tabla. `Shift+,` va a su inicio.

### Marcadores

* `Ctrl+Shift+B`: añadir o eliminar un marcador.
* `Ctrl+Shift+N`: añadir o editar una nota.
* `Ctrl+Shift+W` (`Control+Shift+W` en macOS): leer la nota en su propia ventana.
* `B` y `Shift+B`: siguiente marcador y marcador anterior.
* `N` y `Shift+N`: siguiente nota y nota anterior.
* `Ctrl+B`: mostrar la lista de marcadores y notas.
* `Ctrl+Alt+B`: mostrar la lista solo de marcadores.
* `Ctrl+Alt+M`: mostrar la lista solo de notas.
* `/`: establecer el marcador temporal.
* `\`: ir al marcador temporal.

### Audio

* `Ctrl+Space` (`Control+Space` en macOS): reproducir o pausar.
* `'` y `;`: avanzar y retroceder.
* `Shift+'` y `Shift+;`: avanzar o retroceder más o menos cada vez.
* `Ctrl+Shift+.` y `Ctrl+Shift+,`: más rápido y más lento.
* `Ctrl+'` y `Ctrl+;`: más volumen y menos volumen.
* `Ctrl+J`: ir a una hora en un audiolibro.
* `Shift+=`: indica cuánto llevas del capítulo y cuánto queda.

### Herramientas y Ayuda

* `Ctrl+W` (`Control+W` en macOS): Recuento de palabras y tiempo de lectura, de la selección si la hay.
* `Ctrl+I`: Información del documento.
* `Ctrl+Shift+O`: OCR por lotes.
* `Ctrl+Shift+R`: Reconocer la página actual con OCR.
* `Ctrl+Shift+S`: Establecer o cancelar el temporizador de suspensión.
* `Ctrl+,`: Configuración.
* `F1`: Abrir este manual en el navegador.
* `Shift+F1`: Abrir este manual en Paperback.
* `Ctrl+Shift+U`: Buscar actualizaciones.
* `Ctrl+D`: Donar.
* `Ctrl+F1`: Acerca de Paperback.

### Pestañas y el documento

* `Ctrl+Tab` y `Ctrl+Shift+Tab`: documento siguiente y anterior.
* `Ctrl+1` a `Ctrl+9`: ir a uno de los primeros nueve documentos.
* `Delete`, en la fila de pestañas: cerrar ese documento.
* `Enter` o `Space`: seguir un enlace, o abrir una tabla o una fórmula.
* `Enter` en una página escaneada o una imagen: leer su texto con OCR.
* `Shift+F10`: abrir el menú contextual.

## Configuración

Presiona `Ctrl+,` para abrir Configuración. En macOS, los cambios se aplican a medida que los haces. En el resto de plataformas, se aplican al presionar Aceptar.

### General

* "Restaurar documentos abiertos anteriormente al iniciar" está activada de forma predeterminada.
* "Recargar automáticamente los documentos modificados" está activada de forma predeterminada.
* "Número de documentos recientes para mostrar" es la cantidad de documentos que aparecen en el menú Documentos recientes. Mostrar todos, en ese menú, siempre incluye todos.
* "Iniciar maximizado" abre la ventana de Paperback en tamaño completo.
* "Minimizar a la bandeja del sistema" es para Windows.
* "Buscar actualizaciones al iniciar", y cuánto esperar antes de volver a preguntar si respondes que no.
* "Idioma" es el idioma en el que está Paperback.
* Personalizar atajos de teclado.

### Leyendo

* "Mostrar menú Ir compacto" coloca los comandos de encabezados, enlaces, etc. en submenús. Desactívala para tenerlos todos en un solo menú largo.
* "Navegación cíclica" vuelve a empezar desde el otro extremo cuando ya no hay más encabezados, enlaces, etc.
* "Mover al inicio de la línea" coloca el cursor al inicio de cada línea a la que te desplazas con las flechas. Es para Windows.
* "Resaltar texto encontrado" selecciona lo que encuentra Buscar.
* "Expandir selección desde la posición original del cursor" hace que cada pulsación de `F6` empiece desde donde estaba el cursor, y no desde lo que ya está seleccionado.
* "Velocidad de lectura (palabras por minuto)" sirve para el tiempo de lectura en Recuento de palabras.

### Audio

El capítulo [Escuchar](#listening) trata de las voces y del diccionario de voz.

* "Sonidos de marcadores y notas" elige cuándo se reproducen.
* "Sincronizar el cursor con la reproducción de audio" mueve el cursor junto con la narración.
* "Cantidad de avance de audio" es cuánto saltan `'` y `;` en los audiolibros.
* "Al avanzar más allá del final de un capítulo, continuar en el siguiente".

### Apariencia y documentos

Consulta [Cambiar el aspecto de los libros](#changing-how-books-look), [Cambiar cómo se leen los documentos](#changing-how-documents-are-read) y [Libros en braille](#braille-books).

### Scribe

Consulta [Scribe for Documents](#scribe-for-documents). Esta pestaña está disponible en Windows y macOS.

### Avanzado

* "Canal de actualización" puede ser Estable o Dev. Dev ofrece cada cambio en cuanto lo hago, con errores incluidos.
* "Nivel de registro" indica cuánto escribe Paperback en su registro. Déjalo en Depuración, porque eso me ayuda a corregir un problema que informes.

## pb, la herramienta de línea de comandos

`pb` convierte cualquier documento que Paperback pueda abrir a texto plano, HTML o Markdown. Viene incluida con Paperback. En Windows, el instalador puede añadirla a tu `PATH`. En Linux, el diálogo de instalación lo hace.

Esto muestra un libro como texto:

```
pb book.epub
```

Esto convierte todos los PDF de una carpeta a Markdown y guarda los resultados en una carpeta llamada `out`:

```
pb *.pdf --format markdown --output-dir out
```

Estas son las opciones que probablemente más necesites, y `pb --help` muestra el resto:

* `-f` o `--format`: `text`, `html` o `markdown`.
* `-o` o `--output`: el archivo que se escribirá, para un solo documento.
* `--output-dir`: la carpeta en la que se escribirá, para varios.
* `--force`: reemplaza los archivos que ya existen.
* `--files-from`: convierte los documentos enumerados en un archivo.
* `--pages`, `--lines` o `--percent`: convierte solo una parte, como `--pages 5-10,55`.
* `--ocr-image-pages`: lee con OCR las páginas escaneadas.
* `--layout`: cómo leer las páginas de un PDF: `automatic`, `columns`, `lines` o `drawn-lines`.
* `--metadata`: muestra el título, el autor, etc.
* `--password`: la contraseña del documento.
* `--no-prompt`: nunca se detiene a pedir una contraseña. Es para scripts.
* `--list-formats`: enumera todos los formatos que `pb` puede leer.

También puedes indicarle enlaces web. Pon comillas alrededor de un enlace que contenga `?` o `&`.

## Si algo sale mal

### Informar de un problema

Elige Informar de un problema en el menú Ayuda y cuéntame qué estabas haciendo cuando ocurrió. Se envía el registro de Paperback, a menos que desmarques «Incluir el registro», y Vista previa muestra todo lo que se va a enviar. Añade tu dirección de correo electrónico si quieres recibir una respuesta. Si Paperback se cierra inesperadamente, ofrece hacerlo la próxima vez que lo inicies.

También puedes escribirme desde la [página de soporte](https://paperback.dev/support). Si el problema es un libro en particular, envíalo si puedes.

### JAWS y pantallas braille

Si usas JAWS con una pantalla braille, es posible que los párrafos largos se corten al desplazarte hacia delante. El comando que lee el párrafo actual también se ve afectado. Se trata de un error en cómo JAWS maneja el control de texto RICHEDIT50W, no de algo propio de Paperback, y tardó bastante en salir una solución dado el entusiasmo de Vispero por responder a los problemas con software de código abierto.

La solución alternativa llegó desde el grupo de debate de JAWS, tras meses de espera. Edita `paperback.jcf` y establece "Braille Presentation and Panning" en "Always use DOM if available". Activa también "Pan Text by Paragraph"; de lo contrario, la pantalla se queda en el mismo párrafo.

### JAWS no dice los mensajes de Paperback

Si JAWS no dice nada al presionar `H` en un documento sin encabezados, presiona `Insert+6` con Paperback abierto para acceder a Settings Center. Busca "notification" y marca "Enable accessible notification events". Esto cambia la configuración solo para Paperback.

### Un archivo no se abre

* Si Paperback no sabe de qué tipo es el archivo, pregunta cómo quieres abrirlo.
* Si un documento tiene contraseña, Paperback la solicita.
* Paperback no puede abrir libros con DRM, entre ellos la mayoría de los libros de Kindle.

### Actualizaciones

Paperback busca actualizaciones al iniciar. Si rechazas una, espera 12 horas antes de volver a preguntar. Puedes cambiarlo, o desactivarlo, en la pestaña General de Configuración. Ayuda > Buscar actualizaciones siempre busca.

## Idiomas compatibles

Paperback está en inglés y en los idiomas que aparecen a continuación. Si quieres añadir el tuyo o mejorar uno, lee la [guía de traducción](https://paperback.dev/translations).

* bosnio
* checo
* neerlandés
* finés
* francés
* alemán
* húngaro
* japonés
* polaco
* portugués (Brasil)
* ruso
* chino simplificado
* serbio
* español
* ucraniano
* vietnamita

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
