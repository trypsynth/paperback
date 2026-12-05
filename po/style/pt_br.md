Notes for the machine translator on Brazilian Portuguese. Written in English, because the model reads it.

Every rule here comes from what `po/pt_br.po` and `doc/readme-pt_br.md` already ship. Where they disagree, the majority form was chosen, so follow it rather than adding a second style beside it. Where the Microsoft Brazilian Portuguese Style Guide settles a point the catalog leaves open, it was followed, because most Paperback users are on Windows.

## Brazilian, not European, Portuguese

- Write Brazilian Portuguese only. The usual European forms are wrong here: `arquivo` not `ficheiro`, `tela` not `ecrã`, `usuário` not `utilizador`, `baixar` not `transferir`, `configurações` not `definições`, `registro` not `registo`, `pressione` not `prima`, `acessar` not `aceder`, `seção` not `secção`, `compartilhar` not `partilhar`, `senha` not `palavra-passe`, `aplicativo` not `aplicação`, `porcentagem` not `percentagem`.
- The gerund is normal Brazilian usage: `Baixando atualização...`, `Conectando...`, `Abrindo do Scribe...`. Never the European `a baixar` or `está a abrir`.
- Object pronouns follow Brazilian usage: `Deseja importá-lo?`, `Instale-a manualmente.` In running text the readme may put the pronoun before the verb as Brazilians speak (`você os reabre`), but never start a sentence with an unstressed pronoun.

## Register and style

- Address the reader as `você`, with the matching possessives `seu`, `sua`: `Você ainda não tem documentos no Scribe.`, `Verifique sua conexão com a internet e tente novamente.` Never `o senhor`, `a senhora` or `tu`. The readme uses `você` throughout too.
- Prefer an impersonal sentence where Portuguese allows one, and leave out `você` and `seu` when the meaning is clear without them: "Saves your exact reading position" is `Salva a posição exata de leitura`.
- Instructions to the reader in a sentence use the `você` imperative: `Selecione um marcador.`, `Digite a senha para {}`, `Instale-o pelo seu gerenciador de pacotes.`, `Toque duas vezes para editar.`
- Drop "Please", following the Microsoft guide: "Please select a bookmark to jump to." is `Selecione um marcador para ir.`, "Please try again." is `Tente novamente.` Some older strings still have `Por favor`; do not copy them.
- Polite questions use `Deseja`: "Would you like to report the problem?" is `Deseja relatar o problema?`, "Are you sure you want to remove ...?" is `Tem certeza de que deseja remover ...?`
- Use generic verbs that work with every input method: `selecione`, `escolha`, not `clique`, unless the English really says click. On iOS and Android "tap" is `tocar` and "double-tap" is `tocar duas vezes`; "swipe up" is `deslizar para cima`.
- "Enter X" in a prompt is `Digite X`, never `Entre com X`.
- Paperback and Scribe take the masculine article when they are the subject of a sentence: `O Paperback não conseguiu abrir seu navegador.`, `O Scribe converterá apenas uma prévia gratuita.` In labels and titles they stand alone: `Converter com Scribe`, `Arquivos Paperback`.

## Interface labels

