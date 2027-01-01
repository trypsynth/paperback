<!-- machine-translated from doc/changelog.md (source-hash: 1484ef05ce777b06; sections: c43d03e2,e4f1f136,8a420561,436e75b4,329278e6,f0374440,62e84dea,6bbe9088,19cc14d9,7ad955dc,3543aacf,4b749787,36d411fa,99db8b67,ce69b2d9,f9fbbaaa,80b572d9,2ddd81eb,4045d9a6,b99edfe2,e2f39871,0a55e308,d89c8565); please review and edit as needed -->

# Registro de Mudanças

## Versão 1.4

### Adicionado

#### Livros em várias versões
* Um EPUB que contém mais de uma versão do texto, como um romance e sua tradução, ou uma Bíblia em várias versões, abre na versão do seu idioma. `F8` e `Shift+F8` vão para a próxima versão e para a versão anterior e mantêm você na mesma passagem, e `Ctrl+F8` (`Cmd+F8` no macOS) lista todas. O Paperback lembra a versão que você escolhe, e seus marcadores e notas acompanham você em cada uma.
* No iOS e no Android, esses livros abrem no idioma do seu celular.

#### Android
* Um novo visual, com as cores próprias do Paperback, com uma Página de papel aconchegante e a opção de uma fonte serifada para o texto dos livros.
* Uma chave Ouvir e Ler abaixo das abas substitui os itens de modo no menu. Ouvir mostra o capítulo e uma passagem maior, com um controle deslizante ao longo do livro.
* Ler exibe as imagens de um livro, com suas descrições como legendas.
* Sem nenhum livro aberto, o Paperback explica o que faz e oferece Abrir um livro e Experimentar um livro de exemplo.

#### Matemática
* Mostrar matemática como, na aba Documentos das Configurações e nas Configurações no iOS e no Android, escreve as fórmulas como AsciiMath, palavras simples, braille Nemeth ou Unified English Braille. A leitura em voz alta sempre as diz em palavras.
* No iOS e no Android, tocar em uma fórmula, ou na ação Mostrar fórmula, abre-a isoladamente.

#### Leitura e seleção
* `F6` seleciona mais a cada vez que você o pressiona: a palavra, a frase, a linha, o parágrafo, a página e, por fim, o documento inteiro. `Shift+F6` volta uma etapa, e `Ctrl+F6` lê a seleção. No macOS e no Linux não há a etapa de linha.
* Ferramentas > Exportar seleção salva apenas o texto selecionado, como texto simples, HTML ou Markdown.
* Limitar comprimento da linha, na aba Aparência das Configurações, mantém as linhas com aproximadamente o número de caracteres que você escolher. Os leitores de tela também leem as linhas mais curtas.
* Usar cor de papel, na configuração de cor de fundo, oferece uma página de tom quente que combina com a cor do texto.
* Ocultar imagens e figuras, na aba Documentos das Configurações, e nas Configurações no iOS e no Android, remove do texto as imagens e suas descrições.
* Remover linhas vazias de documentos TXT e RTF, nos mesmos locais, remove todas as linhas vazias. Deixe desativada para livros que marcam parágrafos apenas com uma linha vazia, como os do Project Gutenberg.
* No Windows e no macOS, desativar "Marcar links no texto", na aba Documentos das Configurações, impede que os leitores de tela digam "link" durante a leitura. Você ainda pode ir até os links e segui-los.

#### Leitura em voz alta
* No Windows, sintetizadores SAPI 4, como Microsoft Sam, Mary e Mike, TruVoice e IBM ViaVoice, fazem a leitura em voz alta. Depois de instalado, o SAPI 4 aparece como um mecanismo próprio na aba Áudio das Configurações. Se um sintetizador antigo travar, seu livro continua aberto e a leitura prossegue.
* No Windows, as vozes SAPI 5 de 32 bits são listadas junto com as demais em SAPI 5. O nome de cada voz indica se ela é de 32 bits ou de 64 bits, e uma caixa de seleção oculta as vozes de 32 bits que também têm uma versão de 64 bits.

#### Braille
* Livros em braille inglês abrem no código em que foram escritos, EBAE ou UEB. Se o Paperback errar em algum, escolha o código em Exibição > Código braille.
* Negrito, itálico e sublinhado em livros em braille são exibidos e mantidos nas exportações em HTML e Markdown.

#### Scribe for Documents
* A barra de status mostra quanto de um PDF já foi convertido.
* Salvar como, em Meus documentos, salva um documento convertido como um livro EPUB, um documento do Word, um PDF, uma página web, um arquivo braille, um livro falado DAISY, um áudio MP3 ou um livro MOBI.

#### Novos formatos
* Livros do Kurzweil 1000 (`.kes`), com seus marcadores, links e notas. Na primeira vez, o livro abre no ponto em que o Kurzweil 1000 parou.
* Arquivos de áudio individuais FLAC, Ogg, Opus, WAV, AIFF e M4A, com os capítulos em arquivos Opus, Ogg e FLAC.
* Arquivos braille do Duxbury e do MicroBraille (`.brl`).
* Modelos do Word e do OpenDocument, livros `.prc` e `.htmlz` do Calibre.

#### iOS
* O índice informa em que ponto do livro cada capítulo começa.
* Ouvir mostra, abaixo do controle deslizante, quanto do capítulo você já percorreu.

#### Geral
* Um layout de página que mantém cada linha separada na ordem própria do PDF, sem procurar colunas, de modo que uma tabela cujas células se quebram em várias linhas mantém cada célula unida. Está na aba Documentos das Configurações e em Exibição > Layout de página, e a configuração antiga que mantinha as linhas separadas agora passa para ela. `pb --layout drawn-lines` faz o mesmo.
* Reabrir com codificação, no menu Exibição e em Mais opções no iOS e no Android, define a codificação de caracteres de um documento de texto, HTML, Markdown ou reStructuredText cujas letras aparecem erradas. `pb --encoding` faz o mesmo, e `pb --list-encodings` lista as codificações.

#### pb
* `--lines` e `--percent` convertem apenas parte de um documento, assim como `--pages`.
* `--language` escolhe qual versão de um livro converter, no caso de um livro que contém versões em vários idiomas.

### Alterado
* Os documentos abrem em segundo plano, então o Paperback não trava mais com um documento grande. Um documento lento mostra uma janela com um botão Cancelar. Na inicialização, o último documento que você leu abre primeiro.
* Alterar uma configuração, ou um arquivo que muda no disco, não trava mais o Paperback enquanto ele lê seus documentos novamente.
* No macOS, Configurações é uma janela de preferências nativa. Cada alteração é aplicada assim que você a faz, e você pode deixar a janela aberta enquanto lê.
* Os botões dos diálogos dizem o que fazem, como Ir, Abrir, Salvar ou Iniciar, em vez de OK. No macOS, o Índice não tem botões, e os diálogos que só tinham um botão Fechar perderam esse botão: `Return` vai para uma entrada, e `Escape` fecha.
* No Windows, os menus mostram cada atalho como ele aparece no seu layout de teclado.
* Um atalho que precisa de um documento aberto avisa quando não há nenhum, em vez de não fazer nada.
* Os títulos têm mais espaço acima deles, e a visualização de leitura tem margens mais largas.
* Desenhos de linhas sem fundo são desenhados em cor clara sobre uma página escura, no Windows, no macOS e no iOS.
* Várias linhas vazias seguidas em um arquivo TXT ou RTF são mostradas como uma só.
* As fórmulas são lidas mais rápido, e mais símbolos são reconhecidos.
* Arquivos de texto em uma codificação mais antiga, como Windows-1250 ou Windows-1251, são reconhecidos com mais frequência quando estão no idioma em que o Paperback ou seu sistema está configurado.

### Corrigido

#### Geral
* Marcadores, notas e sua posição de leitura permanecem nas mesmas palavras quando o texto de um documento muda, como quando o arquivo é editado ou quando uma configuração altera a forma como ele é lido.
* Um documento danificado que antes fechava o Paperback agora apenas falha ao abrir.
* O Paperback não continua mais em execução depois que sua janela é fechada para uma atualização enquanto um diálogo está aberto.
* PDFs longos com muitas imagens abrem muito mais rápido.

#### Documentos
* Audiolivros do Audible em xHE-AAC, e alguns outros arquivos M4B do Audible, passam a ser reproduzidos em vez de ficarem em silêncio.
* As listas de tarefas em Markdown informam se cada item está marcado.
* A exportação para Markdown grava listas de verdade, com seus níveis de aninhamento e numeração.
* Palavras curtas em alguns PDFs, como os criados com o `ps2pdf` do Ghostscript, não aparecem mais coladas.
* Links da ajuda do Windows que levam a um ponto no meio de um tópico funcionam.
* Páginas de PDF lidas por colunas: um sobrescrito, como o 2 em O(n²), permanece na própria linha em vez de ser lido em uma linha separada, e o número de página posicionado ao lado da última linha de texto é removido em vez de ser lido no meio de uma frase.

