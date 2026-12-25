<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,f997a1b8); please review and edit as needed -->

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

### Versão 1.3

#### Adicionado

##### iOS
* Um seletor Ouvir e Ler sob as abas substitui os itens de modo no menu. Ouvir mostra o capítulo e um trecho maior, com um controle deslizante pelo livro, e os controles da barra de leitura parecem botões.
* Ler desenha as imagens de um livro, com suas descrições como legendas.
* Cores próprias do Paperback, uma Página de papel quente e uma escolha de fonte serifada para o texto dos livros. No iPad, as linhas mantêm uma largura confortável.
* Sem nenhum livro aberto, o Paperback diz o que faz, oferece Abrir um livro e oferece Experimentar um livro de exemplo, que abre uma edição ilustrada de Alice no País das Maravilhas.

##### Digitalização
* Salvar digitalização como também salva uma digitalização como imagens JPEG ou um PDF. Estes mantêm apenas as imagens, não o texto reconhecido.
* No Windows, Digitalizar documento funciona com câmeras de documentos, como a PEARL da Freedom Scientific. Cada vez que você pressiona Digitalizar próxima página, uma foto é tirada, e a imagem é clareada para o OCR.

##### Leitura em voz alta
* No Windows, vozes de 32 bits também leem em voz alta. Sintetizadores SAPI 4, como Microsoft Sam, Mary e Mike, TruVoice e IBM ViaVoice, têm um mecanismo próprio na aba Áudio das Configurações depois de instalados, e as vozes SAPI 5 de 32 bits são listadas com as demais em SAPI 5. O nome de cada voz SAPI 5 informa se ela é de 32 ou de 64 bits, e uma caixa de seleção oculta as vozes de 32 bits que também têm uma versão de 64 bits. Se um sintetizador antigo falhar, seu livro continua aberto e a leitura prossegue.

##### Novos formatos
* Arquivos braille japoneses do BES e dos editores que o gravam (`.bes`, `.bet`), retrotraduzidos para kana, com os títulos marcados pelo transcritor.

##### Geral
* No Windows e no macOS, as imagens são desenhadas no texto, sob o parágrafo a que pertencem.
* No macOS, o VoiceOver diz "link" nos links de um documento e os lista em seu rotor Links, e selecionar um link o segue, como `Enter` faz.
* Livros Kindle comprados na Amazon e livros EPUB bloqueados pela Adobe, pela Apple ou pelo Readium LCP informam que são protegidos por DRM, em vez de falhar como se estivessem corrompidos.
* Uma disposição de página que mantém cada linha separada na ordem própria do PDF, sem procurar colunas, para que uma tabela cujas células se estendem por várias linhas mantenha cada célula unida. Está na aba Documentos das Configurações e em Exibição > Layout de página, e a configuração antiga que mantinha as linhas separadas agora é transferida para ela. `pb --layout drawn-lines` faz o mesmo.
* Reabrir com codificação, no menu Exibição, e em Mais opções no Android, define a codificação de caracteres de um documento de texto, HTML, Markdown ou reStructuredText cujas letras aparecem erradas. `pb --encoding` faz o mesmo, e `pb --list-encodings` lista as codificações.

#### Alterado
* Arquivos de texto em uma codificação mais antiga, como Windows-1250 ou Windows-1251, são reconhecidos com mais frequência quando estão no idioma em que o Paperback ou seu sistema está configurado.
* A visualização de leitura tem uma nova aparência padrão: quebra automática de linha, fonte maior, títulos em negrito, margens e um espaço entre parágrafos.
* Depois que você diz Não a uma atualização, o Paperback espera 12 horas antes de perguntar novamente, em vez de perguntar a cada inicialização. Escolha 1 hora, 1 dia ou a próxima inicialização na aba Geral das Configurações. Verificar atualizações continua sempre verificando.
* iOS: Mais opções está agrupado, Documentos recentes está em Abrir livro, Fechar todos está nas abas, e Contagem de palavras saiu do menu. Informação do documento continua mostrando as palavras.
* iOS: a velocidade de fala e o tom em Configurações, e a velocidade da barra de leitura, são cada um um controle ajustável para o VoiceOver, e o controle deslizante de progresso diz apenas sua porcentagem.
* Linux: a instalação faz as mesmas perguntas que o instalador do Windows, o Paperback aparece em Abrir com para todos os formatos que lê, e os gerenciadores de arquivos agora reconhecem arquivos braille, Info, OS/2 e Kindle.