- Menu items, buttons, checkbox labels, window and dialog titles that are commands use the infinitive, the way Windows and macOS in Brazilian Portuguese do: `Abrir documento`, `Fechar todos os documentos`, `Mostrar índice`, `Exportar como`, `Verificar atualizações`, `Recarregar`. The catalog does this in about 230 command labels; the few with an imperative (`Abra o documento original em uma nova aba`) or third person (`Aumenta o volume`) are mistakes.
- Status bar help text that describes a command, written in English as an imperative, also uses the infinitive, without a final period if the English has none: "Copy from the beginning of the selection to here" is `Copiar do início da seleção até aqui`.
- Labels that name a thing, not an action, are noun phrases: `Configurações`, `Lista de elementos`, `Quebra automática de linha`, `Temporizador de desligamento`.
- "Go to X" and "Jump to X" are both `Ir para X`: `Ir para página`, `Ir para marcador temporário`. "Go back" and "Go forward" are `Voltar` and `Avançar`.
- "Previous X" and "Next X" are `X anterior` and `Próximo X` / `Próxima X`, agreeing in gender: `Título anterior`, `Próxima seção`, `Próximo título nível 2`.
- "Toggle X" is `Ativar/desativar X`: `Ativar/desativar quebra automática de linha`.
- TalkBack and VoiceOver action labels (strings such as "go to heading", "open", "Select speech rate") are infinitives, in lower case when the English is in lower case, because TalkBack speaks them after "Toque duas vezes para": `ir para título`, `abrir`, `mostrar opções de importação e exportação`, `Selecionar velocidade de fala`.
- Status messages and screen reader announcements are short statements. "No X." is `Sem X.` with the noun in the same number as the English: `Sem marcadores.`, `Sem tabelas.` "No next X." and "No previous X." are `Sem próximo X.` and `Sem X anterior.`: `Sem próxima página.`, `Sem nota anterior.` A past participle agrees with its noun: `Marcador adicionado.`, `Notas e marcadores exportados com sucesso.`, `OCR concluído.`

## Errors

- "Failed to X" is `Falha ao X`, with the infinitive: `Falha ao carregar o documento.`, `Falha ao exportar notas e marcadores.` (31 of the 35 such strings already do this).
- "Could not X" and "Couldn't X" with no subject are `Não foi possível X`: `Não foi possível copiar para a área de transferência.`, `Não foi possível extrair o documento do arquivo: {}`
- "Paperback couldn't X" and "Scribe couldn't X" keep the subject: `O Paperback não conseguiu X`, `O Scribe não conseguiu converter o documento.`
- A passive "The X couldn't be Y" is `O X não pôde ser Y`: `O relatório não pôde ser enviado: %s`
- "Cannot X" and "Can't X" are `Não é possível X`: `Não é possível copiar; defina o início da seleção primeiro.`
- "Error X-ing Y" is `Erro ao X Y`: `Erro ao carregar documento: {}`. A bare "X failed." is `Falha no X.` or `X falhou.`: `OCR falhou.`, `Falha na atualização do aplicativo`.

## Capitalisation

- Sentence-style capitalisation in every label, title, menu item and heading: only the first word is capitalised. The English uses title case for menu items and dialog titles; do not copy it. "Previous Heading Level 1" is `Título anterior nível 1`, "Customize Keyboard Shortcuts" is `Personalizar atalhos de teclado`, "Report a Problem" is `Relatar um problema`. The catalog has about 300 sentence-case labels and 220 title-case ones copied from the English; follow the sentence case.
- After a colon, start a full sentence with a capital letter; a fragment stays lower case.
- Format, product and program names keep their own spelling: EPUB, PDF, DAISY, MOBI, FB2, DOCX, Markdown, HTML, OCR, TTS, Tesseract, VoiceOver, TalkBack, NVDA, JAWS, Windows, macOS, iOS, Android, Linux, Paperback, Scribe, Scribe for Documents. Never translate Scribe for Documents.
- `braille` is a lower-case common noun inside a label: `Tabela braille`, `Dividir braille em páginas`, `display braille`.

## Punctuation

- In the catalog, quotation marks are the curly double quotes `“assim”`: `a permissão “Acesso a todos os arquivos”`. Never use ASCII `"` inside a catalog string, where it also needs escaping.
- In the readme, keep the straight ASCII double quotes the readme already uses, `"assim"`, and do not mix in curly ones.
- Keep the three-dot ellipsis `...` on menu items and buttons exactly as the English has it, with no space before it: `Lista de elementos...`, `Ir para página...`. Never replace it with the single character `…`, and never drop it.
- Keep colons, terminal periods, trailing spaces and line breaks (`\n`) exactly where the English has them. A label ending in a colon keeps it: `Senha:`, `&Filtro:`.
- Keep the em dash where the English has one, with a space on each side.
- In running text spell out `e` instead of `&`, because screen readers read symbols. In a desktop label `&` is the access key marker, not a symbol; keep a literal ampersand only where the English title has one.
- Numbers: decimals with a comma, thousands with a period: `1,5`, `1.000`. Times stay as the English writes them: `1:23:45`.