#### macOS
* O VoiceOver não faz mais o Paperback parar de responder em livros com muitos links.
* Os títulos no Índice e em Elementos não podem mais ser editados por acidente.

#### iOS e Android
* O índice mostra os capítulos de um livro imediatamente quando todos estão sob uma única entrada.
* iOS: os audiolivros soam melhor, tanto em velocidade normal quanto acelerados.
* iOS: as vozes cujos nomes pareciam iguais, como as Classic Voices, mostram seus nomes completos.

## Versão 1.3

### Adicionado

#### iOS
* Um seletor Ouvir e Ler sob as abas substitui os itens de modo no menu. Ouvir mostra o capítulo e uma passagem maior, com um controle deslizante ao longo do livro, e os controles da barra de leitura parecem botões.
* Ler exibe as imagens de um livro, com as descrições como legendas.
* Cores próprias do Paperback, uma Página de papel quente e a escolha de uma fonte com serifa para o texto do livro. No iPad, as linhas mantêm uma largura confortável.
* Sem nenhum livro aberto, o Paperback diz o que faz, oferece Abrir um livro e oferece Experimentar um livro de exemplo, que abre uma edição ilustrada de Alice no País das Maravilhas.

#### Digitalização
* Salvar digitalização como também salva uma digitalização como imagens JPEG ou um PDF. Eles mantêm apenas as imagens, não o texto reconhecido.
* No Windows, Digitalizar documento funciona com câmeras de documentos, como a PEARL, da Freedom Scientific. Cada vez que você seleciona Digitalizar próxima página, uma foto é tirada, e a imagem é clareada para o OCR.

#### Novos formatos
* Arquivos braille japonês do BES e dos editores que o geram (`.bes`, `.bet`), retrotraduzidos para kana, com os títulos marcados pelo transcritor.

#### Geral
* No Windows e no macOS, as imagens são desenhadas no texto, abaixo do parágrafo a que pertencem.
* No macOS, o VoiceOver diz "link" nos links de um documento e os lista em seu rotor Links, e clicar em um link o segue, como `Enter` faz.
* Livros Kindle comprados na Amazon e livros EPUB bloqueados pela Adobe, pela Apple ou pelo Readium LCP informam que são protegidos por DRM, em vez de falharem como se estivessem corrompidos.

### Alterado
* A visualização de leitura tem uma nova aparência padrão: quebra automática de linha, fonte maior, títulos em negrito, margens e espaço entre os parágrafos.
* Depois que você escolhe Não em uma atualização, o Paperback espera 12 horas antes de perguntar novamente, em vez de perguntar a cada inicialização. Escolha 1 hora, 1 dia ou a próxima inicialização na aba Geral das Configurações. Verificar atualizações continua sempre verificando.
* iOS: Mais opções está agrupado, Documentos recentes fica em Abrir livro, Fechar tudo fica nas abas, e Contagem de palavras saiu do menu. Informação do documento continua mostrando as palavras.
* iOS: a velocidade de fala e o tom nas Configurações, e a velocidade da barra de leitura, são cada um um controle ajustável para o VoiceOver, e o controle deslizante de progresso diz apenas a porcentagem.
* Linux: a instalação faz as mesmas perguntas do instalador do Windows, o Paperback aparece em Abrir com para todos os formatos que lê, e os gerenciadores de arquivos agora reconhecem arquivos braille, Info, OS/2 e Kindle.

### Corrigido
* Livros em chinês e japonês passam a contar cada caractere e cada kana como uma palavra, então as contagens de palavras e os tempos de leitura não ficam mais muito abaixo do real.
* Um zip com partes de audiolivro criado em um Mac não lista mais os arquivos ocultos do Mac como faixas e abre muito mais rápido.
* iOS: parágrafos longos são lidos até o fim no iOS 27.2, em vez de pular para o próximo parágrafo.
* iOS: a tela de bloqueio mostra o ponto em que você está em um audiolivro e quanto tempo ele dura.
* iOS: os livros reabertos na inicialização aparecem como abertos em Documentos recentes, cada livro é listado apenas uma vez, e um livro na pasta do próprio Paperback é encontrado novamente após uma reinstalação.
* Linux: o espaçamento entre linhas e entre parágrafos funciona.

## Versão 1.2

### Adicionado

#### Digitalização
* Arquivo > Digitalizar documento digitaliza papel de um scanner de mesa ou com alimentador de documentos, um lado ou ambos, por meio do suporte de digitalização do próprio sistema, incluindo scanners de rede. O Paperback anuncia cada etapa em voz alta, lê cada página com OCR conforme ela chega, gira páginas que entraram de cabeça para baixo ou de lado e abre a digitalização como um documento que você pode ler, procurar e exportar.
* Redigitalizar substitui uma página que saiu ruim, páginas em branco podem ser deixadas de fora de digitalizações de dois lados, e Salvar Digitalização Como mantém a digitalização, com seu texto, onde você escolher. Uma digitalização interrompida por uma falha é recuperada até sua última página completa.

#### Leitura em voz alta
* Leia qualquer documento em voz alta, com vozes OneCore ou SAPI 5 no Windows e as vozes próprias do sistema no macOS. `Ctrl+Space` inicia e interrompe a leitura, as teclas de busca pulam parágrafos, e as teclas de velocidade e volume funcionam como fazem para livros de áudio.
* Escolha a voz, taxa, tom e pausa entre parágrafos na aba Áudio das Configurações, teste-as com um botão de amostra e dê a um livro sua própria voz.
* A leitura começa na posição do cursor, começa novamente aonde você o move, e move o cursor para cada palavra conforme é falada.
* Um dicionário de fala, da aba Áudio das Configurações, altera como as palavras são lidas em voz alta: cada regra substitui uma palavra ou um padrão, pode corresponder apenas a palavras inteiras ou ser uma expressão regular, e pode ser ativada e desativada.

#### Braille
* Arquivos Braille Ready (`.brf`) e livros PEF abrem retrotraduzidos para impressão, no código braille que você escolher em Configurações.
* Livros eBraille (`.ebrl`) abrem em impressão quando a contêm e são retrotraduzidos com o código braille que nomeiam.
* Livros braille NLS BARD, do zip ou seu `.bopf`, abrem como um livro de todos os seus volumes, no código braille que seu pacote nomeia.
* Para ler livros braille em um display braille, uma configuração na aba Documentos de Configurações os mantém em braille, como braille Unicode, para que o leitor de tela mostre o braille do transcritor em vez de traduzir a impressão de volta para braille. `pb --keep-braille` faz o mesmo.
* Arquivos Braille escritos em ASCII braille de outro país, como norueguês, dinamarquês, francês, espanhol, eslovaco, tcheco ou húngaro, são reconhecidos.

#### Scribe for Documents
* Converta documentos com o Scribe for Documents da Pneuma Solutions, no Windows e macOS, em Serviços > Scribe > Converter Documento, e comece a ler enquanto as páginas chegam. Uma conversão do documento aberto aparece em sua aba.
* Faça login no Scribe na aba Scribe de Configurações, onde você também pode ver as páginas que sobraram e definir os padrões de conversão da sua conta.
* Serviços > Scribe > Meus Documentos abre suas conversões anteriores novamente ou as move para a lixeira.

#### Novos Formatos
* Documentos XPS e OpenXPS.
* Arquivos RAR e histórias em quadrinhos RAR (`.cbr`).
* Manuais GNU Info, compactados ou divididos, com seus menus, referências cruzadas e índice.
* Arquivos e livros de ajuda OS/2 (`.inf`, `.hlp`), com suas imagens e links.
* Livros PalmDOC.
* Páginas `.shtml` e livros EPUB que não são compactados, abertos por seu `.opf`.
* Um zip de partes MP3 ou M4B abre como um audiolivro.
* Arquivos de ajuda Qt (`.qch`), a documentação que o Qt Assistant e o Qt Creator leem, como a própria Qt e CMake.
* Livros QRead (`.qrd`), as cópias que o QRead salvou de cada livro que abriu, que abrem onde o QRead parou pela primeira vez.

#### Audiolivros
* Ir para Hora (`Ctrl+J`) salta para um horário, como `1:23:45` ou `+5:00`.
* `=` também informa o seu progresso no livro e quanto tempo falta, e `Shift+=` faz o mesmo para o capítulo, também disponível no menu Áudio como Announce Chapter Time.
* Ir para Porcentagem reproduz a partir desse ponto, não do início do capítulo em que ele se encontra.
* Os botões de reprodução, pausa e avanço de um fone de ouvido controlam o livro, e a reprodução muda para um novo dispositivo de saída padrão quando ele é alterado.