#### Corrigido
* Livros em chinês e japonês contam cada caractere e kana como uma palavra, então suas contagens de palavras e tempos de leitura não ficam mais muito baixos.
* Um zip de partes de audiolivro feito em um Mac não lista mais os arquivos ocultos do Mac como faixas, e abre muito mais rápido.
* iOS: parágrafos longos são lidos até o fim no iOS 27.2, em vez de pular para o próximo parágrafo.
* iOS: a tela de bloqueio mostra quanto você já avançou em um audiolivro e quanto tempo ele dura.
* iOS: os livros reabertos na inicialização aparecem como abertos em Documentos recentes, cada livro é listado uma só vez, e um livro na pasta do próprio Paperback é encontrado novamente após uma reinstalação.
* Linux: o espaçamento entre linhas e entre parágrafos funciona.
* Páginas de PDF lidas por colunas: um sobrescrito, como o 2 em O(n²), permanece em sua linha em vez de ser lido em uma linha própria, e um número de página colocado ao lado da última linha de texto é removido em vez de ser lido no meio de uma frase.

### Versão 1.2

#### Adicionado

##### Digitalização
* Arquivo > Digitalizar documento digitaliza papel de um scanner de mesa ou com alimentador de documentos, um lado ou ambos, por meio do suporte de digitalização do próprio sistema, incluindo scanners de rede. O Paperback anuncia cada etapa em voz alta, lê cada página com OCR conforme ela chega, gira páginas que entraram de cabeça para baixo ou de lado e abre a digitalização como um documento que você pode ler, procurar e exportar.
* Redigitalizar substitui uma página que saiu ruim, páginas em branco podem ser deixadas de fora de digitalizações de dois lados, e Salvar Digitalização Como mantém a digitalização, com seu texto, onde você escolher. Uma digitalização interrompida por uma falha é recuperada até sua última página completa.

##### Leitura em voz alta
* Leia qualquer documento em voz alta, com vozes OneCore ou SAPI 5 no Windows e as vozes próprias do sistema no macOS. `Ctrl+Space` inicia e interrompe a leitura, as teclas de busca pulam parágrafos, e as teclas de velocidade e volume funcionam como fazem para livros de áudio.
* Escolha a voz, taxa, tom e pausa entre parágrafos na aba Áudio das Configurações, teste-as com um botão de amostra e dê a um livro sua própria voz.
* A leitura começa na posição do cursor, começa novamente aonde você o move, e move o cursor para cada palavra conforme é falada.
* Um dicionário de fala, da aba Áudio das Configurações, altera como as palavras são lidas em voz alta: cada regra substitui uma palavra ou um padrão, pode corresponder apenas a palavras inteiras ou ser uma expressão regular, e pode ser ativada e desativada.

##### Braille
* Arquivos Braille Ready (`.brf`) e livros PEF abrem retrotraduzidos para impressão, no código braille que você escolher em Configurações.
* Livros eBraille (`.ebrl`) abrem em impressão quando a contêm e são retrotraduzidos com o código braille que nomeiam.
* Livros braille NLS BARD, do zip ou seu `.bopf`, abrem como um livro de todos os seus volumes, no código braille que seu pacote nomeia.
* Para ler livros braille em um display braille, uma configuração na aba Documentos de Configurações os mantém em braille, como braille Unicode, para que o leitor de tela mostre o braille do transcritor em vez de traduzir a impressão de volta para braille. `pb --keep-braille` faz o mesmo.
* Arquivos Braille escritos em ASCII braille de outro país, como norueguês, dinamarquês, francês, espanhol, eslovaco, tcheco ou húngaro, são reconhecidos.

##### Scribe for Documents
* Converta documentos com o Scribe for Documents da Pneuma Solutions, no Windows e macOS, em Serviços > Scribe > Converter Documento, e comece a ler enquanto as páginas chegam. Uma conversão do documento aberto aparece em sua aba.
* Faça login no Scribe na aba Scribe de Configurações, onde você também pode ver as páginas que sobraram e definir os padrões de conversão da sua conta.
* Serviços > Scribe > Meus Documentos abre suas conversões anteriores novamente ou as move para a lixeira.