## Keyboard keys

- Key names stay exactly as the English writes them: `Ctrl`, `Alt`, `Shift`, `Enter`, `Esc`, `Tab`, `Space`, `Page Down`, `Insert`, `Cmd`, `Option`, `Control`, `Win`. Do not write `Espaço`, `Seta para cima` or `Tecla Enter` inside backticks. Paperback generates its shortcut text in English, so whatever is inside backticks is what the user presses and reads on screen.
- In running prose outside backticks, where the English names a key in words, write it in Portuguese: "the space bar" is `a barra de espaço`, "the Up and Down arrows" is `as setas para cima e para baixo`.
- The modifier checkboxes in the shortcut dialog keep their English names: `&Ctrl`, `&Shift`, `&Option`.

## Access keys

- Every `&` in the English desktop label must appear once in the translation; never drop it, never add a second one.
- Put it on a letter of the translated label, preferably the first letter of its most important word, and keep it unique within the menu or dialog: `&Abrir`, `&Fechar`, `Ir para &página`, `&Recarregar`.
- Never put it on an accented letter or `ç` (`á`, `ã`, `â`, `é`, `ê`, `í`, `ó`, `õ`, `ô`, `ú`, `ç`), which many keyboards cannot type directly. "Go &Forward" is `A&vançar`, not `Avan&çar`; "Table &of Contents..." is `Í&ndice...`. The one exception is the shipped top-level `&Áudio` menu; do not copy it elsewhere.

## Placeholders and plurals

- Keep every placeholder exactly as written and in the same number: `%s`, `%d`, `%1$s`, `{}`, `{0}`, `{name}`. Never translate, re-space, reorder within braces or drop one. Move it in the sentence if Portuguese word order needs it.
- A placeholder never takes an article that would have to agree with an unknown value. Rephrase with a colon when needed: "Checking %s" is `Verificando: %s`.
- Keep dialog file filters intact, with only the description translated: `Arquivos de texto simples (*.txt)|*.txt|Todos os arquivos (*.*)|*.*`
- The catalog's plural rule is `nplurals=2; plural=(n > 1);`, so 0 and 1 both take `msgstr[0]` (the singular) and 2 and more take `msgstr[1]`. Write both forms in full and make them agree: `%d página restante.` and `%d páginas restantes.` Do not put a plural in `msgstr[0]`.

## The readme

- The readme names menus, dialogs, settings and buttons that the interface also names. Take the wording from `po/pt_br.po` rather than translating the English again, and never leave a UI name in English: the Tools menu is `menu Ferramentas`, the Settings dialog is `Configurações`, Recent Documents is `Documentos recentes`. Some older readme text says `Menu Visualização`, `Menu Favoritos`, `menu Tools` or `diálogo Settings`; do not copy these.
- A dialog is a `diálogo` and a tab in Settings is an `aba`: `a aba Scribe das Configurações`.
- Headings in the readme also use sentence case: `Requisitos do sistema`, `Compatibilidade com leitores de tela`.

## Glossary

English → Brazilian Portuguese. Use these consistently.

