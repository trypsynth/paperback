<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback - versão 1.3

## Introdução

Paperback é um leitor de e-books, documentos e audiolivros. EPUBs, PDFs, arquivos do Word e outros formatos abrem lado a lado em abas, e você navega, pesquisa e adiciona marcadores em todos com os mesmos comandos. Ele também pode ler qualquer um deles em voz alta.

O Paperback funciona totalmente com leitores de tela, mas não é só para leitores cegos: você pode escolher a fonte, o tamanho, as cores e o espaçamento que preferir.

## Requisitos do Sistema

O Paperback funciona no Windows 10 e posterior, no macOS 15 e posterior e na maioria dos sistemas Linux. No iPhone e no iPad, ele exige o iOS 17 ou posterior, e no Android, o Android 7 ou posterior. Os aplicativos para celular estão na App Store e no Google Play.

## Recursos

* Não precisa de nada mais instalado para começar a ler.
* Livros grandes abrem em instantes, mesmo em um computador antigo.
* Mantém abertos em abas quantos documentos você quiser.
* Salva sua posição exata de leitura em cada documento que você abre.
* Opcionalmente lembra quais documentos você tinha abertos quando fechou o programa e os restaura no próximo lançamento.
* Inclui funcionalidade de navegação semelhante à encontrada no modo de navegação da web de muitos leitores de tela para navegar rápida e facilmente pelos documentos.
* Inclui um robusto diálogo de busca, com recursos como histórico e suporte a expressões regulares.
* Pode ser executado totalmente de forma portátil ou instalado com associações de arquivo configuradas automaticamente.
* Abre mais de vinte formatos, listados em Tipos de arquivo atualmente suportados.
* Organiza o livro para uma leitura confortável pela visão: imagens no lugar, espaço ao redor dos títulos, uma página opcional na cor de papel e, em Configurações > Aparência, linhas limitadas a mais ou menos quantos caracteres você escolher, que um leitor de tela também lê linha por linha.
* Lê qualquer documento em voz alta com a voz que você escolher, na velocidade que preferir, mais rápida ou mais lenta.
* Reproduz audiolivros, com velocidade ajustável e marcadores que lembram o tempo exato.
* Lê páginas de PDF digitalizadas com OCR integrado no Windows e macOS, ou com Tesseract no Linux.
* Digitaliza documentos em papel de um scanner de mesa plana ou alimentador automático, dizendo cada passo em voz alta, e os lê com OCR.
* Favoritos e anotações, para que você possa marcar seu lugar e voltar a ele.
* Todo atalho de teclado pode ser alterado.
* Abre documentos diretamente de links http e https, e os baixa novamente quando você os reabre ou pressiona `F5`, mantendo sua posição de leitura e favoritos. Ao restaurar os documentos que você tinha abertos, baixa novamente os dos links que tinham 2 MB ou menos.
* Vem com `pb`, uma ferramenta de linha de comando que converte qualquer documento suportado para HTML, Markdown ou texto simples. Aceita tantos documentos quanto você fornecer, expande `*.pdf` e similares por conta própria para que o mesmo comando funcione no Windows, e pode escrever um arquivo por documento em uma pasta, convertendo vários de uma vez (`--jobs` define quantos). Também pode ler uma lista de documentos de um arquivo ou de stdin com `--files-from`, e converter documentos diretamente de links http e https.
* Converte documentos com Scribe for Documents, o serviço de acessibilidade da Pneuma Solutions, no Windows e macOS, e lê o resultado conforme chega.

## Compatibilidade com Leitor de Tela

Paperback funciona bem com todos os leitores de tela principais. Existem, porém, dois problemas conhecidos para usuários do JAWS.

### JAWS e Displays Braille

Se você usar JAWS com um display Braille, pode descobrir que parágrafos longos são truncados ao navegar para frente com as teclas de navegação do seu display. O comando de leitura do parágrafo atual também é afetado. Este é um bug no tratamento de JAWS do controle de texto RICHEDIT50W, não algo no próprio Paperback, e um que levou um bom tempo para uma correção ser encontrada, dada a falta de entusiasmo da Vispero em responder a problemas com software de código aberto.

A solução alternativa, eventualmente encontrada através do grupo de discussão de JAWS após meses de espera, é editar `paperback.jcf` e definir "Braille Presentation and Panning" como "Always use DOM if available". Você também vai querer habilitar "Pan Text by Paragraph", senão seu display permanecerá no parágrafo ativo em vez de avançar. Com ambas as configurações em lugar, a navegação deve funcionar corretamente.

### JAWS e as mensagens do Paperback

O Paperback apresenta mensagens como "Sem página." ou "Este documento não tem áudio." como notificações de acessibilidade, o que permite que um leitor de tela as fale sobre qualquer outra coisa que esteja dizendo. O JAWS só age sobre essas notificações quando "Enable accessible notification events" (Ativar eventos de notificação acessível) está ativado para a aplicação, e em algumas máquinas não está.

Se o JAWS não disser nada quando você pressionar uma tecla que deveria informar algo, abra Configurações Centro com o Paperback em primeiro plano (`Insert+6`), procure por "notification" (notificação), e marque "Enable accessible notification events" (Ativar eventos de notificação acessível). Isso escreve a configuração em `paperback.jcf`, portanto se aplica apenas ao Paperback.