##### Novos Formatos
* Documentos XPS e OpenXPS.
* Arquivos RAR e histórias em quadrinhos RAR (`.cbr`).
* Manuais GNU Info, compactados ou divididos, com seus menus, referências cruzadas e índice.
* Arquivos e livros de ajuda OS/2 (`.inf`, `.hlp`), com suas imagens e links.
* Livros PalmDOC.
* Páginas `.shtml` e livros EPUB que não são compactados, abertos por seu `.opf`.
* Um zip de partes MP3 ou M4B abre como um audiolivro.
* Arquivos de ajuda Qt (`.qch`), a documentação que o Qt Assistant e o Qt Creator leem, como a própria Qt e CMake.
* Livros QRead (`.qrd`), as cópias que o QRead salvou de cada livro que abriu, que abrem onde o QRead parou pela primeira vez.

##### Audiolivros
* Ir para Hora (`Ctrl+J`) salta para um horário, como `1:23:45` ou `+5:00`.
* `=` também informa o seu progresso no livro e quanto tempo falta, e `Shift+=` faz o mesmo para o capítulo, também disponível no menu Áudio como Announce Chapter Time.
* Ir para Porcentagem reproduz a partir desse ponto, não do início do capítulo em que ele se encontra.
* Os botões de reprodução, pausa e avanço de um fone de ouvido controlam o livro, e a reprodução muda para um novo dispositivo de saída padrão quando ele é alterado.

##### Geral
* Relatar um Problema, no menu Ajuda, envia um relatório do que deu errado e é oferecido na próxima inicialização após o Paperback fechar inesperadamente.
* `Shift+=` em um livro de texto diz o quão longe você está no capítulo e quantas palavras restam.
* Imagens com uma descrição vazia em livros EPUB e HTML aparecem quando são grandes o suficiente para ser conteúdo, como cartas digitalizadas e figuras.
* Fórmulas dentro de links e células de tabela podem ser navegadas.
* A exportação HTML mantém blocos de citação, figuras, listas de definição, notas laterais, quebras de linha, sobrescritos e subscritos.
* No Windows, leitores de tela dizem "link" nos links de um documento conforme você lê, e clicar em um link o segue, assim como `Enter` faz.
* Uma configuração de disposição de página para PDFs lidos fora de ordem, na guia Documentos de Configurações e para um documento em Visualização > Disposição de Página: por colunas encontra as colunas de onde o texto está em vez de seguir o documento e pode manter cada linha separada. Substitui a configuração que mantinha as linhas separadas. `pb --layout` faz o mesmo.

##### iOS e Android
* Ir para tem um modo de Tempo para audiolivros, com `Cmd+J` em um teclado de iPad, e a tela de reprodução mostra o quanto você avançou e quanto tempo o livro dura.
* Cada livro lembra sua unidade de navegação.
* Fechar tudo, no menu Mais opções, fecha todos os documentos abertos.
* Marcadores e anotações, a partir de um botão na barra superior do leitor: mantenha-o pressionado ou use as ações do leitor de tela para adicionar uma anotação ou abrir a lista de Marcadores. São os mesmos marcadores que o desktop mantém, portanto eles viajam em arquivos `.paperback`, e as teclas de marcador do desktop funcionam com um teclado.
* Tocar no progresso sob a barra de leitura em voz alta muda para o do capítulo: seu nome, percentagem e palavras restantes, ou seus tempos em um audiolivro.
* A configuração de disposição de página para PDFs lidos fora de ordem está em Configurações e no menu Mais opções para um documento PDF ou XPS.
* Android tem um dicionário de fala em Configurações, e ambos os aplicativos agora leem suas regras exatamente como o desktop faz. As regras salvas no iOS são transferidas na primeira vez que ele abre.

##### pb
* pb é duas a quatro vezes mais rápido na maioria dos formatos de texto e converte tantos documentos de uma vez quantos processadores houver, ou quantos `--jobs` indicar.
* `--braille-table` escolhe o código de um livro em braille, `--list-braille-tables` lista os códigos e `--version` diz qual pb é.

#### Alterações
* Configurações é dividido em seis abas, uma para cada tipo de configuração.
* PDFs, grandes referências de CHM e livros MOBI abrem mais rapidamente.
* O instalador do Windows solicita menos: Paperback aparece em Abrir com para todos os formatos que lê, e a instalação oferece apenas torná-lo o aplicativo padrão para livros EPUB e PDFs. O atalho do Menu Iniciar agora está ativado por padrão.
* O instalador do Windows abre no seu idioma de exibição do Windows quando Paperback é traduzido para ele, e pergunta qual idioma usar quando não está.

#### Corrigido

##### Geral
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

