<!-- machine-translated from doc/readme.md (source-hash: d86cceecefa7505d; sections: dac496c9,e2725f20,105e592c,0866bac8,7e568c6e,022141e0,b7f93f8c,899c0816,b17aa0a9,0136544f,2671102b,7e5b8f6f,6c77e381,cc45f088,9e2ee66c,19306b0d,173d3ab6,2d4a0ff2,8de6fa85,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback - versão 1.3

## Introdução

O Paperback abre e-books, documentos e audiolivros, em mais de trinta formatos. Cada um ganha sua própria aba, e você navega, pesquisa e adiciona marcadores em todos com os mesmos comandos. O Paperback também pode ler em voz alta para você e digitalizar papel, transformando-o em texto. Funciona totalmente com leitores de tela e, se você lê pela visão, pode alterar a fonte, as cores e o espaçamento.

Eu o criei porque precisava de um aplicativo diferente para cada coisa que lia. Na faculdade, meus professores enviavam arquivos de PowerPoint e Word, meus PDFs abriam em um navegador e meus próprios livros eram, em sua maioria, EPUBs, que exigiam ainda outro aplicativo. Sou cego, então isso também significava aprender um conjunto diferente de comandos a cada vez. Em um verão, sentei para mexer em algo melhor durante alguns dias, e isso acabou se tornando o leitor que eu queria. Se um livro não abrir direito nele, [envie-o para mim](https://paperback.dev/support) e eu vou corrigir.

## Primeiros passos

### Instalando o Paperback

Baixe o Paperback em [paperback.dev/downloads](https://paperback.dev/downloads). Ele é gratuito no Windows 10 e posterior, no macOS 15 e posterior e na maioria dos sistemas Linux.

* No Windows, execute o instalador. Ele pergunta se o Paperback deve ser seu aplicativo padrão para livros EPUB e PDFs. Se o Windows avisar que não reconhece o aplicativo, escolha "Mais informações" e depois "Executar assim mesmo".
* No macOS, abra o `.dmg` e arraste o Paperback para a pasta Aplicativos.
* No Linux, baixe o AppImage, torne-o executável e execute-o. Na primeira vez, ele faz as mesmas perguntas do instalador do Windows.

Também há uma versão portátil, que você pode manter em uma unidade USB. Descompacte o `.zip` no Windows, ou o `.tar.gz` no Linux, e execute o Paperback a partir dessa pasta. Suas configurações, posições de leitura e marcadores ficam todos guardados nela. Não a coloque em Program Files, porque o Paperback não consegue salvar nada lá.

### Abrindo seu primeiro livro

Pressione `Ctrl+O`, escolha um arquivo e comece a ler com as teclas de seta ou com o comando de leitura contínua do seu leitor de tela. No Mac, use `Cmd` onde este guia diz `Ctrl`, a menos que diga o contrário.

O Paperback sempre lembra onde você parou e reabre o que estava aberto na próxima vez que você o iniciar. Se preferir que ele inicie vazio, desative "Restaurar documentos abertos anteriormente ao iniciar" na aba Geral das Configurações.

Você pode ter quantos documentos quiser abertos, cada um em sua própria aba. `Ctrl+Tab` alterna entre eles, e `Ctrl+R` lista todos os documentos que você já abriu.

### Dez teclas para aprender primeiro

Muitos dos atalhos do Paperback são letras simples, como as que seu leitor de tela usa em páginas web. Estas dez teclas levam você pela maior parte dos livros, e as demais estão listadas em [Atalhos de teclado](#keyboard-shortcuts):

* `Ctrl+T` abre o índice.
* `H` vai para o próximo título.
* `]` vai para a próxima seção, que na maioria dos e-books é o próximo capítulo.
* `K` vai para o próximo link, e `Enter` o segue.
* `Alt+Left` (`Cmd+[` no macOS) volta para onde você estava antes de seguir um link ou saltar para outro ponto.
* `Ctrl+F` localiza texto, e `F3` (`Cmd+G` no macOS) o localiza novamente.
* `=` informa quanto do livro você já leu.
* `Ctrl+Shift+B` define um marcador.
* `Ctrl+Space` (`Control+Space` no macOS) lê o livro em voz alta, ou o reproduz se for um audiolivro.
* `Ctrl+F4` (`Cmd+W` no macOS) fecha o livro.

Adicione `Shift` a uma letra para ir no sentido oposto. Para seções, é `[`.

Se você ouvir algo como "Sem índice.", o livro não tem nenhum. Muitos não têm.

Você pode alterar todos os atalhos do Paperback em Personalizar atalhos de teclado, na aba Geral das Configurações.

## Navegando pelo documento

### Movendo por letra

Estas letras vão para o próximo elemento do seu tipo e, com `Shift`, para o anterior:

* `H` para títulos, ou `1` a `6` para títulos desse nível.
* `K` para links.
* `P` para páginas.
* `L` para listas, e `I` para itens de uma lista.
* `T` para tabelas.
* `G` para imagens, e `F` para figuras.
* `M` para fórmulas.
* `S` para separadores.

`]` e `[` vão para a próxima seção e a seção anterior. Em uma lista ou tabela, `,` leva você para depois do fim dela, e `Shift+,` para o início.

O Paperback para no último elemento de cada tipo. Se você quiser que ele recomece do topo do documento, ative "Navegação circular" na aba Leitura das Configurações.

### Links, tabelas e fórmulas

`Enter` segue um link e abre uma tabela ou fórmula em uma janela própria, onde os comandos de tabela e de matemática do seu leitor de tela funcionam. Links da web abrem no navegador.

`Alt+Left` (`Cmd+[` no macOS) volta depois de seguir um link, e `Alt+Right` (`Cmd+]` no macOS) avança novamente.

### O índice e a lista de elementos

`Ctrl+T` abre o índice, no capítulo em que você está. Documentos HTML e Markdown não têm um, então o Paperback cria um a partir dos títulos.

`F7` lista todos os títulos, links, páginas, tabelas ou listas do documento. Escolha qual em Exibição. Esta é a maneira mais rápida de encontrar um link quando você só se lembra do que ele dizia.

### Ir para uma página, linha ou porcentagem

* `Ctrl+P` vai para uma página.
* `Ctrl+G` (`Cmd+L` no macOS) vai para uma linha.
* `Ctrl+Shift+G` (`Cmd+Shift+L` no macOS) vai para uma porcentagem.

Os números de página vêm do documento, então muitos e-books não têm nenhum.

### Localizar

`Ctrl+F` abre Localizar, e `F3` e `Shift+F3` (`Cmd+G` e `Cmd+Shift+G` no macOS) vão para a correspondência seguinte e a anterior sem abri-lo novamente. Pressione a seta para baixo na caixa de pesquisa para ver suas pesquisas anteriores.

Localizar tudo lista todas as linhas que têm uma correspondência. Escolha uma e pressione `Enter` para ir até ela.

Você pode diferenciar maiúsculas e minúsculas, procurar palavras inteiras ou usar uma expressão regular. O Paperback seleciona o que encontra. Se preferir que ele apenas mova o cursor até lá, desative "Realçar texto localizado" na aba Leitura das Configurações.

### Selecionar e copiar

Todas as teclas de seleção habituais funcionam, e `F6` seleciona mais a cada vez que você a pressiona: a palavra, depois a frase, a linha, o parágrafo, a página e o documento inteiro. `Shift+F6` volta um passo, e `Ctrl+F6` lê o que está selecionado.

Para uma passagem longa, pressione `Alt+F9` (`Cmd+F9` no macOS) onde ela começa, vá até onde termina e pressione `Alt+F10` (`Cmd+F10` no macOS) para copiar tudo o que estiver no meio.

## Marcadores e notas

### Definindo um marcador

Pressione `Ctrl+Shift+B` para marcar o ponto em que você está. Se você selecionar um trecho de texto antes, o marcador cobre apenas esse trecho. Em um audiolivro sem texto, ele guarda o tempo exato.

Para remover um marcador, pressione `B` ou `Shift+B` até chegar a ele e, em seguida, pressione `Ctrl+Shift+B` novamente. Se ele estiver em um texto selecionado, exclua-o da lista de marcadores.

### Adicionar uma nota

`Ctrl+Shift+N` define um marcador com uma nota anexada. Se já houver um marcador na posição atual, adiciona uma nota a ele ou permite editar a nota existente. `Ctrl+Shift+W` (`Control+Shift+W` no macOS) abre a nota em uma janela própria, o que é útil para notas longas.

### Voltando a eles

`B` e `Shift+B` percorrem seus marcadores, e `N` e `Shift+N` percorrem os que têm notas. O Paperback lê a nota primeiro e depois a linha em que ela está.

`Ctrl+B` lista todos eles, começando pelo mais próximo de você. Pressione `Enter` para ir até um deles, ou `Delete` para excluí-lo. Você também pode editar notas por aqui. `Ctrl+Alt+B` abre a mesma lista apenas com marcadores simples, e `Ctrl+Alt+M`, apenas com notas.

Um som é reproduzido quando você passa para um marcador, e outro diferente para uma nota. No Windows, ele também pode ser reproduzido sempre que houver um marcador em qualquer lugar da palavra, da linha ou do parágrafo para o qual você se moveu. Altere isso, ou desative os sons, em "Sons de marcadores e notas" na aba Áudio das Configurações.

### Marcadores temporários

Às vezes você só quer ir conferir algo sem perder o lugar onde estava, e um marcador de verdade parece exagero. Pressione `/` para definir um marcador temporário, vá até onde quiser e depois pressione `\` para voltar direto. Você tem um por documento, e ele continua lá depois que você reinicia o Paperback.

### Exportando e importando

`Ctrl+Shift+E` salva seus marcadores, notas e posição de leitura em um arquivo `.paperback`, e `Ctrl+Shift+I` importa um. Os aplicativos para celular usam os mesmos arquivos. Se houver um ao lado de um livro, com o mesmo nome, o Paperback oferece importá-lo ao abrir o livro. A importação substitui os marcadores que você já tem nesse livro.

`Ctrl+Alt+E` salva seus marcadores e notas como um arquivo de texto ou HTML para você ler ou enviar a alguém.

## Ouvindo

O Paperback pode ler qualquer documento em voz alta e também reproduz audiolivros. `Ctrl+Space` (`Control+Space` no macOS) inicia e interrompe ambos.

### Leitura em voz alta

Pressione `Ctrl+Space`, e o Paperback começa a ler a partir do cursor. Isso funciona no Windows e no macOS, mas ainda não no Linux.

O cursor acompanha a leitura e, se você o mover, a leitura continua a partir dali. Você pode pressionar `H` ou usar Localizar no meio de uma frase e simplesmente continuar ouvindo.

* `'` avança para o próximo parágrafo, e `;` volta um.
* `Ctrl+Shift+.` lê mais rápido, e `Ctrl+Shift+,` lê mais devagar.
* `Ctrl+'` aumenta o volume, e `Ctrl+;` diminui o volume.

No Windows, os botões de reproduzir, pausar e pular em um headset ou teclado também funcionam. A leitura é interrompida quando você muda para outro documento.

### Escolhendo uma voz

As vozes ficam no grupo Leitura em voz alta, na aba Áudio das Configurações, junto com a velocidade e o tom. Reproduzir amostra permite ouvir a voz que você escolheu. Também é possível adicionar uma pausa de até um segundo após cada parágrafo.

No Windows, há também uma lista de mecanismos:

* OneCore é o padrão e tem as vozes que acompanham o Windows.
* SAPI 5 tem a maioria das vozes que você comprou ou instalou por conta própria, incluindo as antigas de 32 bits. Se você tem a mesma voz em 32 bits e em 64 bits, é possível ocultar a de 32 bits.
* SAPI 4 tem sintetizadores muito antigos, como o Microsoft Sam. Ele só aparece na lista se estiver instalado.

Para dar a um livro sua própria voz, abra as Configurações enquanto estiver nesse livro, escolha a voz e marque "Usar esta voz, velocidade e tom somente para este livro".

### O dicionário de fala

Se uma voz sempre erra uma palavra, você pode corrigi-la com Dicionário de fala, na aba Áudio das Configurações. Escolha Adicionar, digite a palavra em Padrão e digite como ela deve soar em Substituição. As letras maiúsculas precisam corresponder. Se você deixar a substituição vazia, a palavra será ignorada.

Uma regra pode valer para todas as vozes ou apenas para algumas. Com "Corresponder somente palavras inteiras" marcado, uma regra para "Ann" não afeta "Annual".

Expressões regulares também funcionam. Defina "Aplica-se a" como "Parágrafos inteiros" e marque "Expressão regular". Na substituição, `\1` é o que o primeiro grupo encontrou.

### Audiolivros

O Paperback reproduz arquivos M4B, MP3, FLAC, Ogg, Opus, WAV e AIFF, livros DAISY e arquivos zip com MP3 ou M4B. Ele lembra o momento exato em que você parou.

* `'` e `;` avançam e retrocedem 10 segundos. `Shift+'` e `Shift+;` mudam esse valor para qualquer um entre 5 segundos e uma hora.
* `Ctrl+Shift+.` e `Ctrl+Shift+,` mudam a velocidade, de 0,5x a 4x. Vale para todos os seus audiolivros.
* `Ctrl+'` e `Ctrl+;` mudam o volume, de 10% a 200%. Cada livro tem o seu.
* `Ctrl+J` vai para um horário, como `1:23:45`. Você também pode digitar `+5:00` para avançar cinco minutos, ou `-5:00` para voltar. Isso não funciona em alguns livros DAISY, porque eles não informam a duração de suas gravações.
* `=` informa quanto do livro você já percorreu, e `Shift+=` quanto do capítulo.

Alguns livros DAISY têm o texto completo além da gravação. Neles, o cursor acompanha a narração, e ir para um título move a gravação para lá. Você pode desativar esse acompanhamento em "Sincronizar cursor com a reprodução de áudio", na aba Áudio das Configurações.

Se o avanço parar no fim de um capítulo, ative "Avançar além do fim de um capítulo continua no próximo", na mesma aba.

### O temporizador de desligamento

`Ctrl+Shift+S` define um temporizador de desligamento. Quando o tempo acaba, o Paperback salva sua posição e fecha. Pressione `Ctrl+Shift+S` novamente para cancelá-lo. A barra de status mostra quanto tempo falta.

## Digitalização e OCR

O OCR transforma a imagem de um texto em texto que você pode ler. O Paperback usa o OCR integrado ao Windows e ao macOS, que reconhece os idiomas adicionados nas configurações do sistema. No Linux, instale o Tesseract e seus pacotes de idioma pelo seu gerenciador de pacotes.

### PDFs digitalizados

Alguns PDFs são apenas imagens de suas páginas. O Paperback mostra "[Image only. Press enter to OCR.]" em cada uma delas, e pressionar `Enter` ali lê essa página.

Para lê-las todas, pressione `Ctrl+Shift+O` para OCR em lote e escolha OCR. Você pode informar um intervalo de páginas. Ele ignora páginas que já têm texto, a menos que você marque "Include text pages too". Para interromper, pressione `Ctrl+Shift+O` novamente.

Alguns PDFs têm texto sem sentido, geralmente resultado de um OCR ruim feito por outra pessoa. `Ctrl+Shift+R` lê novamente a página em que você está e substitui o que havia nela. Também funciona em quadrinhos.

O Paperback salva o texto que reconhece, e ele continua lá na próxima vez que você abrir o documento.

### Texto em imagens

Pressione `Enter` em uma imagem para ler qualquer texto nela. Se a imagem também for um link, `Enter` segue o link, e o menu de contexto (`Shift+F10`) tem o comando para lê-la. O mesmo menu salva a imagem em um arquivo.

### Digitalizando papel

Arquivo > Digitalizar documento digitaliza papel com seu scanner e o abre como um documento. O Paperback fala cada etapa, e a janela do próprio scanner nunca é aberta.

Qualquer scanner que funcione no aplicativo de digitalização do seu sistema deve funcionar aqui, inclusive os de rede. No Linux, instale `sane-utils` e, para scanners de rede, `sane-airscan`.

Na primeira vez, o Paperback procura scanners e os lista. Depois disso, ele usa o último que você usou. Localizar outros scanners procura novamente. Você pode escolher:

* Origem: o vidro do scanner (mesa) ou um ou ambos os lados de cada folha no alimentador de documentos.
* Cor: tons de cinza ou colorido. O OCR lê ambos igualmente bem, e os arquivos em tons de cinza têm um terço do tamanho.
* Resolução: 300 DPI é o melhor para OCR.
* Ignorar páginas em branco: serve para o alimentador de documentos e começa desativada. Uma página com apenas uma assinatura fraca pode parecer vazia.

O Paperback se lembra dessas opções para cada scanner.

### Usando o scanner de mesa

Coloque uma página com a face para baixo no vidro e escolha Digitalizar. O Paperback lê a página, abre-a como um documento e informa o que obteve, como "Página 1: 245 palavras." O foco fica então em Digitalizar próxima página, abaixo do texto. Coloque a próxima página e pressione `Enter`, ou pressione `Shift+Tab` para ler o que você já tem até agora.

Se uma página parecer vazia, provavelmente está virada para o lado errado. Vire-a e escolha Digitalizar novamente, ou escolha Ignorar para deixá-la de fora. Se uma página tiver muito pouco texto, ou se o texto ultrapassar a borda, provavelmente ela não está reta, e o Paperback também oferece Digitalizar novamente nesse caso.

### Usando o alimentador de documentos

Coloque suas páginas e escolha Digitalizar. O documento é aberto assim que a primeira página é lida, e você pode começar a ler enquanto as demais são digitalizadas. As novas páginas são adicionadas ao final e não mudam sua posição. Quando o alimentador estiver vazio, o Paperback informa quantas páginas digitalizou e quais tiveram problemas. Para adicionar mais, coloque-as, pressione `Tab` para chegar a Digitalizar mais, abaixo do texto, e pressione `Enter`. Parar fica no mesmo lugar enquanto as páginas estão sendo digitalizadas.

As páginas que estavam de cabeça para baixo ou de lado são giradas para a posição correta, tanto no scanner de mesa quanto no alimentador.

Com "Ignorar páginas em branco" ativada, uma página com tinta é sempre mantida, mesmo quando o OCR não consegue lê-la. Fotos e manuscritos permanecem. Sem essa opção, as páginas em branco são mantidas, e o Paperback informa quais eram.

Não é possível salvar nem fechar uma digitalização até que a última página seja lida.

### Adicionando páginas depois

Qualquer documento que você digitalizou com o Paperback tem um botão Digitalizar mais abaixo do texto, mesmo um que você salvou e abriu novamente. Assim, você pode manter uma pilha inteira de correspondência em um único documento. As páginas adicionadas a uma digitalização salva são salvas à medida que são digitalizadas.

Arquivo > Digitalizar mais páginas faz o mesmo de qualquer ponto do documento. Ele não tem atalho até que você defina um em Personalizar atalhos de teclado, na aba Geral das Configurações.

### Salvando uma digitalização

Arquivo > Salvar digitalização como, ou Salvar abaixo do texto, salva um arquivo de quadrinhos (`.cbz`) com as páginas e o texto delas. O Paperback o abre em qualquer computador sem executar o OCR novamente, e outros leitores de quadrinhos exibem as páginas.

Você também pode salvar um PDF, ou um JPEG de cada página, para imprimir ou enviar a alguém. Esses formatos têm apenas as imagens, sem o texto, então o Paperback ainda trata a digitalização como não salva. Para obter apenas o texto, use Arquivo > Exportar.

O Paperback pergunta antes de fechar uma digitalização que você não salvou. Se você sair com uma aberta, ou se o Paperback travar, a digitalização continuará lá na próxima vez que você o iniciar.

## Livros em braille

O Paperback abre arquivos BRF, PEF, eBraille e BES, além de livros em braille do BARD, e os converte de volta em texto impresso. Eles funcionam com fala, Localizar e todo o resto, como qualquer outro livro.

Os arquivos BRF em inglês não informam se estão em EBAE ou UEB, então o Paperback deduz isso a partir do texto. Se ele errar em um livro, escolha o código correto em Exibição > Código braille. Para outros idiomas, escolha o código em "Código braille de livros BRF e PEF" na aba Documentos das Configurações. Os livros eBraille e BARD informam em qual código estão.

Os livros em japonês aparecem em kana, porque o braille não registra os kanji.

Se você lê em um display braille, ative "Manter livros em braille como braille, para leitura em um display braille" na aba Documentos. Assim você obtém o braille como foi escrito.

## Alterando a aparência dos livros

Tudo isto fica na aba Aparência das Configurações:

* Fonte, com seu tamanho e cor. Escolher fonte abre a janela de fontes do sistema.
* Cor de fundo. Usar cor de papel oferece um branco quente meio acinzentado, ou um preto quente quase total se o texto for claro.
* Quebra automática de linha, que também pode ser ativada e desativada com `Ctrl+Alt+W`.
* Limitar comprimento da linha mantém as linhas com aproximadamente o número de caracteres escolhido, de 20 a 200. Requer que a quebra automática de linha esteja ativada. Seu leitor de tela também lê as linhas mais curtas.
* Espaçamento entre linhas, parágrafos e letras.
* Alinhamento do texto.

`F11` (`Control+Cmd+F` no macOS) ativa a tela cheia.

## Alterando como os documentos são lidos

### PDFs lidos fora de ordem

Um PDF pode armazenar seu texto em qualquer ordem, e alguns colocam a segunda coluna no meio da primeira. Abra Exibição > Layout de página e experimente estas opções:

* Automático segue a ordem fornecida pelo PDF e une as linhas em parágrafos. Este é o padrão.
* Por colunas ignora essa ordem e identifica as colunas pela posição do texto na página.
* Por colunas, cada linha separada faz o mesmo, mas sem unir as linhas. É ideal para poesia e código.
* Cada linha separada, na ordem do documento segue a ordem do PDF sem unir as linhas.

O Paperback lembra sua escolha para aquele documento. Para alterá-la para todos os documentos, use a aba Documentos das Configurações. Arquivos XPS funcionam da mesma forma.

O Paperback também remove cabeçalhos e rodapés que se repetem em todas as páginas. Se isso remover algo que você queria, desmarque "Remover cabeçalhos e rodapés de página repetidos" na aba Documentos.

### Arquivos de texto cheios de letras erradas

Um arquivo de texto antigo pode não informar qual codificação de caracteres usa, e o Paperback às vezes erra ao tentar adivinhar. Escolha a correta em Exibição > Reabrir com codificação, e o Paperback a memoriza para esse arquivo. Isso funciona com texto simples, HTML, Markdown e reStructuredText.

### Linhas vazias em arquivos de texto

Quando um arquivo TXT ou RTF tem várias linhas vazias seguidas, o Paperback mostra apenas uma. Para não mostrar nenhuma, ative "Remover linhas vazias de documentos TXT e RTF" na aba Documentos. Deixe a opção desativada para livros cujas linhas são quebradas em uma largura fixa, como os do Projeto Gutenberg, em que uma linha vazia marca o fim de um parágrafo.

### Matemática

"Mostrar matemática como" na aba Documentos das Configurações escolhe como as fórmulas são escritas no texto: AsciiMath (`x^2 + 1/2`), palavras simples, braille Nemeth ou Unified English Braille. A leitura em voz alta sempre as diz em palavras. `Enter` em uma fórmula a abre para os comandos matemáticos do seu leitor de tela.

O Paperback lê como matemática o texto entre cifrões em Markdown. Se seus arquivos usam cifrões para preços, desative essa opção na mesma aba.

### Links, imagens e tabelas

Estas também estão na aba Documentos:

* "Marcar links no texto" é o que faz seu leitor de tela dizer "link". Vem ativada por padrão, no Windows e no macOS.
* "Ocultar imagens e figuras" remove do texto as imagens e suas descrições. Páginas digitalizadas e quadrinhos mantêm as suas.
* "Renderizar tabelas no texto" coloca o texto de uma tabela no documento. Desative para ter um link para cada tabela.

### Livros com mais de uma versão

Alguns livros EPUB contêm mais de uma versão do mesmo texto, como o original e uma tradução. `F8` vai para a próxima versão, e `Shift+F8` para a versão anterior. Você permanece na passagem que estava lendo, e o Paperback informa qual é a versão.

`Ctrl+F8` (`Cmd+F8` no macOS) lista as versões. Desmarque uma delas ali, e `F8` a ignora neste livro.

O Paperback abre um livro na versão marcada para o seu idioma ou, se não houver, na primeira. Depois que você escolher uma versão, ele abre o livro nessa versão.

### Arquivos que mudam e arquivos da web

Se um arquivo mudar enquanto você o mantém aberto, o Paperback o lê novamente e mantém sua posição. Você pode desativar isso na aba Geral das Configurações e pressionar `F5` para fazer isso manualmente.

`Ctrl+L` (`Cmd+Option+O` no macOS) abre um documento a partir de um link da web. `F5` o baixa novamente. Quando o Paperback é iniciado, ele baixa novamente os documentos que você tinha abertos, se tiverem 2 MB ou menos.

### O documento original

`Ctrl+Shift+V` abre o que você está lendo na Visualização web, uma pequena janela de navegador. `Escape` a fecha. `Ctrl+U` abre o código-fonte do documento em uma nova aba.

## Exportando

`Ctrl+E` exporta o documento como texto simples. Arquivo > Exportar também oferece HTML e Markdown, que mantêm títulos, links e listas. Ferramentas > Exportar seleção exporta apenas o texto selecionado, em qualquer um dos três formatos.

Para converter muitos arquivos de uma vez, use o [pb](#pb-the-command-line-tool).

## Scribe for Documents

O Scribe for Documents é o serviço online da Pneuma Solutions para tornar documentos acessíveis. Ele lê páginas digitalizadas e descreve imagens. Você precisa de uma conta, e cada página que você converte usa uma das suas páginas do Scribe. O Paperback funciona com ele no Windows e no macOS.

### Conectando

Escolha Conectar-se na aba Scribe das Configurações, conecte-se pelo navegador e volte ao Paperback. A aba então mostra quantas páginas restam e tem as configurações da sua conta para novas conversões, como idioma, voz e tabela braille. Elas são compartilhadas com o site do Scribe.

### Convertendo um documento

Serviços > Scribe > Converter documento converte o documento aberto ou outro que você escolher. O Paperback informa quantas páginas serão usadas antes de começar. Se você não tiver páginas suficientes, o Scribe converte uma prévia gratuita das primeiras.

Você pode começar a ler enquanto o restante é convertido. No caso de um PDF, a barra de status mostra quanto já foi concluído.

### Seus documentos do Scribe

Serviços > Scribe > Meus documentos lista tudo o que está na sua conta. Você pode abrir um documento, movê-lo para a lixeira ou salvá-lo como EPUB, Word, PDF, HTML, braille, DAISY, MP3 ou MOBI. Criar o arquivo pode levar um tempo. Se você cancelar, o Scribe continua trabalhando nele, e escolher Salvar como novamente o retoma.

Uma conversão fica na sua conta do Scribe, e o Paperback não mantém uma cópia. Salve-a como arquivo se quiser manter sua posição de leitura e seus marcadores nela. O Scribe exclui definitivamente os documentos da lixeira após 7 dias.

## iPhone, iPad e Android

O Paperback está na App Store para iPhone e iPad (iOS 17 e posterior) e no Google Play para Android (7 e posterior). Ele abre os mesmos formatos que no computador.

### Abrindo um livro

Toque em Abrir livro, ou abra um arquivo de outro aplicativo e escolha Paperback. Se você não tiver um livro à mão, Experimentar um livro de exemplo abre uma edição ilustrada de *Alice's Adventures in Wonderland*.

Mantenha Abrir livro pressionado, ou use suas ações de leitor de tela, para importar e exportar arquivos `.paperback`. Documentos recentes também está ali no iOS, e o Android tem um comando para abrir um link da web.

O Android também tem um navegador de arquivos próprio, que você pode ativar em Configurações. Ele precisa da permissão "Acesso a todos os arquivos" e abre arquivos grandes sem copiá-los antes.

### Ouvir e Ler

O seletor abaixo das abas tem duas opções. Em Ler, você lê o texto com seu leitor de tela ou visualmente. Em Ouvir, o Paperback lê para você e continua em segundo plano e com a tela bloqueada. Audiolivros reproduzem a própria gravação em Ouvir.

Ouvir mostra o capítulo em que você está e um controle deslizante Progresso do livro, que avança pelo livro uma porcentagem por vez. No Android, Mostrar progresso do capítulo acrescenta o quanto você já avançou no capítulo.

### A barra de leitura

A barra na parte inferior da tela tem:

* O que usar para se mover, como parágrafo, título ou página. Deslize para cima ou para baixo sobre ele para alterá-lo.
* Anterior, reproduzir e próximo.
* A velocidade de fala. Deslize para cima ou para baixo para alterá-la.

Você também pode deslizar para cima ou para baixo sobre o botão de reprodução para se mover. Se você faz isso o tempo todo, ative "Ocultar botões de anterior e próximo" em Configurações. "Deslizar para cima avança" altera o sentido dos deslizes.

### Marcadores e notas

O botão de marcador no topo adiciona um marcador ao seu parágrafo ou remove o marcador existente. Em um audiolivro sem texto, ele guarda o tempo exato. Mantenha-o pressionado, ou use suas ações de leitor de tela, para escrever uma nota ou abrir a lista de marcadores.

Em Ler, cada parágrafo tem ações de leitor de tela para seu marcador e sua nota. No iOS, o rotor do VoiceOver também tem Marcadores. Em Ouvir, a nota de um parágrafo aparece abaixo dele, e você toca nela para editá-la.

Deslize sobre um marcador na lista no iOS, ou mantenha-o pressionado no Android, para editar sua nota ou excluí-lo. As ações de leitor de tela fazem o mesmo.

Quando um livro tem marcadores, você pode se mover por eles na barra de leitura.

### Versões de um livro

Você pode alternar entre as versões de um livro que tenha mais de uma. Você continua na passagem que estava lendo.

* Para escolher em uma lista, selecione Versões em Mais opções. Toque em Editar ali para desativar uma versão. Os toques rápidos e deslizes então a ignoram neste livro, mas você ainda pode escolhê-la na lista.
* Em Ouvir, a versão fica logo acima do controle deslizante Progresso do livro. Deslize para cima ou para baixo sobre ela para alterá-la, ou toque duas vezes nela para ver a lista.
* Em Ler no iOS, faça um gesto rápido para a esquerda com três dedos para a próxima versão e para a direita para a versão anterior. O VoiceOver diz qual é a versão.

### Mais opções

Este menu tem todo o resto:

* Índice abre no capítulo que você está lendo.
* Versões lista as versões de um livro que tenha mais de uma.
* Elementos lista os títulos ou os links do documento.
* Localizar funciona como em um computador. Depois de uma pesquisa em Ouvir, você também pode se mover pelas correspondências na barra de leitura. O Paperback para após ler uma correspondência, a menos que você desative "Parar a leitura após correspondências da pesquisa" em Configurações.
* Ir para vai para uma linha, página ou porcentagem.
* Documentos recentes lista tudo o que você já abriu. Se você moveu um arquivo, use Localizar para encontrá-lo novamente.
* Informação do documento mostra o título, o autor, seu progresso e a contagem de palavras.
* Exportar salva o documento como texto simples, HTML ou Markdown.
* Temporizador de desligamento interrompe a leitura após o tempo escolhido. Abra-o novamente para ver quanto tempo falta ou para cancelá-lo.
* Fala para este livro, no iOS, dá a este livro sua própria voz, velocidade ou tom.
* Reabrir com codificação, no Android, corrige arquivos de texto com letras erradas.

Para fechar todos os documentos no iOS, mantenha pressionada qualquer aba. No Android, Fechar todos fica neste menu.

### Configurações em celulares

Vozes, velocidade de fala, tom, a pausa entre parágrafos e o dicionário de fala ficam em texto para fala. O Android também tem uma opção de mecanismo de fala ali.

Legibilidade inclui o tamanho do texto, espaçamento, alinhamento, uma fonte com serifa, texto de alto contraste e Página de papel, um fundo quente que já vem ativado por padrão. O iOS também pode ser definido como claro ou escuro.

Você também pode alterar o layout de página dos PDFs, a forma como a matemática é escrita e se as imagens devem ser ocultadas. Isso funciona da mesma forma que [em um computador](#changing-how-documents-are-read).

### Teclados e fones de ouvido

Se você conectar um teclado, as letras para navegação e os atalhos para marcadores, Localizar, Ir para, o índice e o temporizador de desligamento são os mesmos de um computador. Use `Cmd` no lugar de `Ctrl` no iOS. `Space` reproduz e pausa. `F8` e `Shift+F8` vão para a próxima versão e a versão anterior de um livro e, no Android, `Ctrl+F8` lista as versões. No iOS, as letras só funcionam com a Navegação Rápida de uma única letra do VoiceOver desativada.

No Android, pressione o botão do fone de ouvido uma vez para reproduzir ou pausar, duas vezes para avançar e três vezes para voltar.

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

## Atalhos de teclado

Você pode alterar todos eles em Personalizar atalhos de teclado, na aba Geral das Configurações. No Mac, use `Cmd` no lugar de `Ctrl`, exceto onde outra tecla for indicada.

A pontuação é nomeada de acordo com as teclas de um teclado dos EUA. Em outro layout, pressione a tecla na mesma posição. Em um teclado húngaro, por exemplo, a tecla com a letra `é` funciona como `;`.

Um atalho funciona em qualquer programa no Windows e no Linux: `Ctrl+Alt+P` mostra ou oculta o Paperback. Você pode alterá-lo na aba Em todo o sistema de Personalizar atalhos de teclado.

### Arquivo

* `Ctrl+O`: Abrir um documento.
* `Ctrl+L` (`Cmd+Option+O` no macOS): Abrir um documento a partir de um link da web.
* `Ctrl+F4` (`Cmd+W` no macOS): Fechar o documento.
* `Ctrl+Shift+F4` (`Cmd+Shift+W` no macOS): Fechar todos os documentos.
* `Ctrl+Shift+T`: Reabrir o último documento que você fechou.
* `Ctrl+R`: Listar todos os documentos que você já abriu.
* `Ctrl+Shift+C`: Mostrar o arquivo na pasta.
* `Ctrl+E`: Exportar como texto simples.
* `Ctrl+Shift+E`: Exportar marcadores, notas e posição de leitura para um arquivo `.paperback`.
* `Ctrl+Shift+I`: Importar um arquivo `.paperback`.
* `Ctrl+Alt+E`: Exportar marcadores e notas como texto ou HTML.
* `Ctrl+Q`: Sair.

Digitalizar documento, Salvar digitalização como e a exportação para HTML e Markdown não têm atalhos até que você defina algum.

### Editar

* `Ctrl+F`: Localizar.
* `F3` (`Cmd+G` no macOS): Localizar próximo.
* `Shift+F3` (`Cmd+Shift+G` no macOS): Localizar anterior.
* `F6`: Selecionar mais: palavra, frase, linha, parágrafo, página e, por fim, o documento inteiro. No macOS e no Linux, a linha é ignorada.
* `Shift+F6`: Selecionar menos.
* `Ctrl+F6`: Ler o que está selecionado.
* `Alt+F9` (`Cmd+F9` no macOS): Marcar o início de uma seleção.
* `Alt+F10` (`Cmd+F10` no macOS): Copiar da marca até o cursor.
* `Alt+Shift+F9` (`Cmd+Shift+F9` no macOS): Voltar para a marca.

### Exibição

* `F5`: Recarregar o documento.
* `F8` / `Shift+F8`: Próxima ou anterior versão de um livro que tenha mais de uma.
* `Ctrl+F8` (`Cmd+F8` no macOS): Listar as versões do livro.
* `Ctrl+Alt+W`: Ativar ou desativar a quebra automática de linha.
* `F11` (`Control+Cmd+F` no macOS): Tela cheia.
* `Ctrl+Shift+V`: Abrir na visualização web.
* `Ctrl+U`: Exibir o código-fonte.

### Ir

Adicione `Shift` às letras e números para ir ao anterior.

* `Ctrl+T`: Índice.
* `F7`: Lista de elementos.
* `Ctrl+G` (`Cmd+L` no macOS): Ir para uma linha.
* `Ctrl+Shift+G` (`Cmd+Shift+L` no macOS): Ir para uma porcentagem.
* `Ctrl+P`: Ir para uma página.
* `=`: Anunciar em que ponto do documento você está, e a página ou o tempo.
* `Alt+Left` (`Cmd+[` no macOS): Voltar.
* `Alt+Right` (`Cmd+]` no macOS): Avançar.
* `[` e `]`: Seção anterior e próxima.
* `H`: Próximo título.
* `1` a `6`: Próximo título nesse nível.
* `P`: Próxima página.
* `K`: Próximo link.
* `L`: Próxima lista.
* `I`: Próximo item de lista.
* `T`: Próxima tabela.
* `G`: Próxima imagem.
* `F`: Próxima figura.
* `M`: Próxima fórmula.
* `S`: Próximo separador.
* `,`: Ir para depois do fim de uma lista ou tabela. `Shift+,` vai para o início dela.

### Marcadores

* `Ctrl+Shift+B`: Adicionar ou remover um marcador.
* `Ctrl+Shift+N`: Adicionar ou editar uma nota.
* `Ctrl+Shift+W` (`Control+Shift+W` no macOS): Ler a nota em sua própria janela.
* `B` e `Shift+B`: Próximo marcador e marcador anterior.
* `N` e `Shift+N`: Próxima nota e nota anterior.
* `Ctrl+B`: Listar marcadores e notas.
* `Ctrl+Alt+B`: Listar apenas marcadores.
* `Ctrl+Alt+M`: Listar apenas notas.
* `/`: Definir o marcador temporário.
* `\`: Ir para o marcador temporário.

### Áudio

* `Ctrl+Space` (`Control+Space` no macOS): reproduzir ou pausar.
* `'` e `;`: avançar e retroceder.
* `Shift+'` e `Shift+;`: avançar ou retroceder em intervalos maiores ou menores.
* `Ctrl+Shift+.` e `Ctrl+Shift+,`: mais rápido e mais lento.
* `Ctrl+'` e `Ctrl+;`: aumentar e diminuir o volume.
* `Ctrl+J`: ir para um momento específico em um audiolivro.
* `Shift+=`: anunciar em que ponto do capítulo você está e quanto falta.

### Ferramentas e Ajuda

* `Ctrl+W` (`Control+W` no macOS): Contagem de palavras e tempo de leitura, para a seleção, se houver uma.
* `Ctrl+I`: Informação do documento.
* `Ctrl+Shift+O`: OCR em lote.
* `Ctrl+Shift+R`: Reconhecer a página atual com OCR.
* `Ctrl+Shift+S`: Definir ou cancelar o temporizador de desligamento.
* `Ctrl+,`: Configurações.
* `F1`: Abrir este manual no navegador.
* `Shift+F1`: Abrir este manual no Paperback.
* `Ctrl+Shift+U`: Verificar atualizações.
* `Ctrl+D`: Doar.
* `Ctrl+F1`: Sobre o Paperback.

### Abas e o documento

* `Ctrl+Tab` e `Ctrl+Shift+Tab`: documento seguinte e anterior.
* `Ctrl+1` a `Ctrl+9`: ir para um dos nove primeiros documentos.
* `Delete`, na linha de abas: fechar esse documento.
* `Enter` ou `Space`: seguir um link, ou abrir uma tabela ou fórmula.
* `Enter` em uma página digitalizada ou em uma imagem: ler o texto dela com OCR.
* `Shift+F10`: abrir o menu de contexto.

## Configurações

Pressione `Ctrl+,` para abrir as Configurações. No macOS, as alterações são aplicadas conforme você as faz. Nos demais sistemas, elas são aplicadas quando você pressiona OK.

### Geral

* "Restaurar documentos abertos anteriormente ao iniciar" vem ativada por padrão.
* "Recarregar automaticamente documentos alterados" vem ativada por padrão.
* "Número de documentos recentes a mostrar" define quantos aparecem no menu Documentos recentes. A opção Mostrar todos, nesse menu, sempre exibe todos eles.
* "Iniciar maximizado" abre a janela do Paperback em tamanho máximo.
* "Minimizar para a bandeja do sistema" é para o Windows.
* "Verificar atualizações ao iniciar", e quanto tempo esperar antes de perguntar de novo, caso você diga não.
* "Idioma" é o idioma do próprio Paperback.
* Personalizar atalhos de teclado.

### Leitura

* "Mostrar menu Ir compacto" coloca os comandos de títulos, links e assim por diante em submenus. Desative essa opção para ter todos em um único menu longo.
* "Navegação circular" recomeça da outra extremidade quando não há mais títulos, links e assim por diante.
* "Mover para o início da linha" coloca o cursor no início de cada linha para a qual você navega com as setas. É para o Windows.
* "Realçar texto localizado" seleciona o que o Localizar encontra.
* "Expandir seleção a partir da posição original do cursor" faz cada pressionamento de `F6` começar de onde o cursor estava, e não do que já está selecionado.
* "Velocidade de leitura (palavras por minuto)" serve para o tempo de leitura em Contagem de palavras.

### Áudio

O capítulo [Audição](#listening) aborda as vozes e o dicionário de fala.

* "Sons de marcadores e notas" escolhe quando eles são reproduzidos.
* "Sincronizar cursor com a reprodução de áudio" move o cursor junto com a narração.
* "Valor da busca de áudio" é a distância que `'` e `;` avançam em audiolivros.
* "Avançar além do fim de um capítulo continua no próximo".

### Aparência e documentos

Consulte [Alterando a aparência dos livros](#changing-how-books-look), [Alterando como os documentos são lidos](#changing-how-documents-are-read) e [Livros em braille](#braille-books).

### Scribe

Consulte [Scribe for Documents](#scribe-for-documents). Esta aba está disponível no Windows e no macOS.

### Avançado

* "Canal de Atualizações" pode ser Estável ou Em desenvolvimento. A opção Em desenvolvimento entrega cada alteração assim que eu a faço, incluindo os bugs.
* "Nível de log" é a quantidade de informações que o Paperback grava no log. Deixe em Depuração, porque é isso que me ajuda a corrigir um problema que você relatar.

## pb, a ferramenta de linha de comando

O `pb` converte qualquer documento que o Paperback consegue abrir para texto simples, HTML ou Markdown. Ele acompanha o Paperback. No Windows, o instalador pode adicioná-lo ao seu `PATH`. No Linux, o diálogo de configuração faz isso.

Este comando mostra um livro como texto:

```
pb book.epub
```

Este comando converte todos os PDFs de uma pasta para Markdown e coloca os resultados em uma pasta chamada `out`:

```
pb *.pdf --format markdown --output-dir out
```

Estas são as opções que você provavelmente mais vai querer, e `pb --help` mostra o restante:

* `-f` ou `--format`: `text`, `html` ou `markdown`.
* `-o` ou `--output`: O arquivo a gravar, para um único documento.
* `--output-dir`: A pasta em que gravar, para vários documentos.
* `--force`: Substitui os arquivos que já existem.
* `--files-from`: Converte os documentos listados em um arquivo.
* `--pages`, `--lines` ou `--percent`: Converte apenas uma parte, como `--pages 5-10,55`.
* `--ocr-image-pages`: Lê páginas digitalizadas com OCR.
* `--layout`: Como ler as páginas de PDF: `automatic`, `columns`, `lines` ou `drawn-lines`.
* `--metadata`: Mostra o título, o autor e assim por diante.
* `--password`: A senha do documento.
* `--no-prompt`: Nunca para para pedir uma senha. É para uso em scripts.
* `--list-formats`: Lista todos os formatos que o `pb` consegue ler.

Você também pode informar links da web. Coloque aspas em um link que tenha `?` ou `&`.

## Se algo der errado

### Relatando um problema

Escolha Relatar um problema no menu Ajuda e conte o que você estava fazendo quando ele aconteceu. O Paperback envia o log, a menos que você desmarque "Incluir o log", e Visualizar mostra tudo o que será enviado. Adicione seu endereço de e-mail se quiser receber uma resposta. Se o Paperback travar, ele oferece a opção de fazer isso na próxima vez que você o iniciar.

Você também pode escrever para mim pela [página de suporte](https://paperback.dev/support). Se o problema estiver em um livro específico, envie-o junto, se possível.

### JAWS e displays braille

Se você usa o JAWS com um display braille, pode notar que parágrafos longos são cortados quando você avança o painel. O comando que lê o parágrafo atual também é afetado. Este é um bug no tratamento que o JAWS dá ao controle de texto RICHEDIT50W, não algo no próprio Paperback, e que demorou bastante para ter uma correção, dado o entusiasmo da Vispero em responder a problemas com software de código aberto.

A solução alternativa veio do grupo de discussão do JAWS, depois de meses de espera. Edite `paperback.jcf` e defina "Braille Presentation and Panning" como "Always use DOM if available". Ative também "Pan Text by Paragraph", ou seu display permanecerá no mesmo parágrafo.

### O JAWS não fala as mensagens do Paperback

Se o JAWS não disser nada ao pressionar `H` em um documento sem títulos, pressione `Insert+6` com o Paperback aberto para acessar a Central de Configurações. Pesquise por "notification" e marque "Enable accessible notification events". Isso altera a configuração apenas para o Paperback.

### Um arquivo não abre

* Se o Paperback não reconhece o tipo do arquivo, ele pergunta como você deseja abri-lo.
* Se um documento tem senha, o Paperback pede a senha.
* O Paperback não consegue abrir livros com DRM, o que inclui a maioria dos livros da Kindle.

### Atualizações

O Paperback verifica atualizações ao iniciar. Se você recusar uma, ele espera 12 horas antes de perguntar novamente. Você pode alterar isso, ou desativar a verificação, na aba Geral das Configurações. Ajuda > Verificar atualizações sempre faz a verificação.

## Idiomas compatíveis

O Paperback está disponível em inglês e nos idiomas abaixo. Se quiser adicionar o seu ou melhorar um deles, leia o [guia de tradução](https://paperback.dev/translations).

* Bósnio
* Tcheco
* Holandês
* Finlandês
* Francês
* Alemão
* Húngaro
* Japonês
* Polonês
* Português (Brasil)
* Russo
* Chinês simplificado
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
