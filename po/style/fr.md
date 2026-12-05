Notes for the machine translator on French. Written in English, because the model reads it.

Every rule here follows what `po/fr.po` and `doc/readme-fr.md` already ship, so new text matches the French users already have. Where the shipped French disagrees with itself, the rule gives the majority choice. Where the catalog has an outright mistake, it is named so you do not copy it.

## Register and style

- Address the reader as `vous`: `votre`, `vos`, `Voulez-vous`, `Sélectionnez`. Never `tu`, `ton`, `ta`. The catalog and the readme have no `tu` at all.
- Prefer an impersonal phrasing when French allows it, as the catalog does: "This will also remove its reading position" is `Cela supprimera également sa position de lecture`. Use `vous` only where a pronoun is needed.
- When the English says "Please", use `Veuillez` with the infinitive, as all eight such strings in the catalog do: "Please try again." is `Veuillez réessayer.` Never add `Veuillez` where the English has no "Please"; use the plain imperative: "Describe the problem before sending the report." is `Décrivez le problème avant d'envoyer le rapport.`
- Menu items, buttons, keyboard-shortcut action names and status-bar help text use the infinitive, as in Windows and the Microsoft French Style Guide: `Ouvrir un document`, `Fermer tout`, `Exporter en texte brut...`, `Aller au signet suivant`. Never the imperative (`Ouvrez`) in a label.
- Instructions to the user inside messages use the imperative with `vous`: `Connectez-vous à Scribe dans votre navigateur, puis revenez à Paperback.`, `Vérifiez votre connexion Internet et réessayez.`
- Checkbox labels follow the English: a verb becomes the infinitive (`&Restaurer les documents précédemment ouverts au démarrage`, `Utiliser les expressions &régulières`), a noun stays a noun (`&Retour à la ligne automatique`, `&Respecter la casse`).
- Window and dialog titles are noun phrases or infinitives that mirror the English: `Aperçu du rapport`, `Nombre de mots`, `Aller à la ligne`, `Signaler un problème`.
- "Next X" and "Previous X" put the adjective after the noun and make it agree: `Titre suivant`, `Note précédente`, `Tableau suivant`, `Élément de liste précédent`. A level goes before the adjective: "Next Heading Level 3" is `Titre de niveau 3 suivant`, not `Titre suivant niveau 3`.
- "Go to X" and "Jump to X" are both `Aller à`: `Aller à la page...`, `Aller au signet temporaire`, `Aller aux notes uniquement...`. Not `Atteindre`. "Go Back" is `Retour`.
- "Toggle X" is `Activer/désactiver X`: `Activer/désactiver le retour à la ligne automatique`. Not `Basculer`.
- TalkBack action labels (strings whose comment says they are read as "double tap to ...", such as "go to heading" or "open") are the bare infinitive in lower case, because TalkBack builds a sentence around them: `aller au titre`, `ouvrir`, `modifier la règle`. TalkBack and VoiceOver custom actions and labels that the English capitalises are infinitives or nouns in sentence case: `Ajouter un signet`, `Passer en mode texte`, `Vitesse audio`.
- Use verbs that fit the device the string is for. "Tap" and "press" are `appuyer sur`, "double-tap" is `Double-appuyez`, "swipe" is `balayer`, "select" is `sélectionner`, "choose" is `choisir`. Never write `cliquer` unless the English says "click"; "press OK" is `appuyez sur OK`.
- Short status announcements for the screen reader are verbless, with the past participle agreeing: `Signet ajouté.`, `Minuterie de veille annulée.`, `Retour à la ligne automatique activé.` "No X." is `Aucun X.` or `Aucune X.` (70 strings), not `Pas de X.`: `Aucun signet suivant.`, `Aucune note.`
- "Are you sure you want to X?" is `Voulez-vous vraiment X ?`, which does not need a gendered `sûr` or `sûre`. "Would you like to X?" is `Voulez-vous X ?`
- "X of Y" with numbers is `X sur Y`: `{} sur {}`, `OCR %d sur %d.`
- Paperback is masculine: `Paperback s'est fermé de façon inattendue`, `il`. Product names take no article: `Paperback ne peut pas ouvrir...`
- Don't elide before a placeholder, because the value may start with a consonant: `la version de %s`, never `d'%s`.
- When the readme or a message names a menu, dialog or command, take the wording from `po/fr.po`, without quotation marks: `le menu Outils`, `la boîte de dialogue Rechercher`, `dans les Paramètres`. Options of other programs (JAWS settings and so on) stay in English inside « »: `« Enable accessible notification events »`.
- In the readme, keep headings in sentence case, keep everything inside backticks as is, and use the changelog headings `Ajouté`, `Modifié`, `Corrigé`.

## Errors

- "Failed to X" and a subjectless "Could not X" or "Couldn't X" are `Impossible de X` (31 strings, against 13 with `Échec de`): `Impossible de charger le document.`, `Impossible de copier dans le presse-papiers.`
- When the English names who failed, keep that subject with `n'a pas pu`: "Paperback couldn't open your browser." is `Paperback n'a pas pu ouvrir votre navigateur.`, "Scribe couldn't convert the document." is `Scribe n'a pas pu convertir le document.` A passive "X could not be Y" is `X n'a pas pu être Y`: `Le rapport n'a pas pu être envoyé : %s`
- "X can't Y" and "X cannot Y" are `X ne peut pas Y`: `Paperback ne peut pas ouvrir une archive RAR divisée en parties.`
- "X failed" as a noun phrase is `Échec de X`: "Application update failed" is `Échec de la mise à jour de l'application`. A short sentence "OCR failed." is `L'OCR a échoué.`
- "X not found" is `X introuvable`; "Invalid X" is `X invalide`.

## Capitalisation

- Sentence case everywhere: only the first word of a label, title, button or heading takes a capital. "Announce Chapter Progress" is `Annoncer la progression du chapitre`, not `Annoncer la Progression du Chapitre`; "By Columns" is `Par colonnes`. The catalog has a few such mistakes; do not copy them.
- The letter after an access key is not capitalised mid-label: `Afficher le &fichier dans le dossier`, not `Afficher le &Fichier dans le dossier`.
- Accented capitals keep their accent: `À propos de Paperback`, `Échec de...`, `Élément de liste suivant`.
- Product, format and platform names keep their own spelling: Paperback, Scribe, Scribe for Documents, EPUB, PDF, DAISY, MOBI, FB2, RTF, CHM, Markdown, HTML, ZIP, RAR, OCR, Tesseract, Windows, macOS, Linux, iOS, Android, VoiceOver, TalkBack, NVDA, JAWS. `braille` is a common noun in lower case (`table braille`, `code braille`); the readme's `Internet` keeps its capital, but `web` as an adjective is lower case (`vue web`, `liens web`).

## Punctuation

- French puts a space before `:`, `;`, `?` and `!`, and inside « »: `Lignes :`, `Convertir %s avec Scribe ?`, `« Tous les documents »`. This applies to labels ending in a colon too: "&Password:" is `&Mot de passe :`.
- Use a plain space (U+0020) for these, as every such space in `po/fr.po` and `doc/readme-fr.md` is (about 180 in the catalog, about 200 in the readme, and no U+00A0 or U+202F anywhere). Do not mix in no-break spaces in a single string; consistency across the catalog matters more than the rare line break before the mark.
- No space before `:` in times, ratios, URLs or key names: `1:23:45`, `https://`, `Ctrl+Shift+T`. No space after `(` or before `)`, `.` or `,`.
- Quotation marks are « » with a space inside; never "straight quotes" or “curly quotes” in French text. When the English quotes a UI label with 'single quotes', use « » too: `« {} » est déjà attribué à « {} ».`
- The apostrophe is the straight ASCII `'`, as in the whole catalog: `l'application`, `n'a pas pu`.
- Keep the three-dot ellipsis `...` on every menu item and button that has it in the English (65 strings do), and never add one the English does not have. Do not replace it with `…`. Dropping it, as in `Aller à la &page` for "&Go to Page...", is a mistake.
- Percent signs stay where the English puts them relative to the placeholder: "{}% through" is `{}% parcouru`.