##### Documentos
* Páginas que usam uma tabela para seu layout são lidas como texto, portanto Localizar, `Enter` e títulos funcionam nelas.
* Listas de palavras que reiniciam sua numeração numeran o mesmo valor toda vez, a partir de seu valor de reinicialização.
* Linhas de tabela OpenDocument dentro de linhas de cabeçalho e grupos de linhas não são mais descartadas.
* Listas aninhadas em livros DTBook mantêm seus níveis.
* Arquivos MOBI danificados não causam mais falhas.
* Uma página de manual que redireciona para uma que não está instalada indica qual página.
* Arquivos de texto em uma página de código da Europa Central ou outra página de código nacional, e arquivos de texto DOS, abrem com os caracteres corretos em vez de símbolos dentro das palavras.
* Uma entrada de conteúdo cuja âncora cai dentro de sua linha de título, como após uma capitular, chega ao início dessa linha, e seu título é lido conforme escrito.
* A exportação Markdown não escreve mais marcadores de negrito ou itálico vazios.

##### iOS e Android
* iOS: a leitura em voz alta não para mais após o primeiro parágrafo no iOS 27.3.
* iOS: fechar um livro baixado o mantém fechado.
* Android: links, imagens e tabelas não são mais colocados incorretamente após um emoji na mesma linha.
* Remover um documento aberto de Documentos Recentes o fecha, como no Windows.
* iOS: o VoiceOver não oferece mais Remover duas vezes em Documentos Recentes, e Tamanho do Texto e Pausa entre Parágrafos em Configurações são cada um um controle ajustável.

##### Linux
* A compilação do Linux funciona no Ubuntu 24.04 e em outros sistemas com seu glibc, novamente.
* Um arquivo enviado para uma cópia em execução é aberto imediatamente.

### Versão 1.1

#### Adicionado

##### Geral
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

##### Novos Formatos
* Word for Windows 1 e 2, Word for DOS, Word for Mac 4 e 5, e as edições Unicode do Word 6 e 95.
* PowerPoint 95.
* FictionBook compactado (`.fb2.zip`).
* Livros DAISY 3 que são apenas um DTBook em um zip, ou apenas áudio.

##### OCR
* OCR no Linux, através do Tesseract.
* Reconhecer Página Atual (`Ctrl+Shift+R`) lê novamente a página em que você está, mesmo se ela tiver texto.
* `Enter` em uma imagem lê seu texto.
* O texto reconhecido segue o layout da página e é memorizado, portanto um documento digitalizado abre com seu texto.
* OCR em Lote pode refazer páginas que têm texto, lê várias páginas de uma vez e para quando você fecha o documento.

##### Livros de Áudio
* Velocidades até 4x em qualquer lugar, lembradas entre sessões.
* Controles de volume.

##### Documentos PDF
* Um novo mecanismo PDF: mais rápido, usa todos os núcleos da CPU e não requer biblioteca pdfium.
* Títulos encontrados em páginas sem tags e títulos melhores.
* Uma configuração para manter cabeçalhos e rodapés de página repetidos.

##### Outros Documentos
* Word: listas numeradas e com marcadores, notas de rodapé, notas finais, comentários, texto alternativo de imagem, navegação de listas e páginas próprias do Word.
* OpenDocument: notas de rodapé e comentários após o texto.
* Títulos e autores dos metadados do documento em Word, PowerPoint, OpenDocument, RTF, Markdown e reStructuredText.
* Comics: título, escritor, tipos de página e marcadores de ComicInfo.xml.
* FB2: títulos, sumário e linhas de verso separadas.
* Imagens em livros MOBI, KF8 e DAISY compactados podem ser salvas e lidas com OCR.
* Matemática delimitada por cifrão em Markdown.
* Diretivas Sphinx em reStructuredText.
* Imagens sem descrição aparecem como [Image].

##### iOS e Android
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

##### macOS
* Um app universal, nativo em Intel e Apple silicon.
* pb está incluído no app.

##### pb
* Converter por página, uma pasta inteira, uma lista de arquivos (`--files-from`), ou um link.

#### Alterado
* A barra de menus foi reorganizada em oito menus.
* A barra de status diz "Progresso" em vez de "Leitura".
* Os comandos de menu anunciam o que fizeram, em vez de serem abafados enquanto o menu fecha.
* As atualizações fecham Paperback normalmente e o trazem de volta para a frente.
* Arquivos de texto grandes abrem com uma fração da memória, e o limite de 4 GB foi eliminado.
* A conversão de MOBI, Word e HTML, Localizar Tudo e a pesquisa em Todos os documentos são mais rápidas.
* O executável do Windows é 3 MB menor.