#### Geral
* Relatar um Problema, no menu Ajuda, envia um relatório do que deu errado e é oferecido na próxima inicialização após o Paperback fechar inesperadamente.
* `Shift+=` em um livro de texto diz o quão longe você está no capítulo e quantas palavras restam.
* Imagens com uma descrição vazia em livros EPUB e HTML aparecem quando são grandes o suficiente para ser conteúdo, como cartas digitalizadas e figuras.
* Fórmulas dentro de links e células de tabela podem ser navegadas.
* A exportação HTML mantém blocos de citação, figuras, listas de definição, notas laterais, quebras de linha, sobrescritos e subscritos.
* No Windows, leitores de tela dizem "link" nos links de um documento conforme você lê, e clicar em um link o segue, assim como `Enter` faz.
* Uma configuração de disposição de página para PDFs lidos fora de ordem, na guia Documentos de Configurações e para um documento em Visualização > Disposição de Página: por colunas encontra as colunas de onde o texto está em vez de seguir o documento e pode manter cada linha separada. Substitui a configuração que mantinha as linhas separadas. `pb --layout` faz o mesmo.

#### iOS e Android
* Ir para tem um modo de Tempo para audiolivros, com `Cmd+J` em um teclado de iPad, e a tela de reprodução mostra o quanto você avançou e quanto tempo o livro dura.
* Cada livro lembra sua unidade de navegação.
* Fechar tudo, no menu Mais opções, fecha todos os documentos abertos.
* Marcadores e anotações, a partir de um botão na barra superior do leitor: mantenha-o pressionado ou use as ações do leitor de tela para adicionar uma anotação ou abrir a lista de Marcadores. São os mesmos marcadores que o desktop mantém, portanto eles viajam em arquivos `.paperback`, e as teclas de marcador do desktop funcionam com um teclado.
* Tocar no progresso sob a barra de leitura em voz alta muda para o do capítulo: seu nome, percentagem e palavras restantes, ou seus tempos em um audiolivro.
* A configuração de disposição de página para PDFs lidos fora de ordem está em Configurações e no menu Mais opções para um documento PDF ou XPS.
* Android tem um dicionário de fala em Configurações, e ambos os aplicativos agora leem suas regras exatamente como o desktop faz. As regras salvas no iOS são transferidas na primeira vez que ele abre.

#### pb
* pb é duas a quatro vezes mais rápido na maioria dos formatos de texto e converte tantos documentos de uma vez quantos processadores houver, ou quantos `--jobs` indicar.
* `--braille-table` escolhe o código de um livro em braille, `--list-braille-tables` lista os códigos e `--version` diz qual pb é.

### Alterações
* Configurações é dividido em seis abas, uma para cada tipo de configuração.
* PDFs, grandes referências de CHM e livros MOBI abrem mais rapidamente.
* O instalador do Windows solicita menos: Paperback aparece em Abrir com para todos os formatos que lê, e a instalação oferece apenas torná-lo o aplicativo padrão para livros EPUB e PDFs. O atalho do Menu Iniciar agora está ativado por padrão.
* O instalador do Windows abre no seu idioma de exibição do Windows quando Paperback é traduzido para ele, e pergunta qual idioma usar quando não está.

### Corrigido

#### Geral
* Atalhos de pontuação funcionam em qualquer disposição de teclado, combinados pela posição da tecla em um teclado americano.
* Paperback não trava mais quando um atalho com `Shift` e pontuação abre Configurações, quando um arquivo que não consegue ler é aberto pela linha de comando, ou quando resultados de OCR, um arquivo de outra cópia, ou o cronômetro de suspensão chegam enquanto um diálogo está aberto.
* Documentos HTML e XML muito profundamente aninhados não causam mais falha.
* Uma configuração que não carrega é mantida como um arquivo `.bad` em vez de ser sobrescrita, e salvar não pode mais deixá-la escrita parcialmente.
* Arquivo > Sair salva o tamanho da janela e a aba aberta, e remove o ícone da bandeja.
* Paperback oculto na bandeja não mantém mais um núcleo do processador ocupado, e diálogos fechados não permanecem mais na memória.
* Abrir vários arquivos enquanto Paperback está em execução abre todos eles.
* O título do documento é anunciado quando ele abre sem um diálogo fechar primeiro.
* O número do capítulo de uma entrada de conteúdo é anunciado com seu título.
* No macOS e Linux, um documento muito longo para carregar de uma vez não avança mais até o final e salva isso como a posição de leitura.
* No macOS, a reprodução muda para o novo dispositivo de saída padrão, como quando os fones de ouvido são desconectados, em vez de ficar em silêncio até o Paperback reiniciar.
* No macOS, o VoiceOver lê os controles de cada grupo de Configurações dentro do grupo, nomeia campos numéricos como Velocidade de leitura de acordo com seus rótulos e não lê mais duas vezes o nome de uma lista suspensa.

#### Documentos
* Páginas que usam uma tabela para seu layout são lidas como texto, portanto Localizar, `Enter` e títulos funcionam nelas.
* Listas de palavras que reiniciam sua numeração numeran o mesmo valor toda vez, a partir de seu valor de reinicialização.
* Linhas de tabela OpenDocument dentro de linhas de cabeçalho e grupos de linhas não são mais descartadas.
* Listas aninhadas em livros DTBook mantêm seus níveis.
* Arquivos MOBI danificados não causam mais falhas.
* Uma página de manual que redireciona para uma que não está instalada indica qual página.
* Arquivos de texto em uma página de código da Europa Central ou outra página de código nacional, e arquivos de texto DOS, abrem com os caracteres corretos em vez de símbolos dentro das palavras.
* Uma entrada de conteúdo cuja âncora cai dentro de sua linha de título, como após uma capitular, chega ao início dessa linha, e seu título é lido conforme escrito.
* A exportação Markdown não escreve mais marcadores de negrito ou itálico vazios.

#### iOS e Android
* iOS: a leitura em voz alta não para mais após o primeiro parágrafo no iOS 27.3.
* iOS: fechar um livro baixado o mantém fechado.
* Android: links, imagens e tabelas não são mais colocados incorretamente após um emoji na mesma linha.
* Remover um documento aberto de Documentos Recentes o fecha, como no Windows.
* iOS: o VoiceOver não oferece mais Remover duas vezes em Documentos Recentes, e Tamanho do Texto e Pausa entre Parágrafos em Configurações são cada um um controle ajustável.

#### Linux
* A compilação do Linux funciona no Ubuntu 24.04 e em outros sistemas com seu glibc, novamente.
* Um arquivo enviado para uma cópia em execução é aberto imediatamente.

## Versão 1.1

### Adicionado

#### Geral
* Uma tradução húngara e guia do usuário.
* Abrir um documento a partir de um link, em todas as plataformas. `F5` o baixa novamente.
* `F5` recarrega o documento.
* `Ctrl+1` a `Ctrl+9` pulam para seus primeiros nove documentos abertos.
* `Ctrl+Tab` e `Ctrl+Shift+Tab` alternam documentos no macOS e Linux.
* O diálogo Abrir Documento e Todos os documentos abrem cada documento que você escolhe, cada um em sua própria aba.
* Salvar uma imagem a partir do menu de contexto.
* Exportar Marcadores e anotações como texto ou HTML.
* Configurações para o nível de log e para se Localizar seleciona sua correspondência.
* A tecla de atalho da janela pode ser qualquer tecla, configurada na nova aba Em todo o sistema de Atalhos do Teclado.
* Copiar informa quanto foi copiado, e o texto permanece na área de transferência após o Paperback fechar.
* Cada item de menu tem sua própria tecla de acesso em todos os idiomas.
* Um zip ilegível abre como uma lista dos documentos dentro dele.

#### Novos Formatos
* Word for Windows 1 e 2, Word for DOS, Word for Mac 4 e 5, e as edições Unicode do Word 6 e 95.
* PowerPoint 95.
* FictionBook compactado (`.fb2.zip`).
* Livros DAISY 3 que são apenas um DTBook em um zip, ou apenas áudio.

#### OCR
* OCR no Linux, através do Tesseract.
* Reconhecer Página Atual (`Ctrl+Shift+R`) lê novamente a página em que você está, mesmo se ela tiver texto.
* `Enter` em uma imagem lê seu texto.
* O texto reconhecido segue o layout da página e é memorizado, portanto um documento digitalizado abre com seu texto.
* OCR em Lote pode refazer páginas que têm texto, lê várias páginas de uma vez e para quando você fecha o documento.

#### Livros de Áudio
* Velocidades até 4x em qualquer lugar, lembradas entre sessões.
* Controles de volume.

#### Documentos PDF
* Um novo mecanismo PDF: mais rápido, usa todos os núcleos da CPU e não requer biblioteca pdfium.
* Títulos encontrados em páginas sem tags e títulos melhores.
* Uma configuração para manter cabeçalhos e rodapés de página repetidos.

#### Outros Documentos
* Word: listas numeradas e com marcadores, notas de rodapé, notas finais, comentários, texto alternativo de imagem, navegação de listas e páginas próprias do Word.
* OpenDocument: notas de rodapé e comentários após o texto.
* Títulos e autores dos metadados do documento em Word, PowerPoint, OpenDocument, RTF, Markdown e reStructuredText.
* Comics: título, escritor, tipos de página e marcadores de ComicInfo.xml.
* FB2: títulos, sumário e linhas de verso separadas.
* Imagens em livros MOBI, KF8 e DAISY compactados podem ser salvas e lidas com OCR.
* Matemática delimitada por cifrão em Markdown.
* Diretivas Sphinx em reStructuredText.
* Imagens sem descrição aparecem como [Image].