## Tipos de arquivo suportados atualmente

Paperback suporta os seguintes formatos e extensões:

* Arquivos de áudio (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`), divididos em capítulos quando um arquivo FLAC, Ogg ou Opus os tem
* Livros braille BARD da Biblioteca Nacional de Serviços, lidos como um livro de todos os seus volumes, traduzidos de volta com o código braille nomeado em seu pacote (o `.zip` que o BARD baixa, ou seu `.bopf` uma vez descompactado)
* Arquivos Pronto em Braille e livros em Formato Embossador Portátil, traduzidos de volta para impressão com a tabela braille que você escolher (`.brf`, e `.brl` do Duxbury e do MicroBraille, `.pef`). Um livro em inglês é lido no código em que está, EBAE ou UEB, mesmo quando sua tabela é a outra, já que o arquivo não diz qual é. Exibição > Código braille define o código de um livro manualmente.
* Arquivos braille japonês do BES e dos editores que o escrevem, traduzidos de volta para kana com o tradutor de braille japonês do [MOMO](https://github.com/ji6czd/momo) (`.bes`, `.bet`). Os kanji não podem ser recuperados, já que transcrever um texto em braille mantém apenas a sua leitura. As linhas que o transcritor marcou como títulos também são títulos no Paperback e formam o índice.
* Arquivos de livros em quadrinhos (`.cbz`, `.cbr`)
* Arquivos de ajuda CHM (`.chm`)
* Livros DAISY (`.opf`, `.zip`)
* Livros eBraille, lidos em impressão quando a incluem, e caso contrário traduzidos de volta com o código braille que nomeiam (`.ebrl`, ou o `.opf` de um que não está compactado)
* Livros EPUB (`.epub`, ou o `.opf` de um que não está compactado)
* Ebooks FB2 (`.fb2`)
* Manuais GNU Info (`.info`, compactados ou não, e manuais divididos abertos de qualquer uma de suas partes)
* Documentos HTML (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Livros Kurzweil 1000, com seus marcadores como índice, seus links e suas notas de texto (`.kes`)
* Páginas de manual, tanto `man` quanto `mdoc` BSD (`.1` a `.9`, `.man`, `.roff`, e as formas compactadas de cada)
* Documentos Markdown (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Documentos Microsoft Word (`.docx`, `.docm`, `.doc`)
* Audiolivros M4B (`.m4b`)
* Livros MOBI/Kindle (`.mobi`, `.azw`, `.azw3`)
* Audiolivros MP3 (`.mp3`)
* Apresentações OpenDocument (`.odp`, `.fodp`)
* Arquivos de texto OpenDocument (`.odt`, `.fodt`)
* Arquivos e livros de ajuda OS/2, com suas imagens (`.inf`, `.hlp`)
* Documentos PDF (`.pdf`)
* Arquivos de ajuda Qt, a documentação que Qt Assistant e Qt Creator leem, como a própria documentação do Qt e do CMake (`.qch`)
* Livros QRead, as cópias que o QRead salvou de cada livro que abriu (`.qrd`)
* Apresentações PowerPoint (`.pptx`, `.pptm`, `.ppt`)
* Arquivos RAR de livros, que se abrem como um zip, com uma lista para escolher quando um contém vários (`.rar`)
* Documentos reStructuredText (`.rst`, `.rest`)
* Documentos RTF (`.rtf`)
* Documentos Windows Write (`.wri`)
* Arquivos WinHelp (`.hlp`)
* Documentos XPS e OpenXPS (`.xps`, `.oxps`)
* Arquivos de texto simples e logs (`.txt`, `.log`)

## Digitalizando documentos

Arquivo > Digitalizar documento digitaliza papel com seu scanner e o abre como um documento que você pode ler, procurar e exportar. O Paperback usa o suporte de digitalização do seu sistema: Windows Image Acquisition no Windows, Image Capture no macOS e SANE no Linux. Scanners de rede que funcionam com o aplicativo de digitalização do seu sistema também funcionam aqui, sem drivers extras. Nenhuma janela de scanner aparece: o Paperback fala cada etapa em vez disso.

### Escolhendo um scanner

Na primeira vez, Paperback procura por scanners, o que pode levar alguns segundos, e os lista. Depois disso, ele usa o scanner que você usou por último, então uma digitalização é um item de menu e um pressionamento de Enter. Para usar um scanner diferente, escolha Localizar Outros Scanners no diálogo Digitalizar Documento.

No diálogo Digitalizar Documento você escolhe:

* Fonte: Plataforma (o vidro), Alimentador de documentos, um lado, ou Alimentador de documentos, ambos os lados. Apenas as fontes que seu scanner tem são listadas.
* Cor: Escala de cinza, o padrão, ou Cor. OCR lê tanto escala de cinza quanto cor, e páginas em escala de cinza têm um terço do tamanho.
* Resolução: 300 DPI por padrão, que é o que OCR funciona melhor. Nem todo scanner oferece todas as resoluções; se o seu não oferece, Paperback informa.
* Pular páginas em branco, para o alimentador de documentos. Está desativada a menos que você a ative. Veja abaixo.

Paperback lembra dessas configurações para cada scanner separadamente.

### Digitalizando da plataforma

Coloque uma página com a face para baixo no vidro e escolha Digitalizar. O Paperback a digitaliza, lê com OCR, abre o documento e informa o número da página e quantas palavras encontrou, por exemplo "Página 1: 245 palavras." Para idiomas escritos sem espaços entre palavras, como chinês, japonês ou tailandês, ele conta caracteres em vez disso. Em seguida, coloque a próxima página no vidro e pressione Enter para digitalizá-la, ou pressione Escape para terminar. Quando terminar, você será levado ao documento, na primeira página.

### Digitalização pela alimentação de documentos

Carregue as páginas e escolha Digitalizar. O Paperback digitaliza todas elas, anuncia a primeira página conforme seu texto é lido e depois diz quantas páginas tem até o momento a cada poucos segundos, para que a fala não fique atrás do alimentador. Cada página é mantida; uma que não tem nada nela é anotada como parecendo vazia, já que pode estar com o lado errado para cima. Quando o alimentador está vazio, ele informa quantas páginas digitalizou, seguido de qualquer coisa que tenha notado sobre páginas específicas (giradas, vazias, não alinhadas). Para digitalizar mais páginas no mesmo documento, carregue-as e pressione Enter; pressione Escape para finalizar. Se você pressionar Escape enquanto o alimentador ainda está digitalizando, o Paperback pergunta antes de interrompê-lo.

Alimentação de documentos, ambos os lados, digitaliza a frente e o verso de cada folha e mantém ambos.

Se você marcar Ignorar páginas em branco, o Paperback deixa de fora as páginas ou lados vazios, para que uma pilha impressa em um lado saia apenas com suas páginas impressas e, com ambos os lados, de qualquer forma que você a tenha carregado. Uma página conta como vazia se não tiver tinta nela, ou se sua única tinta for a que transparece do outro lado do papel fino. Uma página com tinta que o OCR não consegue ler, como uma foto, escrita à mão, uma tabela de figuras ou um idioma para o qual o OCR não está configurado, é mantida e anotada como não tendo texto encontrado. A opção está desativada por padrão, já que uma página com apenas uma assinatura fraca ainda pode parecer vazia. Com ela ativada, no final o Paperback resume, por exemplo, "5 folhas, 7 páginas, 3 lados vazios ignorados." Se várias páginas seguidas tiverem tinta mas nenhum texto legível, o Paperback menciona que o idioma do OCR pode não corresponder ao documento.

O documento abre após a primeira página ter sido lida, e as páginas posteriores aparecem nele conforme são lidas, para que você possa ver o que está lá enquanto o resto é digitalizado. Enquanto a janela Digitalizando está aberta, o documento se atualiza a cada segundo mais ou menos; depois que você a fecha, as páginas ainda sendo lidas são adicionadas assim que estiverem todas prontas, para que o texto sob seu cursor não mude enquanto você lê, e o Paperback informa a contagem final de páginas. Até esse ponto você não pode salvar ou fechar a digitalização, e sair pergunta primeiro, já que as últimas páginas seriam perdidas.

Se uma página não pode ser salva, por exemplo porque o disco está cheio, o Paperback para a digitalização e avisa; as páginas antes dela estão seguras.

### Quando uma página precisa de atenção

Paperback informa a você, em palavras simples, quando algo sobre uma página parece errado:

* Uma página de cabeça para baixo ou de lado é virada para a posição correta automaticamente, e Paperback avisa brevemente, por exemplo "Página 3 estava de cabeça para baixo; corrigida." Você não precisa fazer nada.
* Uma página vazia geralmente é aquela colocada com o lado errado para cima. Na mesa plana, o Paperback para e pergunta: vire a página e escolha Digitalizar novamente, ou escolha Ignorar para deixá-la de fora. Do alimentador de documentos, uma página vazia é mantida e anunciada como parecendo vazia, a menos que Ignorar páginas em branco esteja ativada; nesse caso, ela é deixada de fora e contada.
* Muito pouco texto, ou texto que toca na borda da digitalização, pode significar que a página não está alinhada. Paperback avisa mas não para: na Plataforma, um botão Redigitalizar aparece ao lado de Digitalizar Próxima Página. Alinhe a página e escolha Redigitalizar para digitalizá-la novamente em seu lugar, ou apenas pressione Enter para ir para a próxima página. Do alimentador de documentos ele informa qual página era.

### Salvando o que você digitalizou

Uma nova digitalização é um trabalho em progresso, mantida na pasta `scans` da pasta de configurações do Paperback até que você a salve. Para mantê-la, escolha Arquivo > Salvar Digitalização Como e escolha para onde ela vai. Ela é salva como um arquivo de livro em quadrinhos (`.cbz`) das imagens das páginas, que Paperback e outros leitores de livros em quadrinhos abrem. O texto que Paperback leu é armazenado dentro do arquivo, ao lado de cada página, portanto, reabrir, mesmo em outro computador, não executa OCR novamente; outros leitores de livros em quadrinhos simplesmente o ignoram. Depois de salvar, a cópia salva é a que fica aberta no Paperback.

Para enviar ou imprimir uma digitalização, escolha outro tipo de arquivo em Salvar digitalização como:

* Imagens JPEG (`.jpg`) salva cada página como uma imagem. Uma página é salva com o nome que você der, e várias recebem o número depois dele, como `Receipt 1.jpg` e `Receipt 2.jpg`.
* Documentos PDF (`.pdf`) mantém todas as páginas juntas em um único arquivo, cada uma em seu tamanho no papel.

Ambos guardam apenas imagens das páginas, não o texto que o Paperback leu, então a digitalização continua aberta e ainda conta como não salva. Se você salvar um deles quando for perguntado sobre fechar uma digitalização não salva, o Paperback fecha a digitalização e a exclui assim que o arquivo for salvo.

Quando você fecha uma digitalização que não salvou, Paperback pergunta se deseja salvá-la primeiro. Se você escolher Não Salvar, a digitalização é deletada.

Paperback nunca deleta uma digitalização que você não escolheu deletar. Uma digitalização ainda aberta quando você sai reaparece da próxima vez se Paperback estiver configurado para reabrir seus documentos. Caso contrário, ou se não foi reaberta, Paperback informa no início quantas digitalizações não salvas encontrou da última vez e oferece abri-las: escolha Abrir, Excluir (que solicita confirmação) ou Guardar para Depois para ser perguntado novamente na próxima vez. Se Paperback fechou inesperadamente enquanto adicionava uma página, a digitalização é reparada no próximo início: cada página que estava completa é mantida, e Paperback informa isso.

Para salvar apenas o texto, use Arquivo > Exportar para Texto Simples ou Exportar para Markdown. Para ler uma página novamente, use Reconhecer Página Atual (`Ctrl+Shift+R`).

No Linux, a digitalização precisa de SANE: instale `sane-utils` e `sane-airscan` para scanners de rede, do seu gerenciador de pacotes. Se SANE não estiver instalado, Paperback dirá isso.

## Atalhos do Teclado

Paperback foi projetado para uso com teclado em primeiro lugar. Aqui estão os atalhos atuais.

Os atalhos abaixo são para Windows. Onde o macOS difere, o equivalente é indicado entre parênteses — principalmente porque Ctrl+G, Ctrl+W e Alt+Left/Right já são utilizados por outras convenções do sistema ou do aplicativo nessa plataforma.

Os atalhos de pontuação são nomeados de acordo com as teclas de um teclado dos EUA. Em outro layout, pressione a tecla no mesmo lugar, qualquer que seja o seu rótulo: em um teclado húngaro, a tecla rotulada `é` funciona como `;` e a rotulada `á` como `'`, então `Ctrl+'` significa Ctrl e a tecla `á`. No Windows e no macOS, os menus mostram as teclas que seu próprio layout usa, e no Windows Personalizar atalhos de teclado também.

### Menu Arquivo

* `Ctrl+O`: Abrir um documento.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Abrir um documento de um link da web.
* Digitalizar Documento e Salvar Digitalização Como não possuem atalhos próprios; você pode atribuir um em Personalizar Atalhos do Teclado.
* `Ctrl+F4` (macOS: `Cmd+W`): Fechar o documento atual.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Fechar todos os documentos abertos.
* `Ctrl+Shift+T`: Reabrir o último documento fechado.
* `Ctrl+R`: Mostrar o diálogo "Todos os documentos" (de Documentos Recentes).
* `Ctrl+Shift+C`: Abrir pasta contendo.
* `Ctrl+Shift+E`: Exportar dados do documento (`.paperback`).
* `Ctrl+Alt+E`: Exportar Marcadores e notas como um arquivo de texto legível ou HTML.
* `Ctrl+Shift+I`: Importar dados do documento (`.paperback`).
* `Ctrl+E`: Exportar o documento atual em texto simples.
* `Ctrl+Q`: Sair (Windows apenas; no macOS isso fica no menu do app).

### Menu Editar

* `Ctrl+F`: Mostrar o diálogo Localizar.
* `F3` (macOS: `Cmd+G`): Localizar próximo.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Localizar anterior.
* `Alt+F9` (macOS: `Cmd+F9`): Marcar o início de uma seleção, para que tudo daqui até onde você chegar possa ser copiado de uma vez.
* `Alt+F10` (macOS: `Cmd+F10`): Copiar tudo do início marcado da seleção até a posição atual.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Voltar para o início marcado da seleção, deixando a marca no lugar.
* `F6`: Expandir a seleção incrementalmente por palavra, frase, linha, parágrafo, página e documento inteiro. No macOS e no Linux, a etapa de linha é ignorada, pois selecionaria o mesmo texto que a etapa de parágrafo.
* `Shift+F6`: Reduzir a seleção incremental em um nível, restaurando os limites da seleção anterior.
* `Ctrl+F6` (macOS: `Cmd+F6`): Ler o texto selecionado no momento (anunciando apenas o que está selecionado, como "Página selecionada.", "2 páginas selecionadas." ou "Documento selecionado.", quando a seleção são páginas inteiras ou o documento inteiro).

### Menu Visualização

* `F5`: Relê o documento atual do disco ou o baixa novamente se foi aberto de um link. Funciona quer a opção "Recarregar automaticamente documentos modificados" esteja ativada ou não em Configurações.
* `Ctrl+Alt+W`: Alterna quebra de linha.
* `F11` (macOS: `Control+Cmd+F`, ou seja, Control+Command+F): Alternar para tela cheia.
* `Ctrl+Shift+V`: Abre o conteúdo atual na Visualização Web.
* `Ctrl+U`: Exibe a fonte do documento em uma nova aba.

Se as letras de um documento de texto simples, HTML, Markdown ou reStructuredText aparecerem erradas, escolha a codificação de caracteres em que ele foi escrito em Exibição > Reabrir com codificação. O Paperback lê o documento novamente nessa codificação e a memoriza para esse documento. Detectar automaticamente volta a deixar o Paperback descobrir sozinho.

### Menu Ir

* `Ctrl+T`: Mostrar índice.
* `F7`: Mostrar lista de elementos.
* `Ctrl+G` (macOS: `Cmd+L`): Ir para a linha.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Ir para porcento.
* `Ctrl+P`: Ir para página (quando suportado pelo documento atual).
* `=`: Anuncia sua porcentagem de leitura atual e página, por exemplo, "15%, página 30". A página é omitida para documentos que não possuem números de página. Em um audiolivro, quanto você já ouviu e quanto tempo ele tem aparecem depois, por exemplo, "15%, 1:02:03 de 10:30:00".
* `Alt+Left` (macOS: `Cmd+[`): Voltar no histórico de navegação.
* `Alt+Right` (macOS: `Cmd+]`): Avançar no histórico de navegação.
* `[`: Seção anterior.
* `]`: Próxima seção.
* `Shift+H`: Título anterior.
* `H`: Próximo título.
* `Shift+1` até `Shift+6`: Título anterior no nível 1-6.
* `1` até `6`: Próximo título no nível 1-6.
* `Shift+P`: Página anterior.
* `P`: Próxima página.
* `Shift+K`: Link anterior.
* `K`: Próximo link.
* `Shift+G`: Imagem anterior.
* `G`: Próxima imagem.
* `Shift+F`: Figura anterior.
* `F`: Próxima figura.
* `Shift+T`: Tabela anterior.
* `T`: Próxima tabela.
* `Shift+M`: Fórmula anterior.
* `M`: Próxima fórmula.
* `Shift+S`: Separador anterior.
* `S`: Próximo separador.
* `Shift+L`: Lista anterior.
* `L`: Próxima lista.
* `Shift+I`: Item de lista anterior.
* `I`: Próximo item de lista.
* `Shift+,`: Ir para o início do contêiner atual (lista ou tabela).
* `,`: Ir além do fim do contêiner atual (lista ou tabela).

### Marcadores

* `Ctrl+Shift+B`: Alternar marcador na seleção/cursor atual.
* `Ctrl+Shift+N`: Adicionar ou editar nota de marcador na seleção/cursor atual.
* `Shift+B`: Marcador anterior.
* `B`: Próximo marcador.
* `Shift+N`: Nota anterior.
* `N`: Próxima nota.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, ou seja, a tecla Control física em vez de Cmd): Visualizar texto da nota na posição atual.
* `Ctrl+B`: Ir para todos os marcadores e notas.
* `Ctrl+Alt+B`: Ir para marcadores apenas.
* `Ctrl+Alt+M`: Ir para notas apenas.
* `/`: Definir seu marcador temporário.
* `\`: Ir para seu marcador temporário.

### Menu Áudio

* `Ctrl+Space` (macOS: `Control+Space`, ou seja, a tecla Control física, já que Cmd+Space abre o Spotlight): Reproduzir/pausar narração de áudio.
* `Ctrl+J`: Ir para um tempo na gravação. Digite-o como `1:23:45`, `23:45` ou `45` segundos, ou coloque `+` ou `-` na frente para se mover a partir de onde você está, por exemplo `+5:00`. O diálogo mostra o quanto você já ouviu e quanto tempo o livro tem.
* `Shift+=`: Diga o quanto você já ouviu deste capítulo e quanto falta, por exemplo "Capítulo 3, 4:10 de 12:00, 7:50 restantes". Em um livro sem áudio gravado, a porcentagem do capítulo e as palavras restantes nele, por exemplo "Capítulo 3, 42%, 1850 palavras restantes".
* `'`: Avançar a narração de áudio.
* `;`: Retroceder a narração de áudio.
* `Shift+'`: Aumentar a quantidade de busca de áudio.
* `Shift+;`: Diminuir a quantidade de busca de áudio.
* `Ctrl+Shift+.`: Acelerar a narração de áudio.
* `Ctrl+Shift+,`: Desacelerar a narração de áudio.
* `Ctrl+'`: Aumentar o volume da narração de áudio.
* `Ctrl+;`: Diminuir o volume da narração de áudio.

### Menu Ferramentas

* `Ctrl+W` (macOS: `Control+W`, ou seja, a tecla Control física em vez de Cmd): Mostrar contagem de palavras do documento atual.
* `Ctrl+I`: Mostrar informações do documento.
* `Ctrl+Shift+O`: Reconhecer um intervalo de páginas de PDF digitalizadas com OCR.
* `Ctrl+Shift+R`: Reconhecer a página PDF ou do livro em quadrinhos em que o cursor está com OCR, substituindo qualquer texto que já possua.
* `Ctrl+Shift+S`: Alternar temporizador de descanso.
* `Ctrl+,`: Abrir Configurações (macOS: no menu do app).

### Menu Ajuda

* `Ctrl+F1`: Mostrar diálogo Sobre.
* `F1`: Visualizar ajuda no seu navegador padrão.
* `Shift+F1`: Visualizar ajuda no Paperback.
* `Ctrl+Shift+U`: Verificar Atualizações.
* `Ctrl+D`: Abrir a página de doação no seu navegador padrão.

### Atalhos adicionais de exibição de documento

* `Delete` / `Numpad Delete` no controle de abas: Fechar a aba do documento selecionado.
* `Ctrl+1` até `Ctrl+9` (macOS: `Cmd+1` até `Cmd+9`) no texto do documento ou no controle de abas: Ir para os nove primeiros documentos abertos, na ordem em que foram abertos.
* `Ctrl+Tab` e `Ctrl+Shift+Tab`: Ir para o próximo ou documento aberto anterior, envolvendo em qualquer extremidade.
* `Enter` ou `Space` no texto do documento: Seguir um link ou abrir uma exibição de tabela ou fórmula no cursor.
* `Enter` em uma página PDF digitalizada: Reconhecer a página com OCR.
* `Enter` em uma imagem que não é um link: Mostrar o texto reconhecido na imagem, em uma exibição que `Escape` fecha. A imagem em si é deixada intacta, e o texto do documento não é alterado.
* `Shift+F10` ou a tecla Menu/Aplicativo no texto do documento: Abrir o menu de contexto. Em uma imagem em um PDF, EPUB, HTML, Markdown, CHM, FB2 ou livro de quadrinhos, também oferece salvar a imagem em um arquivo e, no Windows e no macOS, ler o texto nela, que é como ler uma imagem que também é um link.

## Atualizações

O Paperback verifica atualizações ao iniciar, a menos que você desative essa opção na aba Geral das Configurações. Se você recusar uma atualização, ele espera 12 horas antes de perguntar novamente ao iniciar. Na mesma aba, você pode alterar esse intervalo para 1 hora ou 1 dia, ou fazer com que ele pergunte na próxima vez que for iniciado. Verificar atualizações, no menu Ajuda, sempre verifica imediatamente.

## Scribe para Documentos

Scribe para Documentos é o serviço online da Pneuma Solutions para tornar documentos acessíveis: ele lê páginas digitalizadas e descreve imagens. No Windows e macOS, o Paperback pode enviar um documento a ele e ler o que volta. Você precisa de uma conta Scribe, e cada conversão usa uma de suas páginas Scribe para cada página do documento.

* **Conectando:** na aba Scribe de Configurações, Conectar abre seu navegador. Conecte-se lá e depois volte ao Paperback. A aba então mostra sua conta e quantas páginas você tem restantes, e Gerenciar Conta abre sua conta no site da Scribe. O Paperback mantém a conexão no Credential Manager no Windows e no Keychain no macOS, e Sair a esquece.
* **Padrões de conversão:** a aba Scribe também define os padrões de sua conta para novas conversões: o idioma e dialeto, a voz, seu gênero e velocidade de fala, e a tabela braille e células por linha. O site e os aplicativos da Scribe compartilham esses padrões. Eles são salvos quando você escolhe OK.
* **Serviços > Scribe > Converter documento** converte o documento aberto ou outro que você escolha. Antes de começar, o Paperback informa quantas páginas usará e quantas você tem restantes. Se você não tiver o suficiente, o Scribe converte uma prévia gratuita das primeiras páginas. A conversão é preenchida conforme o Scribe envia as páginas, para que você possa começar a ler antes de terminar. Para um PDF, a barra de status mostra quanto já foi convertido. Uma conversão do documento aberto aparece na aba daquele documento.
* **Serviços > Scribe > Meus documentos** lista os documentos em sua conta Scribe, para abrir um novamente, salvá-lo em um arquivo ou movê-lo para a lixeira. "Salvar como" salva um livro EPUB, um documento Word, um PDF, uma página web, um arquivo braille, um audiolivro DAISY, um áudio MP3 ou um livro MOBI, e depois oferece para abri-lo. Criar o arquivo pode levar um tempo. Se você cancelar, o Scribe continua, e escolher "Salvar como" novamente retoma de onde parou. O Scribe exclui um documento na lixeira permanentemente após 7 dias.

O Paperback não mantém cópia de uma conversão: ela permanece em sua conta Scribe. Para manter sua posição e seus marcadores em uma conversão, salve-a como arquivo e leia esse arquivo.

## iOS e Android

Os aplicativos iOS e Android usam o mesmo mecanismo de leitura do desktop, então abrem os mesmos formatos e memorizam seu lugar da mesma forma. Foram desenvolvidos para serem usados com VoiceOver no iOS e TalkBack no Android.

### Abrindo documentos

* Use o botão Livro Aberto, ou abra um documento do aplicativo Arquivos ou de outro aplicativo e escolha Paperback.
* Sem nenhum documento aberto, Try a Sample Book abre o livro ilustrado *Alice's Adventures in Wonderland* que acompanha o aplicativo. No iOS, ele é salvo na pasta do Paperback no aplicativo Arquivos, então você pode excluí-lo de lá.
* No Android, você pode ativar o navegador de arquivos do aplicativo em Configurações. É necessária a permissão de Acesso a Todos os Arquivos e abre arquivos grandes diretamente em vez de copiá-los primeiro.
* Toque e mantenha pressionado o botão Abrir livro, ou use suas ações de leitor de tela, para importar ou exportar dados de um documento (`.paperback`), os mesmos arquivos que o aplicativo para desktop usa. No iOS, elas também abrem Documentos recentes, e no Android também abrem um documento a partir de um link da web.

### Leitura e audição

Cada aplicativo tem duas formas de ler um documento. No modo de texto, você lê o texto com seu leitor de tela. No modo de leitura em voz alta, o Paperback lê o texto para você com a voz que você escolhe em Configurações, e continua funcionando em segundo plano e na tela de bloqueio. A chave Ouvir e Ler abaixo das abas alterna entre eles.

Audiolivros, como DAISY, M4B e livros MP3, reproduzem sua própria gravação.

No modo de leitura em voz alta, o capítulo em que você está é nomeado no topo da tela, e um controle deslizante Progresso do livro mostra o quanto você avançou no livro. Deslize para cima ou para baixo nele, ou arraste-o, para se mover pelo livro de porcentagem em porcentagem, ou pela gravação em um audiolivro. No Android, Mostrar progresso do capítulo abaixo do controle deslizante mostra o quanto você avançou no capítulo e quantas palavras dele ainda faltam, por exemplo, "Chapter 3, 42%, 1,850 words left" (Capítulo 3, 42%, 1.850 palavras restantes). Em um audiolivro, mostra o tempo, por exemplo, "Chapter 3, 4:10 of 12:00, 7:50 left" (Capítulo 3, 4:10 de 12:00, 7:50 restante). Toque novamente para ocultá-lo.

### A barra de leitura

A barra na parte inferior da tela tem, da esquerda para a direita:

* A unidade de navegação, como parágrafo, título, página ou link. Deslize para cima ou para baixo nela para alterá-la.
* Botões Anterior, Jogar e Próximo. Anterior e Próximo se movem pela unidade de navegação.
* A velocidade da fala. Deslize para cima ou para baixo nela para alterar a velocidade com que o Paperback lê.

Você também pode deslizar para cima ou para baixo no botão Jogar para se mover pela unidade de navegação, sem precisar alcançar os botões Anterior e Próximo. Se isso é tudo que você usa, a configuração Ocultar botões Anterior e Próximo os remove do caminho do seu leitor de tela. A configuração Deslizar para cima avança escolhe em qual direção um deslizamento vai.

### Marcadores e anotações

O botão de marcador no topo da tela marca seu lugar. Toque nele para marcar o parágrafo em que você está e toque novamente para remover o marcador. Seu leitor de tela diz Selected quando o parágrafo já tem um. Remover um marcador que tem uma nota pede confirmação primeiro.

* No modo de leitura em voz alta, o marcador vai no início do parágrafo sendo lido, então voltar a ele lê esse parágrafo novamente do começo. No modo de texto, vai no parágrafo em que você está.
* Em um audiolivro sem texto, como um livro MP3, o marcador mantém o tempo exato, assim como faz no desktop.
* Pressione longamente o botão de marcador ou use suas ações de leitor de tela para adicionar ou editar uma nota, ou para abrir a lista de Marcadores. Enquanto você escreve uma nota, a leitura pausa e recomeça quando você fecha a nota.
* No modo de leitura em voz alta, a nota de um parágrafo aparece abaixo dele. Toque na nota para editá-la.
* No modo de texto, cada parágrafo tem ações de leitor de tela para adicionar ou remover um marcador e para adicionar ou editar uma nota. No iOS, um parágrafo marcado diz Bookmark, ou sua nota, após seu texto, e o rotor de Marcadores se move entre eles.
* **Marcadores** no menu Mais opções lista cada marcador e nota, com Tudo, Marcadores e Notas para filtrá-los. Abre no que está mais próximo de onde você está. Escolha um para ir até ele. Deslize em um marcador no iOS ou pressione longamente no Android, ou use as ações de leitor de tela, para editar sua nota ou deletá-la.
* Depois que um documento tem marcadores, Marcador se junta às unidades de navegação na barra de leitura, então anterior e próximo se movem entre eles.

Marcadores e anotações são os mesmos que o desktop usa, então eles viajam entre eles no arquivo `.paperback` de um documento.

### Mais opções

O menu Mais opções é onde tudo mais fica, agrupado em Navegar e Este livro. Alguns itens funcionam um pouco diferente em cada aplicativo.

* **Leitura em voz alta (Android, em Ler):** inicia e pausa a leitura em voz alta sem sair de Ler.
* **Índice:** os capítulos do livro, aberto no que você está lendo. Escolha um para ir direto a ele. Entradas com capítulos sob elas podem ser expandidas e recolhidas com as ações do leitor de tela.
* **Marcadores:** seus marcadores e anotações neste documento, descritos acima.
* **Elements:** uma lista de títulos ou links do documento. Alterne entre os dois com o seletor Type no iOS, ou as abas no Android, e escolha um para ir a ele.
* **Localizar:** digite o que procurar, ou escolha uma pesquisa anterior do Histórico de pesquisas, e escolha se quer corresponder maiúsculas e minúsculas, corresponder apenas palavras inteiras ou usar uma expressão regular. Localizar Anterior e Localizar Próxima pulam para uma correspondência e dizem onde ela chegou, e Localizar fica aberto para você continuar. No modo de leitura em voz alta, Localizar também aparece como uma unidade de navegação na barra de leitura, para que você possa avançar pelas correspondências de lá também. **Stop reading after search matches** em Configurações em Síntese de Fala está ativada por padrão e para após ler o parágrafo contendo uma correspondência. Desative para continuar lendo a partir da correspondência enquanto os controles anterior e próximo da barra de leitura ainda navegam por Localizar.
* **Ir para:** pule para uma linha, uma página ou uma porcentagem através do documento. Escolha qual com o seletor Mode.
* **Documentos recentes** (no iOS, no toque longo do botão Abrir livro; sem nenhum documento aberto, os últimos também ficam na tela principal)**:** todos os documentos que você abriu, cada um marcado como aberto no momento, fechado ou arquivo ausente. Cada um tem duas ações de leitor de tela: Remover o tira da lista, e Localizar permite encontrar um documento cujo arquivo foi movido. Limpar documentos recentes esvazia a lista sem excluir nenhum documento.
* **Fechar todos** (no iOS, um toque longo ou ação de leitor de tela em qualquer aba, com mais de um documento aberto)**:** fecha todos os documentos abertos.
* **Reabrir com codificação** (Android, em documentos de texto simples, HTML, Markdown e reStructuredText)**:** lê o documento novamente na codificação de caracteres que você escolher, para um documento cujas letras aparecem erradas, e a memoriza para esse documento.
* **Informações do Documento:** o título, o autor, o nome do arquivo, quanto você avançou no documento e as contagens de palavras, linhas e caracteres. Para um audiolivro, também mostra quantos arquivos ele tem e, quando o Paperback consegue saber, quanto tempo eles executam no total e em média.
* **Exportar:** salva o documento como texto simples, HTML ou Markdown.
* **Temporizador de Dormir:** para a leitura após 5, 10, 15, 30, 45 ou 60 minutos, ou um tempo seu. Abra-o novamente enquanto está em execução para ver quanto tempo falta, ou para cancelá-lo.
* **Ajuda:** abre este readme.
* **Configurações:**
    * **Síntese de Fala:** a voz, a velocidade da fala e o tom, um botão Reproduzir Amostra para ouvi-los, e a pausa entre parágrafos. Android também deixa você escolher o mecanismo de fala. No iOS, é também onde está o dicionário de fala: regras que mudam como as palavras são faladas, para todas as vozes ou apenas algumas.
* **Legibilidade:** tamanho do texto, espaçamento entre linhas, espaçamento entre parágrafos, alinhamento, texto de alto contraste, uma fonte com serifa e uma Página de papel quente, ativada por padrão. O iOS também tem aparência clara e escura. Os dois aplicativos desenham as imagens de um livro em Ler, onde seu leitor de tela ainda lê suas descrições.
    * **Comportamento:** se reabre seus documentos quando o app inicia, de qual forma um deslizar no botão de reprodução se move, e se oculta os botões anterior e próximo. Android também tem o navegador de arquivos no app aqui.

### Teclados e headsets

Com um teclado, os atalhos do desktop para abrir livros, documentos recentes, Localizar, Ir para, índice, contagem de palavras (no Android), informação do documento, exportar e o temporizador de desligamento funcionam, usando `Cmd` em lugar de `Ctrl` no iOS. O mesmo vale para as teclas de letra única para mover por título, página, link e o resto, e `Space` reproduz e pausa. As teclas de marcador também correspondem às do desktop: `B` e `Shift+B` movem para o próximo marcador e o anterior, `N` e `Shift+N` para a próxima nota e a anterior, `Ctrl+Shift+B` adiciona ou remove um marcador, `Ctrl+Shift+N` adiciona ou edita uma nota, e `Ctrl+B` abre a lista de Marcadores. No iOS, as teclas de letra única só chegam ao Paperback enquanto a Navegação Rápida de letra única do VoiceOver está desativada.

No Android, um botão do headset reproduz e pausa com um pressionamento, avança com dois e volta com três.

## Idiomas compatíveis

Paperback é traduzido para muitos idiomas diferentes, com mais sendo adicionados o tempo todo. Uma lista completa segue abaixo.

Para saber como contribuir, leia nosso [Guia de Tradução](translating.md).

* Bósnio
* Checo
* Holandês
* Finlandês
* Francês
* Alemão
* Húngaro
* Japonês
* Polonês
* Português (Brasil)
* Russo
* Chinês Simplificado
* Sérvio
* Espanhol
* Ucraniano
* Vietnamita

## Créditos

### Desenvolvimento
* Quin Gillespie: desenvolvedor principal e fundador do projeto.
* Aryan Choudhary: contribuidor principal.

### Doações
As seguintes pessoas fizeram doações de algum valor para o desenvolvimento do Paperback. Se você fizer uma doação, seu nome não será adicionado automaticamente aqui, eu apenas adiciono pessoas que desejam tornar sua doação pública.

Anotação: Considero um patrocinador público do GitHub motivo suficiente para inclusão automática nesta lista.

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

## Registro de Mudanças

O [registro de mudanças](https://paperback.dev/changelog-pt_br.html) lista as novidades de cada versão.