#### Corrigido

##### Geral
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

##### Documentos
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

##### macOS
* Navegação de início de linha, ativação de teclado e anúncios de cópia.
* O comando de menu de contexto do VoiceOver abre o próprio menu do Paperback.
* Os atalhos de menu não são mais anunciados sobre o que fazem.

##### iOS e Android
* iOS: o app não é mais encerrado ao restaurar livros grandes.
* iOS: reabre na aba que você estava lendo, fechar uma aba não lê mais o livro anterior, e Documentos Recentes mantêm sua ordem.
* iOS: audiolivros não são mais extraídos novamente a cada inicialização.
* iOS: regras regex de dicionário de fala aceitam `\1`.
* Android: Leitura em voz alta de documentos protegidos por Senha.
* Android: Anterior no topo não relê mais o primeiro parágrafo, e modo de texto não bloqueia mais sua rolagem.
* Android: menor consumo de bateria durante leitura e pausa.

### Versão 1.0

1.0 é o primeiro lançamento em todas as cinco plataformas: Windows, macOS, Linux, iOS e Android, com os aplicativos para iOS e Android na App Store e no Google Play.

#### Adicionado

##### Geral
* Suporte a Linux, como um AppImage ou tar.gz, com integração de desktop para que documentos sejam abertos pelo seu gerenciador de arquivos.
* Marque o início de uma seleção com `Alt+F9`, copie tudo dali até onde você chegou com `Alt+F10`, e volte à marca com `Alt+Shift+F9`, para copiar um longo trecho de texto sem usar shift+setas. Todos os três estão em Ferramentas > Selecionar e copiar.
* O atalho `=` agora anuncia a página bem como a porcentagem, por exemplo, "15%, página 30", e permanece como era para documentos sem números de página.
* A caixa Sobre agora mostra a licença do Paperback e todos os tradutores.
* Uma tradução ucraniana.

##### Novos Formatos
* Arquivos de histórias em quadrinhos (`.cbz`).
* Audiolivros M4B, divididos em seus capítulos.
* Páginas de manual, tanto `man` quanto BSD `mdoc`, compactados ou não.
* Audiolivros MP3, divididos em capítulos quando o arquivo os possui.
* Documentos reStructuredText.
* Arquivos Windows Write (`.wri`).
* Arquivos WinHelp (`.hlp`).
* Documentos Word 6 e Word 95.

##### OCR
* Páginas de PDF digitalizadas agora podem ser reconhecidas com o OCR integrado ao Windows e macOS. Pressione `Enter` em uma página digitalizada para reconhecê-la, ou use OCR em Lote (`Ctrl+Shift+O`) para um intervalo de páginas.

##### Navegação
* Fórmulas MathML em EPUB e HTML são renderizadas como AsciiMath usando MathCAT. Use `M` ou `Shift+M` para navegar por fórmulas, depois `Enter` ou `Space` para abrir o MathML original em Visualização de Fórmula.
* Um botão Localizar Tudo no diálogo Localizar, listando cada linha com uma correspondência para que você possa pular direto para a que deseja.
* Visualizações de Tabelas, Listas e Páginas na lista de elementos (`F7`).
* Ir para linha, Ir para página e Ir para porcentagem agora aceitam `+n` e `-n` para se mover em relação a onde você está.
* Livros EPUB, MOBI e CHM sem títulos próprios agora têm navegação por títulos a partir do índice.
* Livros KF8 (AZW3) agora suportam navegação por seção.
* Páginas EPUB que são apenas uma imagem agora mostram uma linha para ela, para que você possa pousar nelas em vez de pular direto.

##### Audiolivros
* Controles de velocidade de reprodução, de metade da velocidade até três vezes mais rápido. Use `Ctrl+Shift+.` e `Ctrl+Shift+,`, ou o menu Ferramentas.
* Marcadores e anotações em livros apenas de áudio agora lembram a hora exata em que você os definiu.
* Posição seguinte e anterior (`Alt+Left` e `Alt+Right`) agora funcionam em audiolivros.
* O progresso através de um audiolivro agora é medido pela sua gravação, então Ir para Porcentagem e a barra de status correspondem a quanto você realmente percorreu.

##### Documentos Recentes
* Um item Limpar Documentos Recentes no submenu Documentos Recentes.

##### Documentos PDF
* Uma configuração para manter cada linha de um PDF separada, em vez de uni-las em parágrafos.
* Imagens e figuras em PDFs agora são anunciadas.
* PDFs que possuem estrutura de leitura mas não marcam suas imagens agora anunciam essas imagens, em vez de omiti-las do livro completamente.