#### iOS e Android
* Uma linha Idioma em Configurações.
* Informação do Documento mostra seu progresso, e a contagem de arquivos e tempo de execução de um audiolivro.
* O modo de texto é lembrado.
* Continue lendo continuamente após uma Localizar.
* iOS: modo de texto reconstruído para VoiceOver. Leitura em voz alta passa por todo o livro, os rotores alcançam tudo, listas e tabelas são listas e tabelas reais, gestos de três dedos viram páginas, e o toque de três dedos fornece a página e a percentagem.
* iOS: uma voz, taxa e tom por livro, de Fala para Este Livro.
* iOS: documentos protegidos por senha.
* iOS: compartilhe livros DAISY compactados e audiolivros MP3 para Paperback.
* iOS: o temporizador de sono interrompe audiolivros.
* iOS: eslovaco e ucraniano.
* Android: mudanças de taxa e tom se aplicam ao parágrafo sendo lido, e funcionam com o mecanismo padrão do sistema.
* Android: é executado em dispositivos x86_64.

#### macOS
* Um app universal, nativo em Intel e Apple silicon.
* pb está incluído no app.

#### pb
* Converter por página, uma pasta inteira, uma lista de arquivos (`--files-from`), ou um link.

### Alterado
* A barra de menus foi reorganizada em oito menus.
* A barra de status diz "Progresso" em vez de "Leitura".
* Os comandos de menu anunciam o que fizeram, em vez de serem abafados enquanto o menu fecha.
* As atualizações fecham Paperback normalmente e o trazem de volta para a frente.
* Arquivos de texto grandes abrem com uma fração da memória, e o limite de 4 GB foi eliminado.
* A conversão de MOBI, Word e HTML, Localizar Tudo e a pesquisa em Todos os documentos são mais rápidas.
* O executável do Windows é 3 MB menor.

### Corrigido

#### Geral
* Atalhos de pontuação em layouts de teclado que precisam de Shift para eles; Atalhos flags qualquer um que seu layout não consegue digitar.
* O foco retorna ao documento após `Win+D`.
* Travamentos ao abrir Marcadores para um novo documento, em Localizar Tudo e em alguns arquivos MOBI danificados.
* Localizar Regex seleciona toda a correspondência.
* A barra de status de um audiolivro não muda mais entre progresso de áudio e texto.
* A contagem de palavras inclui o texto lido com OCR.
* As páginas digitalizadas não anunciam mais sua própria imagem.
* A opção PATH do instalador.
* As atualizações do Linux encontram seus downloads, e uma AppImage é atualizada como uma AppImage.
* A linha de comentário em arquivos Word e OpenDocument é traduzida.

#### Documentos
* Arquivos do Windows Write que foram abertos como binários.
* PDF: texto repetido em quebras de página em PDFs marcados, colunas segundas lidas primeiro, espaços perdidos e hífens de fim de linha, texto em fontes Type 3 e líderes de ponto de conteúdo.
* RTF: terminações de linha CR nuas, listas com marcadores de travessão, texto antes do primeiro parágrafo, texto acentuado e CJK, texto perdido após uma barra invertida escapada e RTF salvo como `.doc`.
* Arquivos do Word e PowerPoint com contêineres danificados que o Word ainda abre.
* Texto do Word em alterações rastreadas, campos e células de tabela.
* Links do PowerPoint, slides sem texto e emoji.
* `<` e `&` em células de tabela do Word, PowerPoint e OpenDocument.
* Arquivos OpenDocument protegidos por senha do LibreOffice atual.
* Arquivos CHM em sua página de código, e arquivos HTML e DAISY em sua codificação declarada.
* Livros DAISY compactados cujas referências usam a grafia incorreta e livros DAISY 2.02 lendo apenas a primeira frase de uma seção.
* Páginas de manual que redirecionam com `.so`.
* Front matter do Markdown lido como texto.

#### macOS
* Navegação de início de linha, ativação de teclado e anúncios de cópia.
* O comando de menu de contexto do VoiceOver abre o próprio menu do Paperback.
* Os atalhos de menu não são mais anunciados sobre o que fazem.

#### iOS e Android
* iOS: o app não é mais encerrado ao restaurar livros grandes.
* iOS: reabre na aba que você estava lendo, fechar uma aba não lê mais o livro anterior, e Documentos Recentes mantêm sua ordem.
* iOS: audiolivros não são mais extraídos novamente a cada inicialização.
* iOS: regras regex de dicionário de fala aceitam `\1`.
* Android: Leitura em voz alta de documentos protegidos por Senha.
* Android: Anterior no topo não relê mais o primeiro parágrafo, e modo de texto não bloqueia mais sua rolagem.
* Android: menor consumo de bateria durante leitura e pausa.

## Versão 1.0

1.0 é o primeiro lançamento em todas as cinco plataformas: Windows, macOS, Linux, iOS e Android, com os aplicativos para iOS e Android na App Store e no Google Play.

### Adicionado

#### Geral
* Suporte a Linux, como um AppImage ou tar.gz, com integração de desktop para que documentos sejam abertos pelo seu gerenciador de arquivos.
* Marque o início de uma seleção com `Alt+F9`, copie tudo dali até onde você chegou com `Alt+F10`, e volte à marca com `Alt+Shift+F9`, para copiar um longo trecho de texto sem usar shift+setas. Todos os três estão em Ferramentas > Selecionar e copiar.
* O atalho `=` agora anuncia a página bem como a porcentagem, por exemplo, "15%, página 30", e permanece como era para documentos sem números de página.
* A caixa Sobre agora mostra a licença do Paperback e todos os tradutores.
* Uma tradução ucraniana.

#### Novos Formatos
* Arquivos de histórias em quadrinhos (`.cbz`).
* Audiolivros M4B, divididos em seus capítulos.
* Páginas de manual, tanto `man` quanto BSD `mdoc`, compactados ou não.
* Audiolivros MP3, divididos em capítulos quando o arquivo os possui.
* Documentos reStructuredText.
* Arquivos Windows Write (`.wri`).
* Arquivos WinHelp (`.hlp`).
* Documentos Word 6 e Word 95.

#### OCR
* Páginas de PDF digitalizadas agora podem ser reconhecidas com o OCR integrado ao Windows e macOS. Pressione `Enter` em uma página digitalizada para reconhecê-la, ou use OCR em Lote (`Ctrl+Shift+O`) para um intervalo de páginas.

#### Navegação
* Fórmulas MathML em EPUB e HTML são renderizadas como AsciiMath usando MathCAT. Use `M` ou `Shift+M` para navegar por fórmulas, depois `Enter` ou `Space` para abrir o MathML original em Visualização de Fórmula.
* Um botão Localizar Tudo no diálogo Localizar, listando cada linha com uma correspondência para que você possa pular direto para a que deseja.
* Visualizações de Tabelas, Listas e Páginas na lista de elementos (`F7`).
* Ir para linha, Ir para página e Ir para porcentagem agora aceitam `+n` e `-n` para se mover em relação a onde você está.
* Livros EPUB, MOBI e CHM sem títulos próprios agora têm navegação por títulos a partir do índice.
* Livros KF8 (AZW3) agora suportam navegação por seção.
* Páginas EPUB que são apenas uma imagem agora mostram uma linha para ela, para que você possa pousar nelas em vez de pular direto.

#### Audiolivros
* Controles de velocidade de reprodução, de metade da velocidade até três vezes mais rápido. Use `Ctrl+Shift+.` e `Ctrl+Shift+,`, ou o menu Ferramentas.
* Marcadores e anotações em livros apenas de áudio agora lembram a hora exata em que você os definiu.
* Posição seguinte e anterior (`Alt+Left` e `Alt+Right`) agora funcionam em audiolivros.
* O progresso através de um audiolivro agora é medido pela sua gravação, então Ir para Porcentagem e a barra de status correspondem a quanto você realmente percorreu.

#### Documentos Recentes
* Um item Limpar Documentos Recentes no submenu Documentos Recentes.

#### Documentos PDF
* Uma configuração para manter cada linha de um PDF separada, em vez de uni-las em parágrafos.
* Imagens e figuras em PDFs agora são anunciadas.
* PDFs que possuem estrutura de leitura mas não marcam suas imagens agora anunciam essas imagens, em vez de omiti-las do livro completamente.

#### Visualização da Web
* Qualquer documento agora pode ser aberto na visualização web, não apenas EPUB, HTML e Markdown.

#### Legibilidade
* Títulos agora são desenhados em um tamanho que corresponde ao seu nível, e imagens e tabelas são separadas do texto ao redor delas.

#### pb
* `pb --list-formats` lista todos os formatos que pb pode ler.
* pb agora informa qual arquivo não pôde ler e por quê.