## Keyboard keys and access keys

- Key names inside backticks stay exactly as the English writes them, because that is what the menus show: `Ctrl`, `Shift`, `Alt`, `Enter`, `Escape`, `Space`, `Cmd`, `Option`: `` `Ctrl+Shift+T` ``, `` `Enter` sur une image lit son texte. `` Do not write `Maj`, `Entrée` or `Échap` inside backticks.
- The `&` before a letter marks the access key on Windows and Linux. Keep exactly one `&` if the English has one, on a letter of the French label, preferably the first letter of its most important word: `&Ouvrir`, `Se &connecter...`, `Signet avec &note`.
- Never put the access key on an accented letter or on a space, a placeholder or punctuation. `Couper &à` for "Cu&t" is wrong: use `&Couper`. Where the first letter is accented, choose another letter of the label: `À &propos de Paperback`.
- In a menu or dialog, avoid a letter that a sibling already uses when you can see the siblings in the catalog.
- A literal ampersand in the English ("Pattern & Replacement") has a space after it and is not an access key; French writes `et`: `Motif et remplacement`.

## Placeholders and plurals

- Keep every placeholder exactly as written and the same number of times: `%s`, `%d`, `{}`, `{0}`, `%%`, `\n`, `\1`. Move them where French grammar needs them, but never translate, merge or drop them.
- `Plural-Forms: nplurals=2; plural=(n > 1);`: 0 and 1 take the singular form (msgstr[0]), 2 and more the plural (msgstr[1]). Both forms say the same thing; only the agreement changes: `%d page restante.` and `%d pages restantes.` Do not add words such as `Tous les` to one form only.
- Make past participles and adjectives agree with the counted noun: `%d caractère sélectionné.`, `%d documents sélectionnés.`

## Glossary

English → French. Use these consistently.