##### Visualização da Web
* Qualquer documento agora pode ser aberto na visualização web, não apenas EPUB, HTML e Markdown.

##### Legibilidade
* Títulos agora são desenhados em um tamanho que corresponde ao seu nível, e imagens e tabelas são separadas do texto ao redor delas.

##### pb
* `pb --list-formats` lista todos os formatos que pb pode ler.
* pb agora informa qual arquivo não pôde ler e por quê.

#### Corrigido

##### Geral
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

##### Navegação
* `Alt+Left` agora volta para onde você saltou, em vez de ir para uma posição mais antiga.
* Sons de marcador agora tocam apenas quando você se move sobre um marcador, não quando você chega à linha onde ele está.
* Fechar o índice, a lista de elementos e os diálogos Ir para agora leva direto à linha de destino, em vez de fazer você esperar o leitor de tela ler a janela novamente.
* Ir para linha, Ir para página e Ir para porcentagem agora recusam números fora do documento, em vez de ir silenciosamente para outro lugar.
* NVDA não mais corta o aviso quando um documento não tem páginas.
* Pressionar OK no índice sem se mover agora vai para a entrada que já estava selecionada.
* O índice, a lista de elementos e a lista de marcadores não ficam mais lentos nem travam em livros com milhares de entradas.
* Seta para Cima e Seta para Baixo agora lembram sua coluna por documento, em vez de carregar quando você muda de abas.

##### Audiobooks
* A reprodução de áudio agora usa `Control+Space` no macOS, já que `Command+Space` pertence ao Spotlight.

##### Documentos PDF
* Corrigido problema em que PDFs exportados do Apple Pages eram lidos como texto simples, sem os títulos e listas com os quais foram escritos.
* Corrigido problema em que parágrafos e títulos em PDFs se dividiam em cada linha, e palavras se separavam em espaços.
* Corrigido problema em que títulos PDF numerados se uniam em um único título.
* Corrigido problema em que PDFs cuja árvore de estrutura não levava a nenhum texto abriam vazios.
* Linhas definidas em uma fonte monoespacial, como código, não são mais unidas em parágrafos.
* Cabeçalhos e rodapés de página não são mais lidos em cada página de PDFs não marcados.
* PDFs que marcam seus cabeçalhos e rodapés de página como texto ordinário não repetem mais o título e o número da página entre dois parágrafos em cada página.
* PDFs agora exibem seu título real, em vez do nome do arquivo.

##### Livros MOBI/AZW3
* Livros MOBI grandes não ficam mais sem memória e não são mais cortados após 20 MB.
* Livros MOBI e AZW3 agora abrem muito mais rápido.
* Corrigido problema de livros MOBI perderem sua lista de capítulos.
* Corrigido texto distorcido onde livros MOBI passam de um registro para o próximo.

##### Visualização da Web
* A visualização da web não carrega mais o livro inteiro de uma vez.
* A visualização da web agora mostra documentos inteiros quando o leitor os mostra inteiros, em vez de apenas uma fatia deles.

##### Outros Formatos
* Livros FictionBook (.fb2) escritos em windows-1251, que é a maioria deles, agora abrem em vez de falharem completamente na leitura.
* Livros FictionBook que usam um namespace ou uma entidade HTML que nunca declararam agora abrem, em vez de serem recusados como corrompidos.
* Livros em codificações legadas agora abrem muito mais rápido.
* Corrigido alguns arquivos de texto chinês abrindo como texto distorcido.
* Arquivos OpenDocument protegidos por Senha agora solicitam sua senha, em vez de serem relatados como corrompidos.
* Arquivos PowerPoint legados protegidos por Senha agora abrem, e slides PowerPoint legados não perdem mais seu texto.
* Arquivos de texto simples salvos com uma extensão `.rtf` agora abrem como texto, em vez de falharem com um erro.
* Palavras de controle RTF não aparecem mais como texto.

#### iOS e Android

Os aplicativos iOS e Android abrem todos os formatos que o desktop abre e incluem:

* Leitura em voz alta, com sua escolha de voz, velocidade e tom; um controle de velocidade de fala direto na barra de leitura; e uma pausa opcional entre parágrafos.
* Reprodução de audiolivros DAISY, M4B e MP3, que continua em segundo plano e a partir da tela de bloqueio.
* Navegação por títulos, páginas, links, tabelas, listas e mais a partir da barra de leitura, além do índice e de Localizar.
* Um temporizador de sono, contagem de palavras e exportação de documentos, além de um dicionário de fala no iOS. No iOS, a exportação ocorre através da folha de compartilhamento, para que um livro possa ir para outro aplicativo ou para Arquivos, em outro formato ou exatamente como está.
* Opções de tamanho de texto, espaçamento e texto de alto contraste.
* Atalhos de teclado que correspondem ao desktop.

### Versão 0.9.2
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

### Versão 0.9.1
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

### Versão 0.9.0

#### Adicionado

##### Geral
* Uma ferramenta CLI, chamada pb, para converter rapidamente qualquer um dos formatos suportados do Paperback para HTML, Markdown ou texto simples.
* Uma opção para recarregar documentos que foram modificados por outros programas no disco.
* Uma opção Visualizar Código-Fonte para abrir o código-fonte de um documento em uma nova aba, útil para editar Markdown, por exemplo.
* O texto do documento agora é paginado, o que significa que você pode carregar livros com dezenas de milhões de palavras em apenas alguns segundos. Favor relatar qualquer comportamento estranho encontrado com isso.

##### Suporte de Plataforma
* Suporte para Windows ARM64!
* Suporte nativo para macOS!
* Um botão de alternância de tela cheia.

##### Diálogo Todos os documentos
* Um botão de localização para localizar livros ausentes que apenas alteraram seu caminho.
* Um filtro de status e uma barra de status, para que você possa filtrar por status do documento e ver quantos documentos são mostrados e selecionados.
* O atalho `Ctrl+Shift+A` para desselecionar todos os documentos.

##### Opções e Legibilidade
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

##### Navegação
* Suporte para navegação por contêiner.
* Uma opção para mover automaticamente o cursor para o início da linha ao navegar entre linhas, semelhante ao modo de navegação em leitores de tela.
* O atalho de teclado equals para anunciar sua percentagem atual no documento.

##### Marcadores
* Marcadores temporários: você pode ter um por documento, e eles persistem. Use barra para definir um e barra invertida para ir para ele.

##### Contagem de Palavras
* Tempo de leitura estimado na caixa de diálogo Contagem de palavras, bem como a capacidade de definir sua velocidade de leitura para tornar essa métrica realmente útil.
* Se uma seleção estiver ativa quando você abrir a caixa de diálogo Contagem de palavras, o número de palavras selecionadas será exibido.

##### Atalhos do Teclado
* A capacidade de personalizar cada atalho do teclado no app através de um diálogo simples.
* Um atalho do teclado configurável para restaurar Paperback da bandeja do sistema.

##### Idioma
* Holandês, Finlandês e Polonês.

##### Exportar
* Expandido o item de menu Exportar para permitir exportar para HTML e Markdown, além de texto simples.

##### Updater
* Um botão de cancelamento para a caixa de diálogo de atualização em andamento.
* O atualizador agora valida se o arquivo baixado não foi adulterado.

##### Web View
* A webview agora é aberta na sua posição de leitura atual.

##### Livros DAISY
* Suporte para livros DAISY 2.0.
* Suporte para reprodução de áudio DAISY 2.02.

##### Audiolivros
* A capacidade de reproduzir audiolivros, suportando atualmente tanto áudio DAISY (incluindo áudio DAISY + texto) quanto arquivos ZIP de áudio.
* Atalhos de teclado e itens de menu para reproduzir/pausar narração, avançar e retroceder, e ajustar a quantidade de busca.
* Opções para sincronizar o cursor de leitura à reprodução de áudio, definir a quantidade de busca de áudio e escolher se a busca além do final de um capítulo continua para o próximo.

##### Documentos CHM
* Suporte para listas, itens de lista, figuras e imagens.

##### PowerPoint
* PowerPoint documents now support tables.

#### Corrigido

##### Geral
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

##### Diálogo Todos os documentos
* Escape não fechava os diálogos Informação do Documento e Todos os documentos.
* A barra de título não era atualizada após fechar um documento do diálogo todos os documentos.
* Readme.html não será mais adicionado à sua lista de todos os documentos quando aberto via Shift+F1.
* Remover documentos do diálogo recentes agora também fechará sua guia ativa.
* Seu filtro de pesquisa agora é preservado após remover um documento.

##### Navegação
* Navegação de página anunciando texto de linha incorreto em algumas situações.
* Ir para Linha, Ir para Página e Ir para Porcentagem colocando o cursor na posição errada em documentos grandes.
* Localizar e Localizar Próxima não respeitando a janela do documento carregado em documentos grandes.