### Corrigido

#### Geral
* Um livro reabertu na inicialização agora é lido imediatamente, em vez de permanecer silencioso até que fosse fechado e aberto novamente.
* Um documento cujo arquivo desapareceu agora pode ser removido de Todos os documentos, em vez de permanecer na lista por mais que você confirme.
* Corrigido um travamento ao fechar Paperback.
* Fechar Paperback agora oculta a janela imediatamente, em vez de deixá-la na tela enquanto salva.
* Livros grandes com pouca formatação agora abrem em cerca de metade do tempo.
* Mensagens escolhidas de um menu, como "Este documento não possui áudio", não são mais interrompidas pelo leitor de tela antes de você ouvi-las.
* Abrir um documento não deixa mais Reabrir Último Fechado ativado quando não há nada para reabrir.
* Paperback não tenta mais repetidamente documentos em sua lista recente que desapareceram e limita quantos documentos recentes armazena.
* O arquivo antigo de configurações INI agora é deletado após ter sido movido para o novo formato.
* Os títulos dos diálogos de fonte e cor, e o menu Exportar Como em vietnamita, agora estão traduzidos.
* A atualização agora traz a janela relançada para frente, em vez de deixá-la atrás de todas as outras janelas em Alt+Tab.
* Quebra de palavras agora se aplica imediatamente em documentos grandes, em vez de recarregar tudo.

#### Navegação
* `Alt+Left` agora volta para onde você saltou, em vez de ir para uma posição mais antiga.
* Sons de marcador agora tocam apenas quando você se move sobre um marcador, não quando você chega à linha onde ele está.
* Fechar o índice, a lista de elementos e os diálogos Ir para agora leva direto à linha de destino, em vez de fazer você esperar o leitor de tela ler a janela novamente.
* Ir para linha, Ir para página e Ir para porcentagem agora recusam números fora do documento, em vez de ir silenciosamente para outro lugar.
* NVDA não mais corta o aviso quando um documento não tem páginas.
* Pressionar OK no índice sem se mover agora vai para a entrada que já estava selecionada.
* O índice, a lista de elementos e a lista de marcadores não ficam mais lentos nem travam em livros com milhares de entradas.
* Seta para Cima e Seta para Baixo agora lembram sua coluna por documento, em vez de carregar quando você muda de abas.

#### Audiobooks
* A reprodução de áudio agora usa `Control+Space` no macOS, já que `Command+Space` pertence ao Spotlight.

#### Documentos PDF
* Corrigido problema em que PDFs exportados do Apple Pages eram lidos como texto simples, sem os títulos e listas com os quais foram escritos.
* Corrigido problema em que parágrafos e títulos em PDFs se dividiam em cada linha, e palavras se separavam em espaços.
* Corrigido problema em que títulos PDF numerados se uniam em um único título.
* Corrigido problema em que PDFs cuja árvore de estrutura não levava a nenhum texto abriam vazios.
* Linhas definidas em uma fonte monoespacial, como código, não são mais unidas em parágrafos.
* Cabeçalhos e rodapés de página não são mais lidos em cada página de PDFs não marcados.
* PDFs que marcam seus cabeçalhos e rodapés de página como texto ordinário não repetem mais o título e o número da página entre dois parágrafos em cada página.
* PDFs agora exibem seu título real, em vez do nome do arquivo.

#### Livros MOBI/AZW3
* Livros MOBI grandes não ficam mais sem memória e não são mais cortados após 20 MB.
* Livros MOBI e AZW3 agora abrem muito mais rápido.
* Corrigido problema de livros MOBI perderem sua lista de capítulos.
* Corrigido texto distorcido onde livros MOBI passam de um registro para o próximo.

#### Visualização da Web
* A visualização da web não carrega mais o livro inteiro de uma vez.
* A visualização da web agora mostra documentos inteiros quando o leitor os mostra inteiros, em vez de apenas uma fatia deles.

#### Outros Formatos
* Livros FictionBook (.fb2) escritos em windows-1251, que é a maioria deles, agora abrem em vez de falharem completamente na leitura.
* Livros FictionBook que usam um namespace ou uma entidade HTML que nunca declararam agora abrem, em vez de serem recusados como corrompidos.
* Livros em codificações legadas agora abrem muito mais rápido.
* Corrigido alguns arquivos de texto chinês abrindo como texto distorcido.
* Arquivos OpenDocument protegidos por Senha agora solicitam sua senha, em vez de serem relatados como corrompidos.
* Arquivos PowerPoint legados protegidos por Senha agora abrem, e slides PowerPoint legados não perdem mais seu texto.
* Arquivos de texto simples salvos com uma extensão `.rtf` agora abrem como texto, em vez de falharem com um erro.
* Palavras de controle RTF não aparecem mais como texto.

### iOS e Android

Os aplicativos iOS e Android abrem todos os formatos que o desktop abre e incluem:

* Leitura em voz alta, com sua escolha de voz, velocidade e tom; um controle de velocidade de fala direto na barra de leitura; e uma pausa opcional entre parágrafos.
* Reprodução de audiolivros DAISY, M4B e MP3, que continua em segundo plano e a partir da tela de bloqueio.
* Navegação por títulos, páginas, links, tabelas, listas e mais a partir da barra de leitura, além do índice e de Localizar.
* Um temporizador de sono, contagem de palavras e exportação de documentos, além de um dicionário de fala no iOS. No iOS, a exportação ocorre através da folha de compartilhamento, para que um livro possa ir para outro aplicativo ou para Arquivos, em outro formato ou exatamente como está.
* Opções de tamanho de texto, espaçamento e texto de alto contraste.
* Atalhos de teclado que correspondem ao desktop.

## Versão 0.9.2
* Audiolivros não fazem mais o seu leitor de tela ler uma sequência de espaços quando você coloca o foco no campo de texto.
* Audiolivros agora nomeiam o arquivo conforme você percorre as seções.
* Audiolivros agora informam seu comprimento real, em vez de afirmar que cada arquivo neles dura 24 horas.
* Fechar a Web View com Escape não exibe mais um alerta de depuração após você ter seguido um link dentro dela.
* Copiar após Selecionar Tudo agora oferece o documento inteiro, em vez de apenas a parte carregada atualmente.
* Localizar agora vai direto para a linha encontrada, em vez de fazer você ouvir o leitor de tela ler a janela novamente quando o foco retorna ao livro.
* Corrigido EPUB que carregam um bloco ZIP64 estranho recusando-se a abrir com "Invalid local file header".
* Corrigido documentos longos voltando para seu início enquanto um leitor de tela os lê continuamente.
* Links no WebView agora o levam para a seção para a qual apontam, em vez de falhar com "File not found".
* O anúncio automático "Document reloaded" não interrompe mais seu leitor de tela no meio da frase, em vez disso esperando por ele terminar o que estava dizendo.
* A aba Geral do diálogo Configurações agora percorre suas opções na ordem em que aparecem na tela, com o canal de atualização diretamente após a opção de verificar atualizações.
* Windows agora sempre mostrará "Paperback" no menu Abrir com, em vez da tagline completa do programa.
* Contagem de Palavras e Informações do Documento agora mostram quantos arquivos um audiolivro contém e quanto tempo ele dura no total.

## Versão 0.9.1
* Marcador e nota sons agora tocam no macOS.
* Livros DAISY agora reproduzem seu áudio no macOS, em vez de abrir e rastrear sua linha do tempo em silêncio.
* Corrigidas aspas curvas, travessões e caracteres semelhantes que sumiam de documentos RTF, juntando as palavras ao redor.
* Corrigido vazamento de dados brutos de imagens RTF no documento como texto distorcido.
* Corrigido o submenu Documentos Recentes mantendo entradas obsoletas até que algo mais acontecesse para reconstruí-lo.
* Os aceleradores de teclado estão de volta em cada tradução, então os menus do russo têm acesso ao teclado novamente.
* Grandes documentos CHM agora abrem até sete vezes mais rápido.
* Documentos abertos agora são registrados no Windows, então aparecem na jump list da barra de tarefas e na lista recente do menu Iniciar.
* Configurações foi renomeado de Opções, correspondendo aos aplicativos móveis e, no macOS, à convenção da plataforma.
* Paperback agora lembra a posição, o tamanho e o estado maximizado de sua janela entre as execuções.
* Formas plurais agora são traduzidas, então mensagens que contam coisas são lidas corretamente em idiomas que precisam de mais de uma forma.
* Selecionar o ncc.html de um livro DAISY agora abre o audiolivro completo em vez de apenas seu texto.
* Os nomes de ação do diálogo Personalizar Atalhos do Teclado agora podem ser traduzidos.
* O título do documento agora vem primeiro na barra de título, então livros abertos podem ser diferenciados na barra de tarefas e Alt+Tab.
* O diálogo de atualização agora está traduzido.

## Versão 0.9.0

### Adicionado