- File menu → Arquivo; Edit menu → Editar; View menu → Exibição; Go menu → Ir; Bookmarks menu → Marcadores; Audio menu → Áudio; Tools menu → Ferramentas; Services menu → Serviços; Help menu → Ajuda
- menu bar access keys, as shipped: `&Arquivo`, `&Editar`, `&Exibição`, `&Ir`, `&Marcadores`, `&Áudio`, `&Ferramentas`, `&Serviços`, `&Ajuda`. The `&Go` msgid is shared with the Find dialog's Go button, so `&Ir` serves both.
- application → aplicativo, never aplicação; app (iOS and Android) → aplicativo
- archive (ZIP, RAR, comic archive) → arquivo; arquivo compactado where it could be confused with an ordinary file
- audiobook → audiolivro
- audio narration → narração em áudio; audio speed → velocidade do áudio; audio volume → volume do áudio
- announce → anunciar
- batch OCR → OCR em lote
- bookmark → marcador, never favorito; temporary bookmark → marcador temporário; bookmark note → nota do marcador
- braille display → display braille; braille table → tabela braille; braille code → código braille
- browser (web) → navegador; in-app file browser → navegador de arquivos do aplicativo; file picker → seletor de arquivos; file manager → gerenciador de arquivos
- chapter → capítulo; paragraph → parágrafo; section → seção; page → página; line → linha; character → caractere
- check for updates → verificar atualizações; update → atualização; download (verb) → baixar
- clipboard → área de transferência
- comic → quadrinhos; cover → capa
- comment (in a document) → comentário; speaker notes → notas do apresentador
- container → contêiner, never recipiente
- delete → excluir, never deletar; remove → remover
- document → documento; book → livro; file → arquivo; folder → pasta
- document info → informação do documento
- ebook → e-book
- elements list → lista de elementos
- export, import → exportar, importar
- find → localizar; find next/previous → localizar próximo/anterior; search (noun) → pesquisa; match case → diferenciar maiúsculas e minúsculas; whole word → palavra inteira; regular expression → expressão regular; match (a result) → correspondência
- font → fonte
- full screen → tela cheia
- heading → título, never índice or cabeçalho; heading level 2 → título nível 2
- image, picture → imagem; figure → figura; table → tabela; list → lista; list item → item de lista; separator → separador; formula → fórmula; link → link, never ligação
- keyboard shortcut → atalho de teclado; customize keyboard shortcuts → personalizar atalhos de teclado
- log → log; log level → nível de log
- metadata → metadados
- navigation unit → unidade de navegação
- note → nota (anotação in some shipped strings; use nota in new ones)
- OCR → OCR, masculine: `o OCR`, `OCR concluído`
- open from URL → abrir de URL; open with → abrir com; open as → abrir como
- password → senha
- percent, percentage → porcentagem (`Anunciar percentual` as shipped); "{} percent" → `{} por cento`
- pitch (of a voice) → tom, never arremesso or altura
- play/pause → reproduzir/pausar; play sample → reproduzir amostra
- read aloud (the feature) → leitura em voz alta; read aloud (verb) → ler em voz alta; TTS mode → modo TTS; text mode → modo de texto
- reading bar, read-aloud bar → barra de leitura
- reading position → posição de leitura
- recent documents → documentos recentes; all documents → todos os documentos
- reload → recarregar
- reveal file in folder → revelar arquivo na pasta
- scanned (PDF) → digitalizado
- screen reader → leitor de tela
- Scribe for Documents → Scribe for Documents; sign in → conectar-se, signing in → conectando; sign out → desconectar-se; account → conta
- seek forward/backward (audio) → avançar/retroceder; audio seek amount → valor da busca de áudio
- selection start → início da seleção
- settings → configurações, on every platform, never preferências or definições; options → opções; appearance → aparência; general → geral
- sleep timer → temporizador de desligamento, never temporizador de descanso or de repouso
- speech → fala; speech dictionary → dicionário de fala; speech rate → velocidade de fala; voice → voz
- status bar → barra de status
- system tray → bandeja do sistema
- tab (document tab, Settings tab) → aba, never guia
- table of contents → índice, never sumário
- trash (Scribe) → lixeira
- web view → visualização web
- word count → contagem de palavras
- word wrap → quebra automática de linha
- wrapping to start/end (navigation) → `Voltando para o começo.`, `Indo para o fim.`; wrapping (search) → `Reiniciando a busca.`