- desktop menu bar: File → `&Fichier`; Edit → `&Modifier`; View → `&Affichage`; Go → `&Aller`; Bookmarks → `&Signets`; Audio → `&Audio`; Tools → `&Outils`; Services → `&Services`; Help → `&Aide`. Keep these exactly as shipped. In running text: `le menu Fichier`, `le menu Aller`.
- About Paperback → `À propos de Paperback`
- All Documents (dialog) → `Tous les documents`; recent documents → `documents récents`; reopen last closed → `Rouvrir le dernier fermé`
- announce → `annoncer`
- audio narration → `narration audio`; audiobook → `livre audio`, not `audiolivre`
- audio speed → `vitesse audio`; audio volume → `volume audio`; increase/decrease → `augmenter`/`réduire`
- batch OCR → `OCR par lot`; OCR → `OCR` (masculine: `l'OCR intégré`), not `ROC`; recognize (a page) → `reconnaître`
- bookmark → `signet`, never `marque-page`; note → `note`; bookmark note → `note de signet`; bookmark with note → `signet avec note`; temporary bookmark → `signet temporaire`
- braille display → `afficheur braille`; braille table → `table braille`; braille code → `code braille`; back-translate → `rétro-traduire`; print (as opposed to braille) → `imprimé`
- browser → `navigateur`; file manager → `gestionnaire de fichiers`
- cancel → `Annuler`; undo → `Annuler`; redo → `Rétablir`; cut → `Couper`; copy → `Copier`; paste → `Coller`; select all → `Sélectionner tout`; exit → `Quitter`
- caret, cursor → `curseur`
- chapter → `chapitre`; section → `section`; page → `page`; line → `ligne`; paragraph → `paragraphe`; word → `mot`; character → `caractère`
- clipboard → `presse-papiers`
- comic book → `bande dessinée`; comic archive → `archive de bande dessinée`
- command-line tool → `outil en ligne de commande`
- container → `conteneur`; container start → `début du conteneur`
- convert → `convertir`; conversion → `conversion`
- delete → `supprimer`; remove → `supprimer`, but `retirer` when a document leaves a list and the file stays; clear → `effacer`
- dialog → `boîte de dialogue`
- document data (the .paperback file) → `données du document`; document info → `informations sur le document`
- download → `télécharger`, `téléchargement`
- edit (a note, a rule) → `modifier`
- ebook → `livre électronique`
- elements list → `liste des éléments`
- export, import → `exporter`, `importer`; as nouns `exportation`, `importation`
- find → `Rechercher`; find next/previous → `Rechercher le suivant`/`Rechercher le précédent`; match (search result) → `occurrence`; match case → `Respecter la casse`; regular expression → `expression régulière`
- folder → `dossier`; directory → `répertoire`
- font → `police`
- full screen → `plein écran`
- heading → `titre`, not `en-tête`; heading level 2 → `titre de niveau 2`; headers and footers (of a page) → `en-têtes et pieds de page`
- image → `image`; figure → `figure`; table (in a document) → `tableau`; list → `liste`; list item → `élément de liste`; separator → `séparateur`; link → `lien`; web link → `lien web`
- keyboard shortcut → `raccourci clavier`; customize keyboard shortcuts → `Personnaliser les raccourcis clavier`
- log → `journal`; log level → `niveau de journalisation`
- navigation unit → `unité de navigation`
- open → `Ouvrir`; open from URL → `Ouvrir depuis une URL`; open from archive → `Ouvrir depuis une archive`
- password → `mot de passe`
- pattern → `motif`; replacement → `remplacement`; rule → `règle`
- percent (Go To mode) → `pourcentage`
- pitch → `hauteur`
- play/pause → `Lecture/Pause`; the play button → `le bouton de lecture`; play (audio) → `lire`, never `jouer`
- read aloud → `lecture à voix haute`, not `à haute voix`; read aloud mode → `mode lecture à voix haute`; text mode → `mode texte`
- reading bar → `barre de lecture`; reading position → `position de lecture`
- reload → `Recharger`; restore → `restaurer`
- report a problem → `Signaler un problème`; report → `rapport`
- reveal file in folder → `Afficher le fichier dans le dossier`
- scan → `numériser`; a scan → `numérisation`; scanner → `scanner`; scanned page → `page numérisée`
- screen reader → `lecteur d'écran`
- seek forward/backward (audio) → `avancer`/`reculer dans l'audio`; seek amount → `saut audio`; never `rechercher`, which is find
- selection start → `début de la sélection`
- settings → `Paramètres`, never `Préférences`
- sign in, sign out → `se connecter`, `se déconnecter`; signed in as → `connecté en tant que`; account → `compte`
- sleep timer → `minuterie de veille`, not `minuterie de mise en veille`
- speech dictionary → `dictionnaire de parole`
- speech engine → `moteur de synthèse`; text to speech → `synthèse vocale`; voice → `voix`
- speech rate → `vitesse de parole`; rate (alone) → `vitesse`
- Start menu → `menu Démarrer`
- tab → `onglet`
- table of contents → `table des matières`
- update → `mise à jour`
- view (a note, the source, help) → `afficher`
- web view → `vue web`
- word wrap → `retour à la ligne automatique`