#### Geral
* Uma ferramenta CLI, chamada pb, para converter rapidamente qualquer um dos formatos suportados do Paperback para HTML, Markdown ou texto simples.
* Uma opção para recarregar documentos que foram modificados por outros programas no disco.
* Uma opção Visualizar Código-Fonte para abrir o código-fonte de um documento em uma nova aba, útil para editar Markdown, por exemplo.
* O texto do documento agora é paginado, o que significa que você pode carregar livros com dezenas de milhões de palavras em apenas alguns segundos. Favor relatar qualquer comportamento estranho encontrado com isso.

#### Suporte de Plataforma
* Suporte para Windows ARM64!
* Suporte nativo para macOS!
* Um botão de alternância de tela cheia.

#### Diálogo Todos os documentos
* Um botão de localização para localizar livros ausentes que apenas alteraram seu caminho.
* Um filtro de status e uma barra de status, para que você possa filtrar por status do documento e ver quantos documentos são mostrados e selecionados.
* O atalho `Ctrl+Shift+A` para desselecionar todos os documentos.

#### Opções e Legibilidade
* Uma aba de legibilidade, com as seguintes opções:
    * Quebra de palavras (movida de geral);
    * Renderizar tabelas em linha (novo nesta versão, veja abaixo);
    * Fonte;
    * Cor de fundo;
    * Espaçamento entre linhas;
    * Espaçamento entre parágrafos;
    * Espaçamento de letras;
    * Alinhamento de texto.
* Um item de menu de quebra de palavras e atalho subsequente.
* Um botão para determinar como você deseja que as tabelas sejam exibidas e unificou como as tabelas são exibidas em todos os documentos.

#### Navegação
* Suporte para navegação por contêiner.
* Uma opção para mover automaticamente o cursor para o início da linha ao navegar entre linhas, semelhante ao modo de navegação em leitores de tela.
* O atalho de teclado equals para anunciar sua percentagem atual no documento.

#### Marcadores
* Marcadores temporários: você pode ter um por documento, e eles persistem. Use barra para definir um e barra invertida para ir para ele.

#### Contagem de Palavras
* Tempo de leitura estimado na caixa de diálogo Contagem de palavras, bem como a capacidade de definir sua velocidade de leitura para tornar essa métrica realmente útil.
* Se uma seleção estiver ativa quando você abrir a caixa de diálogo Contagem de palavras, o número de palavras selecionadas será exibido.

#### Atalhos do Teclado
* A capacidade de personalizar cada atalho do teclado no app através de um diálogo simples.
* Um atalho do teclado configurável para restaurar Paperback da bandeja do sistema.

#### Idioma
* Holandês, Finlandês e Polonês.

#### Exportar
* Expandido o item de menu Exportar para permitir exportar para HTML e Markdown, além de texto simples.

#### Updater
* Um botão de cancelamento para a caixa de diálogo de atualização em andamento.
* O atualizador agora valida se o arquivo baixado não foi adulterado.

#### Web View
* A webview agora é aberta na sua posição de leitura atual.

#### Livros DAISY
* Suporte para livros DAISY 2.0.
* Suporte para reprodução de áudio DAISY 2.02.

#### Audiolivros
* A capacidade de reproduzir audiolivros, suportando atualmente tanto áudio DAISY (incluindo áudio DAISY + texto) quanto arquivos ZIP de áudio.
* Atalhos de teclado e itens de menu para reproduzir/pausar narração, avançar e retroceder, e ajustar a quantidade de busca.
* Opções para sincronizar o cursor de leitura à reprodução de áudio, definir a quantidade de busca de áudio e escolher se a busca além do final de um capítulo continua para o próximo.

#### Documentos CHM
* Suporte para listas, itens de lista, figuras e imagens.

#### PowerPoint
* PowerPoint documents now support tables.

### Corrigido

#### Geral
* Documentos codificados em codificações CJK legadas, como GBK, Big5 e Shift_JIS, agora serão renderizados corretamente em vez de como um monte de mojibake.
* "Reabrir Última Fechada" tentando reabrir o readme agrupado.
* Sua guia selecionada não recebendo foco adequado após reiniciar o Paperback.
* Manipulação do Paperback de arquivos em unidades de rede do Windows: pressionar mostrar arquivo na pasta agora foca adequadamente o arquivo no armazenamento de rede, e os caminhos não contêm mais caracteres estranhos.
* Arquivos .paperback não serão mais carregados forçadamente na restauração do documento; em vez disso, você será solicitado a confirmar quando um for encontrado.
* Abrir pasta contendo agora foca o arquivo fornecido no explorador.
* Abrir o readme agora respeitará seu idioma selecionado.
* A interface do usuário do Paperback agora será dimensionada corretamente em exibições de alta DPI.
* O menu agora é atualizado corretamente e o foco se move para o controle de texto ao abrir a ajuda no Paperback.
* Mudança para um método muito mais seguro de IPC no Windows.
* O título do documento ativo agora será lido ao alternar entre guias.
* Uso reduzido de memória em documentos grandes reduzindo pela metade o tamanho das tabelas de índice interno por caractere.

#### Diálogo Todos os documentos
* Escape não fechava os diálogos Informação do Documento e Todos os documentos.
* A barra de título não era atualizada após fechar um documento do diálogo todos os documentos.
* Readme.html não será mais adicionado à sua lista de todos os documentos quando aberto via Shift+F1.
* Remover documentos do diálogo recentes agora também fechará sua guia ativa.
* Seu filtro de pesquisa agora é preservado após remover um documento.

#### Navegação
* Navegação de página anunciando texto de linha incorreto em algumas situações.
* Ir para Linha, Ir para Página e Ir para Porcentagem colocando o cursor na posição errada em documentos grandes.
* Localizar e Localizar Próxima não respeitando a janela do documento carregado em documentos grandes.

#### Marcadores
* Marcador e nota sons agora devem reproduzir corretamente apenas quando você navega sobre uma palavra que contém um.

#### Legibilidade
* Aplicar quebra de palavras o leva ao início do seu documento.

#### Visualização da Web
* A caixa de diálogo de visualização da web não era redimensionável e abria com um tamanho inicial muito pequeno.
* As imagens agora devem ser exibidas corretamente na visualização da web incorporada.

#### Updater
* O atualizador agora exibe corretamente o conteúdo das tags de código markdown nas notas de versão.

#### DAISY Books
* Livros DAISY mostrando informações incorretas na barra de status.
* Carregamento de livros DAISY com declarações de codificação falsas.

#### Documentos RTF
* Análise de documentos RTF com caracteres não-latinos.
* Grupos RTF `\pict` para que dados de imagem incorporados não vazem mais no texto do documento.

#### Livros Mobi/AZW3
* Âncoras de Filepos em livros Mobi dividindo tags HTML e colocando lixo no texto do livro.
* Links em livros Mobi legados.
* Análise de AZW3 significativamente melhorada.

#### Documentos do Word
* Documentos do Word com nomes de estilos específicos da localidade não renderizando seus títulos adequadamente.

#### Documentos HTML/XHTML
* Elementos dl, dt e dd não produzindo quebras de linha em documentos XHTML.

#### Documentos PDF
* Paperback agora usa a extração de texto simples como alternativa para PDFs marcados incorretamente.
* Documentos PDF contendo caracteres de controle em seus títulos e/ou marcadores não causarão mais falha no Paperback ao abrir.

## Versão 0.8.5
* Adicionado suporte de página a livros epub.
* Adicionado suporte a documentos criptografados do Microsoft Office. Atualmente há suporte para Word legado, Word moderno e PowerPoint moderno, com o PowerPoint legado planejado para o futuro.
* Adicionado suporte para documentos Microsoft Word legados!
* Adicionado suporte a apresentações legadas do PowerPoint!
* Adicionado suporte para livros mobi e AZW3!
* Adicionado suporte para arquivos PDF marcados!
* Adicionado o atalho ctrl+q para sair do aplicativo.
* Adicionado suporte para livros compactados do Bookshare (tanto DAISY quanto Word)!
* Texto alternativo para imagens incorporadas agora deve ser exibido corretamente.
* Documentos CHM agora oferecem suporte adequado à navegação de links internos.
* Corrigido ir para página estar deslocado por 1.
* Corrigido a tecla escape não funcionando para fechar o diálogo aberto como.
* Corrigido o menu de contexto do leitor não aparecer ao clicar com o botão direito ou pressionar a tecla Applications.
* Corrigido o documento errado às vezes estar em foco ao abrir documentos da linha de comando.
* PDFs somente com imagem são novamente detectados e alertam você de sua existência.
* Agora é possível navegar através de imagens e figuras com g/shift+g e f/shift+f, respectivamente.
* Paperback agora respeitará sua configuração de modo escuro do aplicativo.
* Removido suporte para DAISY XML, pois não é mais necessário.
* Revertido para a navegação nativa de primeira letra Win32 na árvore do sumário.
* O diálogo de erro de carregamento agora mostra mensagens de erro mais detalhadas.
* A webview agora abrirá muito mais rápido e suavemente.