##### Marcadores
* Marcador e nota sons agora devem reproduzir corretamente apenas quando você navega sobre uma palavra que contém um.

##### Legibilidade
* Aplicar quebra de palavras o leva ao início do seu documento.

##### Visualização da Web
* A caixa de diálogo de visualização da web não era redimensionável e abria com um tamanho inicial muito pequeno.
* As imagens agora devem ser exibidas corretamente na visualização da web incorporada.

##### Updater
* O atualizador agora exibe corretamente o conteúdo das tags de código markdown nas notas de versão.

##### DAISY Books
* Livros DAISY mostrando informações incorretas na barra de status.
* Carregamento de livros DAISY com declarações de codificação falsas.

##### Documentos RTF
* Análise de documentos RTF com caracteres não-latinos.
* Grupos RTF `\pict` para que dados de imagem incorporados não vazem mais no texto do documento.

##### Livros Mobi/AZW3
* Âncoras de Filepos em livros Mobi dividindo tags HTML e colocando lixo no texto do livro.
* Links em livros Mobi legados.
* Análise de AZW3 significativamente melhorada.

##### Documentos do Word
* Documentos do Word com nomes de estilos específicos da localidade não renderizando seus títulos adequadamente.

##### Documentos HTML/XHTML
* Elementos dl, dt e dd não produzindo quebras de linha em documentos XHTML.

##### Documentos PDF
* Paperback agora usa a extração de texto simples como alternativa para PDFs marcados incorretamente.
* Documentos PDF contendo caracteres de controle em seus títulos e/ou marcadores não causarão mais falha no Paperback ao abrir.

### Versão 0.8.5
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

### Versão 0.8.2
* Adicionado suporte de página para documentos RTF!
* Corrigido um bug onde abrir a webview em epubs contendo links externos os ativaria automaticamente.
* Corrigido um bug onde o analisador RTF não colocaria um espaço entre palavras em casos raros.
* Corrigidos parágrafos sendo divididos em múltiplas linhas curtas em alguns documentos PDF.
* Documentos PDF agora têm suporte básico de navegação de links e títulos!
* Abas RTF e alimentações de linha agora são renderizadas exatamente como aparecem no documento.
* Voltou-se à biblioteca pdfium confiável e comprovada para análise de PDFs, tornando a renderização de PDF muito mais confiável novamente.

### Versão 0.8.1
* Adicionado Ctrl+Shift+T para reabrir o último documento fechado.
* O diálogo Todos os documentos agora suporta a seleção de múltiplos documentos para abrir de uma vez.
* Corrigidos alguns bugs do analisador RTF.
* Corrigido o problema de caminhos de arquivo contendo caracteres não ASCII (como š, č, ć, ž em bósnio) ficando corrompidos ao abrir um arquivo por meio de uma segunda instância do Paperback.
* Corrigido o texto de PDF sendo lido na ordem errada e espaçamento incorreto ao redor de palavras em maiúsculas.
* Corrigido o carregamento lento de documentos ao abrir arquivos grandes.
* Corrigida a localização dos botões Sim/Não nos diálogos de confirmação.

### Versão 0.8.0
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

### Versão 0.7.0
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

### Versão 0.6.1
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

### Versão 0.6.0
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

### Versão 0.5.0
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

### Versão 0.4.1
* Adicionado um ícone de menu Iniciar opcional ao instalador.
* O sumário agora deve estar mais limpo em alguns casos, por exemplo, se você tiver um item filho e um item pai com o mesmo texto na mesma posição, agora verá apenas o item pai.
* Corrigido o sumário em certos documentos CHM.
* Corrigido o sumário em livros Epub 3 com caminhos absolutos neles.
* Documentos CHM agora devem exibir seu título conforme definido no arquivo de metadados.

### Versão 0.4.0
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

### Versão 0.3.0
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

### Versão 0.2.1
* Adicionado o número total de páginas ao rótulo de página na caixa de diálogo Ir para página.
* Permitir tabulação do conteúdo do documento para sua lista de documentos abertos.
* Corrigido os atalhos de títulos às vezes abrindo documentos recentes se você tivesse o suficiente deles.
* Paperback agora removerá hífens suaves desnecessários da saída de texto.
* Corrigida a navegação de títulos às vezes colocando você no caractere errado.

### Versão 0.2.0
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

### Versão 0.1.0
* Versão inicial.