## Versão 0.8.2
* Adicionado suporte de página para documentos RTF!
* Corrigido um bug onde abrir a webview em epubs contendo links externos os ativaria automaticamente.
* Corrigido um bug onde o analisador RTF não colocaria um espaço entre palavras em casos raros.
* Corrigidos parágrafos sendo divididos em múltiplas linhas curtas em alguns documentos PDF.
* Documentos PDF agora têm suporte básico de navegação de links e títulos!
* Abas RTF e alimentações de linha agora são renderizadas exatamente como aparecem no documento.
* Voltou-se à biblioteca pdfium confiável e comprovada para análise de PDFs, tornando a renderização de PDF muito mais confiável novamente.

## Versão 0.8.1
* Adicionado Ctrl+Shift+T para reabrir o último documento fechado.
* O diálogo Todos os documentos agora suporta a seleção de múltiplos documentos para abrir de uma vez.
* Corrigidos alguns bugs do analisador RTF.
* Corrigido o problema de caminhos de arquivo contendo caracteres não ASCII (como š, č, ć, ž em bósnio) ficando corrompidos ao abrir um arquivo por meio de uma segunda instância do Paperback.
* Corrigido o texto de PDF sendo lido na ordem errada e espaçamento incorreto ao redor de palavras em maiúsculas.
* Corrigido o carregamento lento de documentos ao abrir arquivos grandes.
* Corrigida a localização dos botões Sim/Não nos diálogos de confirmação.

## Versão 0.8.0
* Adicionadas traduções para japonês, chinês simplificado e vietnamita!
* Adicionado um atualizador automático que agora substituirá sua versão instalada do Paperback em vez de apenas baixar a nova versão!
* Adicionado feedback sonoro opcional ao atingir um marcador ou uma anotação, obrigado Andre Louis pelos sons!
* Adicionado suporte a documentos RTF!
* Adicionado suporte para documentos DAISY XML.
* Adicionado suporte para arquivos Flat Open Document Text!
* Adicionado suporte para apresentações Flat Open Document!
* Adicionado suporte para separadores com s e shift+s.
* Qualquer movimento superior a 300 caracteres agora adicionará automaticamente ao seu histórico de navegação.
* Corrigido o restauro da janela do Paperback da bandeja do sistema.
* Corrigidos documentos Markdown mostrando texto bruto em vez de HTML renderizado na Web View.
* Corrigidas tabelas não renderizando corretamente em arquivos Markdown.
* PDFs somente de imagem agora o alertarão sobre sua existência quando você tentar carregar um.
* Informações de versão adequadamente incorporadas no executável do Paperback.
* Divisão do diálogo de opções em abas para facilitar o uso e a navegação.
* Mudado para Hayro para análise de PDFs, resultando em mais confiabilidade, velocidade e menos DLLs.
* Reescrito o aplicativo inteiro em Rust. A nova base de código é mais segura, carrega documentos mais rapidamente e é mais fácil de manter e estender.
* O menu de contexto do controle de texto agora incluirá ações específicas do leitor em vez de itens genéricos como recortar e colar.

## Versão 0.7.0
* Adicionado suporte a tabelas para documentos baseados em HTML e XHTML! Navegue entre tabelas usando T e Shift+T, e pressione Enter para visualizar uma em um navegador web.
* Adicionado um recurso básico de renderização web! Pressione Ctrl+Shift+V para abrir a seção atual do seu documento em um renderizador baseado na web, útil para conteúdo como formatação complexa ou exemplos de código.
* Adicionada uma tradução para russo, obrigado Ruslan Gulmagomedov!
* Adicionado um botão Limpar tudo ao diálogo Todos os documentos.
* O verificador de atualizações agora exibe notas de versão quando uma nova versão está disponível.
* Corrigida a restauração da janela a partir da bandeja do sistema.
* Corrigidas as traduções dos botões Sim/Não em diálogos de confirmação.
* Corrigido o carregamento de configurações ao executar como administrador.
* Corrigido o tratamento de comentários em documentos XML e HTML.
* Corrigida a análise de TOC em livros Epub 2.
* Corrigida a navegação para o próximo item com a mesma letra no sumário.
* Corrigido o diálogo localizar não se ocultando adequadamente ao usar os botões próximo/anterior.
* Corrigido o TOC do epub ocasionalmente levando você ao item errado.
* Corrigidos vários problemas de tratamento de espaço em branco em XML, HTML e tags pre.
* Corrigido erro de deslocamento de um em navegação de links.
* Corrigidos alguns livros com espaço em branco à direita em suas linhas.
* Corrigidos vários problemas do analisador.
* Os itens de menu relacionados a marcadores, bem como a lista de elementos, agora estão desabilitados corretamente quando nenhum documento está aberto.
* Melhorado o tratamento de listas em vários formatos de documento.
* Melhorado o fluxo de trabalho de tradução para contribuidores.
* Muitas refatorações internas, movendo a maioria da lógica de negócios da aplicação de C++ para Rust para melhor desempenho e manutenibilidade.

## Versão 0.6.1
* Adicionado suporte a PDF protegido por senha!
* Adicionado um recurso muito básico de ir para a posição anterior/próxima. Se você pressionar enter em um link interno e isso mover seu cursor, essa posição será lembrada e poderá ser navegada com as setas alt+left/right.
* Adicionada uma lista de elementos! Atualmente mostra apenas uma árvore de todos os títulos do seu documento ou uma lista de links, mas há planos para expandi-la no futuro.
* Adicionada uma opção para iniciar o Paperback em modo maximizado por padrão.
* Corrigidos links em alguns documentos Epub que não funcionavam corretamente.
* Corrigida análise de TOCs de Epub contendo caminhos relativos.
* Corrigido alguns documentos epub não mostrando um título ou autor.
* Corrigidos os títulos de alguns capítulos epub não aparecendo corretamente no diálogo TOC.
* Corrigido você não conseguir usar a barra de espaço para ativar os botões OK/cancelar no diálogo TOC.
* Melhorado o tratamento de títulos em documentos Word.
* Você receberá agora feedback falado se a lista de documentos recentes estiver vazia quando tentar abrir o diálogo.

## Versão 0.6.0
* Uma nova opção para mostrar o menu Ir para em uma forma muito mais compacta foi adicionada ao diálogo de opções, marcada por padrão.
* Adicionada uma opção para fazer a navegação por elementos estruturais envolver-se.
* Adicionada uma opção ao menu Ferramentas para abrir a pasta contendo o documento atualmente focado.
* Adicionado um sistema de atualização bastante simples, mas muito eficaz.
* Adicionado um recurso básico de temporizador de sono, acessível com Ctrl+Shift+S.
* Adicionado suporte para análise de ebooks FB2!
* Adicionado suporte para análise de apresentações OpenDocument!
* Adicionado suporte para análise de arquivos OpenDocument Text!
* Marcadores agora podem ser feitos para marcar uma linha inteira, ou para marcar apenas algum texto especificado. Se você não tiver seleção ativa ao colocar um marcador, o comportamento é como na pré-0.6, e marcará toda a linha. No entanto, se você selecionar algum texto, apenas esse texto será incluído no marcador.
* Marcadores agora podem ter notas de texto opcionais anexadas a eles! Navegue entre marcadores contendo notas com N e Shift+N, ou abra o diálogo de marcadores com todos os marcadores, apenas notas ou apenas não-notas selecionados com teclas de atalho específicas.
* Marcadores no diálogo de marcadores não terão mais um prefixo irritante "marcador x".
* Livros Epub contendo conteúdo HTML fingindo ser XML agora serão tratados corretamente.
* Corrigido o carregamento de documentos Markdown grandes.
* Corrigido o pressionamento de espaço na visualização em árvore do índice ativando o botão OK.
* Corrigida a manipulação de espaços em branco no início de tags pre em documentos HTML e XHTML.
* Corrigido o controle de texto não recuperando o foco às vezes ao retornar à janela do Paperback.
* Corrigido o campo de texto no diálogo Ir para percentagem não atualizando o valor do controle deslizante.
* Corrigida a renderização de IDs HTML personalizados em documentos Markdown.
* HTML dentro de blocos de código Markdown agora será renderizado corretamente.
* Se carregar um livro com um parâmetro de linha de comando enquanto uma instância do Paperback existente está em execução, você não receberá mais um erro se o carregamento do seu documento levar mais de 5 segundos.
* Se executar Paperback como administrador, a configuração agora será carregada e salva corretamente.
* Agora é possível excluir um marcador diretamente dentro do diálogo de marcadores.
* Agora é possível importar e exportar seus marcadores e posição de leitura para um documento específico. O arquivo gerado recebe o nome do arquivo com uma extensão .paperback. Se tal arquivo for encontrado no mesmo diretório que um arquivo ao carregá-lo, será carregado automaticamente. Caso contrário, você pode importá-los manualmente usando um item no menu Ferramentas.
* Links dentro de documentos agora são totalmente suportados! Use k e shift+k para mover-se para frente e para trás através deles, e pressione enter para abrir/ativar um.
* Muitas refatorações internas, tornando o aplicativo mais rápido e o binário menor.
* O conteúdo Markdown agora é pré-processado para ser compatível com CommonMark antes de ser renderizado.
* A navegação por listas e seus itens agora é totalmente suportada! Use L e Shift+L para ir por listas em si, e I e Shift+I para percorrer itens de lista.
* A tecla Delete do teclado numérico agora funciona para remover documentos da barra de abas além de delete normal.
* Paperback agora pode opcionalmente minimizar para a bandeja do sistema! Esta opção está desligada por padrão, mas ativá-la fará com que a opção minimizar no menu do sistema coloque Paperback em sua bandeja, podendo ser restaurado clicando no ícone gerado.
* Paperback agora é totalmente traduzível! A lista de idiomas que suporta é atualmente bastante pequena, mas está crescendo constantemente!
* Paperback agora tem um site oficial, em [paperback.dev](https://paperback.dev)!
* Documentos PPTX agora mostrarão um índice básico, contendo todos os slides.
* O caminho completo para o documento aberto agora será mostrado no diálogo Informações do Documento.
* O instalador agora inclui uma opção para visualizar o arquivo readme no seu navegador após a instalação.
* A lista de documentos recentes foi dramaticamente expandida! Em vez de simplesmente mostrar os últimos 10 documentos abertos, agora mostrará um número personalizável, com o resto dos documentos que você já abriu sendo acessível através de um pequeno diálogo.
* Várias pequenas melhorias nos analisadores em geral, incluindo colocar uma linha em branco entre slides em apresentações PPTX, corrigir a manipulação de quebra de linha dentro de parágrafos em documentos do Word e adicionar pontos de marcação aos itens de lista.

## Versão 0.5.0
* Adicionado suporte para documentos Microsoft Word!
* Adicionado suporte para apresentações PowerPoint!
* Corrigidos certos itens de menu não serem desabilitados com nenhum documento aberto.
* Corrigida a orientação do controle deslizante de ir para porcentagem.
* Corrigida a tabela de conteúdos em livros Epub com caminhos de arquivo codificados em URL e/ou IDs de fragmento.
* Corrigido espaço em branco sendo removido dos títulos XHTML de formas estranhas.
* Corrigido o tratamento de espaço em branco dentro de tags pré aninhadas em documentos HTML.
* Documentos HTML e Markdown agora suportam o recurso de tabela de conteúdos! Quando você carrega um documento HTML/Markdown, Paperback construirá sua própria tabela de conteúdos a partir da estrutura dos títulos em seu documento, e a mostrará a você na caixa de diálogo `ctrl+t`.
* Documentos HTML agora terão o título conforme definido na tag de título, se existir. Caso contrário, eles continuarão a usar o nome do arquivo sem a extensão.
* Alternado de UniversalSpeech para usar uma região dinâmica para relatar fala. Isso significa que nenhuma DLL de leitor de tela é mais enviada junto com o programa, e mais leitores de tela serão suportados, como Microsoft Narrator.
* Alternadas bibliotecas zip para permitir abrir uma variedade maior de livros epub.
* A caixa de diálogo que pergunta se você deseja abrir seu documento como texto simples foi completamente reformulada e agora permite abrir seu documento como texto simples, HTML ou Markdown.
* A caixa de diálogo ir para porcentagem agora inclui um campo de texto permitindo inserir manualmente uma porcentagem para pular.
* O analisador HTML agora reconhecerá dd, dt e dl como elementos de lista.
* A tabela de conteúdos em livros Epub será novamente preservada exatamente.
* O espaço não-quebrável unicode agora é considerado ao remover linhas em branco.
* Você não será mais perguntado como deseja abrir um arquivo não reconhecido toda vez que carregá-lo, apenas na primeira vez.

## Versão 0.4.1
* Adicionado um ícone de menu Iniciar opcional ao instalador.
* O sumário agora deve estar mais limpo em alguns casos, por exemplo, se você tiver um item filho e um item pai com o mesmo texto na mesma posição, agora verá apenas o item pai.
* Corrigido o sumário em certos documentos CHM.
* Corrigido o sumário em livros Epub 3 com caminhos absolutos neles.
* Documentos CHM agora devem exibir seu título conforme definido no arquivo de metadados.

## Versão 0.4.0
* Adicionado suporte a arquivos CHM!
* Adicionado suporte a marcadores! Você pode ter quantos marcadores quiser em quantos documentos quiser. Você pode pular para frente e para trás através deles com b e shift+b, definir um com control+shift+b, e abrir um diálogo para pular para um marcador específico com control+b.
* Adicionado um instalador junto com o arquivo zip portátil! O instalador instalará Paperback no diretório Program Files e configurará automaticamente as associações de arquivo para você.
* Arquivos de texto com BOMs agora devem ser decodificados corretamente, e o BOM não será mais exibido no início do texto.
* Adicionadas muito mais informações à barra de status. Agora ela mostrará sua linha atual, caractere e percentagem de leitura.
* Comentários HTML, bem como o conteúdo de tags script e style, não serão mais exibidos na saída de texto.
* Se passar um caminho relativo para Paperback na linha de comando, agora ele será resolvido corretamente.
* O movimento de percentagem agora é tratado por seu próprio diálogo baseado em controle deslizante, acessível com control+shift+g.
* Documentos sem títulos ou autores conhecidos agora sempre terão um padrão.
* A lógica de salvamento de posição agora é muito mais inteligente e deve gravar no disco apenas quando absolutamente necessário.
* O documento que você tinha em foco quando fechou Paperback agora é lembrado entre reinicializações da aplicação.
* A entrada nos diálogos Ir para Linha e Ir para Página agora deve ser sanitizada mais rigorosamente.
* Corrigida a navegação do índice em livros EPUB 3 com caminhos relativos em seus manifestos.

## Versão 0.3.0
* Corrigido o sumário em livros epub com manifestos codificados em URL.
* Corrigida a navegação de títulos em documentos HTML contendo caracteres Unicode multi-byte.
* Corrigido o alto uso de CPU em documentos com títulos longos devido a uma regressão no wxWidgets.
* Corrigido o carregamento de arquivos de texto UTF-8.
* Corrigidos itens aninhados do TOC em livros Epub colocando seu cursor na posição errada.
* Corrigido um travamento ao sair da aplicação em certos casos.
* Adicionada uma caixa de seleção no diálogo de opções para habilitar ou desabilitar a quebra de palavras!
* Agora é possível doar para o desenvolvimento do Paperback, seja através do novo item de doação no menu de ajuda ou através do link patrocinar este projeto na parte inferior da página principal do repositório GitHub.
* Documentos Markdown agora terão sempre um título, e o Paperback agora deve ser capaz de carregar praticamente qualquer arquivo Markdown.
* Documentos PDF agora terão sempre um título, mesmo que os metadados estejam faltando.
* Trocadas as bibliotecas PDF pela usada no Chromium, levando a uma análise de PDF muito mais confiável em geral.
* Agora você pode ter apenas uma instância do Paperback em execução por vez. Executar paperback.exe com um nome de arquivo enquanto ele já está em execução abrirá esse documento na instância já em execução.
* Agora você pode pressionar delete em um documento no controle de abas para fechá-lo.

## Versão 0.2.1
* Adicionado o número total de páginas ao rótulo de página na caixa de diálogo Ir para página.
* Permitir tabulação do conteúdo do documento para sua lista de documentos abertos.
* Corrigido os atalhos de títulos às vezes abrindo documentos recentes se você tivesse o suficiente deles.
* Paperback agora removerá hífens suaves desnecessários da saída de texto.
* Corrigida a navegação de títulos às vezes colocando você no caractere errado.

## Versão 0.2.0
* Suporte adicionado para documentos markdown!
* Suporte adicionado para documentos PDF, incluindo a capacidade de navegar entre páginas!
* Adicionados atalhos de teclado para navegar por títulos em conteúdo HTML, incluindo livros epub e documentos markdown. Esses atalhos foram projetados para funcionar de forma semelhante a um leitor de tela.
* Corrigido o carregamento de epubs com nomes de arquivo codificados por URL em seus manifestos.
* Corrigido o carregamento de livros epub 3 com XHTML incorporado dentro deles.
* Uma mensagem agora é reproduzida se o documento não suportar um índice ou seções, em vez de os itens do menu serem desabilitados.
* Menu de documentos recentes adicionado! Atualmente armazena seus últimos 10 documentos abertos, e pressionar Enter em um deles o abrirá para leitura.
* Reescrita completa do diálogo Localizar, tornando-o muito mais simples de usar, além de adicionar um histórico de suas últimas 25 buscas e suporte a expressões regulares!
* Os documentos abertos anteriormente agora são lembrados entre reinicializações do aplicativo. Isso é configurável através do novo item de opções no menu Ferramentas.
* Adicionado Shift+F1 para abrir o arquivo readme diretamente no Paperback.

## Versão 0.1.0
* Versão inicial.
