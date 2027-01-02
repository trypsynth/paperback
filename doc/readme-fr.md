<!-- machine-translated from doc/readme.md (source-hash: d86cceecefa7505d; sections: dac496c9,e2725f20,105e592c,0866bac8,7e568c6e,022141e0,b7f93f8c,899c0816,b17aa0a9,0136544f,2671102b,7e5b8f6f,6c77e381,cc45f088,9e2ee66c,19306b0d,173d3ab6,2d4a0ff2,8de6fa85,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback - version 1.3

## Introduction

Paperback ouvre des livres électroniques, des documents et des livres audio, dans plus de trente formats. Chacun s'ouvre dans son propre onglet, et vous vous déplacez, recherchez et ajoutez des signets dans tous avec les mêmes commandes. Paperback peut aussi vous faire une lecture à voix haute, et numériser du papier pour le convertir en texte. Il fonctionne pleinement avec les lecteurs d'écran, et si vous lisez à l'écran, vous pouvez modifier la police, les couleurs et l'espacement.

Je l'ai créé parce qu'il me fallait une application différente pour chaque chose que je lisais. À l'université, mes professeurs envoyaient des fichiers PowerPoint et Word, mes PDF s'ouvraient dans un navigateur web, et mes propres livres étaient surtout des EPUB, qui exigeaient encore une autre application. Je suis aveugle, donc il fallait aussi apprendre à chaque fois un jeu de commandes différent. Un été, je me suis mis à bricoler pendant quelques jours pour faire quelque chose de mieux, et c'est devenu le lecteur que je voulais. Si un livre ne s'ouvre pas correctement avec Paperback, [envoyez-le-moi](https://paperback.dev/support), et je corrigerai le problème.

## Premiers pas

### Installer Paperback

Téléchargez Paperback depuis [paperback.dev/downloads](https://paperback.dev/downloads). Il est gratuit sous Windows 10 et versions ultérieures, macOS 15 et versions ultérieures, et sur la plupart des systèmes Linux.

* Sous Windows, exécutez le programme d'installation. Il demande si Paperback doit être votre application par défaut pour les livres EPUB et les PDF. Si Windows vous avertit qu'il ne reconnaît pas l'application, choisissez « Informations complémentaires », puis « Exécuter quand même ».
* Sous macOS, ouvrez le fichier `.dmg` et faites glisser Paperback dans votre dossier Applications.
* Sous Linux, téléchargez l'AppImage, rendez-la exécutable, puis lancez-la. La première fois, elle pose les mêmes questions que le programme d'installation de Windows.

Il existe également une version portable, que vous pouvez conserver sur une clé USB. Décompressez le fichier `.zip` sous Windows, ou le fichier `.tar.gz` sous Linux, puis lancez Paperback depuis ce dossier. Vos paramètres, vos positions de lecture et vos signets y sont tous conservés avec lui. Ne le placez pas dans Program Files, car Paperback ne peut pas y enregistrer quoi que ce soit.

### Ouvrir votre premier livre

Appuyez sur `Ctrl+O`, choisissez un fichier, puis commencez à lire avec les touches fléchées ou avec la commande de lecture continue de votre lecteur d'écran. Sur un Mac, utilisez `Cmd` partout où ce guide indique `Ctrl`, sauf indication contraire.

Paperback se souvient toujours de l'endroit où vous vous êtes arrêté et rouvre les documents ouverts au prochain démarrage. Si vous préférez qu'il démarre sans document, désactivez « Restaurer les documents précédemment ouverts au démarrage » dans l'onglet Général des Paramètres.

Vous pouvez ouvrir autant de documents que vous le souhaitez, chacun dans son propre onglet. `Ctrl+Tab` permet de passer de l'un à l'autre, et `Ctrl+R` affiche la liste de tous les documents que vous avez déjà ouverts.

### Dix touches à connaître en premier

Beaucoup de raccourcis de Paperback sont de simples lettres, comme ceux que votre lecteur d'écran utilise sur les pages web. Ces dix touches vous permettront de lire la plupart des livres, et les autres sont répertoriées dans [Raccourcis clavier](#keyboard-shortcuts) :

* `Ctrl+T` ouvre la table des matières.
* `H` va au titre suivant.
* `]` va à la section suivante, qui est le plus souvent le chapitre suivant dans un livre électronique.
* `K` va au lien suivant, et `Enter` l'active.
* `Alt+Left` (`Cmd+[` sur macOS) revient à l'endroit où vous étiez avant d'avoir suivi un lien ou d'avoir sauté ailleurs.
* `Ctrl+F` recherche du texte, et `F3` (`Cmd+G` sur macOS) relance la recherche.
* `=` indique où vous en êtes dans le livre.
* `Ctrl+Shift+B` ajoute un signet.
* `Ctrl+Space` (`Control+Space` sur macOS) lit le livre à voix haute, ou le lance s'il s'agit d'un livre audio.
* `Ctrl+F4` (`Cmd+W` sur macOS) ferme le livre.

Ajoutez `Shift` à une lettre pour aller dans l'autre sens. Pour les sections, c'est `[`.

Si vous entendez quelque chose comme « Aucun titre. », le livre n'en comporte pas. Beaucoup n'en ont pas.

Vous pouvez modifier tous les raccourcis de Paperback avec Personnaliser les raccourcis clavier, dans l'onglet Général des Paramètres.

## Se repérer dans l'interface

### Se déplacer par lettre

Ces lettres permettent d'aller à l'élément suivant du même type et, avec `Shift`, au précédent :

* `H` pour les titres, ou `1` à `6` pour les titres de ce niveau.
* `K` pour les liens.
* `P` pour les pages.
* `L` pour les listes, et `I` pour les éléments d'une liste.
* `T` pour les tableaux.
* `G` pour les images, et `F` pour les figures.
* `M` pour les formules.
* `S` pour les séparateurs.

`]` et `[` permettent d'aller à la section suivante et à la section précédente. Dans une liste ou un tableau, `,` vous fait passer après la fin de celui-ci, et `Shift+,` à son début.

Paperback s'arrête au dernier élément de chaque type. Si vous souhaitez qu'il reprenne depuis le début du document, activez « Navigation en boucle » dans l'onglet Lecture des Paramètres.

### Liens, tableaux et formules

`Enter` suit un lien et ouvre un tableau ou une formule dans une fenêtre distincte, où les commandes de tableau et de mathématiques de votre lecteur d'écran fonctionnent. Les liens web s'ouvrent dans votre navigateur.

`Alt+Left` (`Cmd+[` sur macOS) vous ramène en arrière après avoir suivi un lien, et `Alt+Right` (`Cmd+]` sur macOS) permet d'avancer de nouveau.

### La table des matières et la liste des éléments

`Ctrl+T` ouvre la table des matières, au niveau du chapitre où vous vous trouvez. Les documents HTML et Markdown n'en ont pas, donc Paperback en crée une à partir de leurs titres.

`F7` liste tous les titres, liens, pages, tableaux ou listes du document. Choisissez lesquels avec Afficher. C'est le moyen le plus rapide de trouver un lien lorsque vous vous souvenez seulement de ce qu'il disait.

### Aller à une page, une ligne ou un pourcentage

* `Ctrl+P` permet d'aller à une page.
* `Ctrl+G` (`Cmd+L` sur macOS) permet d'aller à une ligne.
* `Ctrl+Shift+G` (`Cmd+Shift+L` sur macOS) permet d'aller à un pourcentage.

Les numéros de page proviennent du document, si bien que de nombreux livres électroniques n'en ont aucun.

### Rechercher

`Ctrl+F` ouvre la boîte de dialogue Rechercher, et `F3` et `Shift+F3` (`Cmd+G` et `Cmd+Shift+G` sur macOS) permettent d'aller à l'occurrence suivante et à la précédente sans la rouvrir. Appuyez sur la flèche bas dans la zone de recherche pour retrouver vos recherches précédentes.

Rechercher tout liste chaque ligne contenant une occurrence. Choisissez-en une et appuyez sur `Enter` pour y aller.

Vous pouvez respecter la casse, rechercher des mots entiers ou utiliser une expression régulière. Paperback sélectionne ce qu'il trouve. Si vous préférez qu'il déplace seulement le curseur, désactivez « Surligner le texte trouvé » dans l'onglet Lecture des Paramètres.

### Sélection et copie

Tous les raccourcis de sélection habituels fonctionnent, et `F6` sélectionne un peu plus à chaque pression : le mot, puis la phrase, la ligne, le paragraphe, la page et enfin tout le document. `Shift+F6` revient en arrière d'une étape, et `Ctrl+F6` lit la sélection.

Pour un long passage, appuyez sur `Alt+F9` (`Cmd+F9` sur macOS) à l'endroit où il commence, allez jusqu'à l'endroit où il se termine, puis appuyez sur `Alt+F10` (`Cmd+F10` sur macOS) pour copier tout ce qui se trouve entre les deux.

## Signets et notes

### Définir un signet

Appuyez sur `Ctrl+Shift+B` pour placer un signet à l'endroit où vous vous trouvez. Si vous sélectionnez d'abord du texte, le signet couvre uniquement ce texte. Dans un livre audio sans texte, il conserve l'heure exacte.

Pour supprimer un signet, appuyez sur `B` ou `Shift+B` jusqu'à ce que vous l'atteigniez, puis appuyez de nouveau sur `Ctrl+Shift+B`. S'il se trouvait sur du texte sélectionné, supprimez-le depuis la liste des signets.

### Ajouter une note

`Ctrl+Shift+N` définit un signet avec une note associée. S'il existe déjà un signet à l'endroit où vous vous trouvez, une note lui est ajoutée, ou vous pouvez modifier celle qu'il contient. `Ctrl+Shift+W` (`Control+Shift+W` sur macOS) ouvre la note dans sa propre fenêtre, ce qui est pratique pour les notes longues.

### Y revenir

`B` et `Shift+B` permettent de parcourir vos signets, et `N` et `Shift+N` ceux qui ont une note. Paperback lit d'abord la note, puis la ligne où se trouve le signet.

`Ctrl+B` les répertorie tous, en commençant par le plus proche de vous. Appuyez sur `Enter` pour aller à l'un d'eux, ou sur `Delete` pour le supprimer. Vous pouvez également modifier les notes depuis cette liste. `Ctrl+Alt+B` ouvre la même liste avec uniquement les signets simples, et `Ctrl+Alt+M` avec uniquement les notes.

Un son est émis lorsque vous arrivez sur un signet, et un son différent pour une note. Sous Windows, un son peut également être émis dès qu'un signet se trouve n'importe où dans le mot, la ligne ou le paragraphe où vous vous êtes déplacé. Modifiez ce comportement, ou désactivez les sons, avec « Sons des signets et des notes » dans l'onglet Audio des Paramètres.

### Signets temporaires

Parfois, vous voulez simplement aller vérifier quelque chose sans perdre votre place, et un véritable signet paraît disproportionné. Appuyez sur `/` pour définir un signet temporaire, éloignez-vous autant que vous le souhaitez, puis appuyez sur `\` pour revenir directement. Vous en avez un par document, et il est toujours présent après le redémarrage de Paperback.

### Exportation et importation

`Ctrl+Shift+E` enregistre vos signets, vos notes et votre position de lecture dans un fichier `.paperback`, et `Ctrl+Shift+I` en importe un. Les applications pour téléphone utilisent les mêmes fichiers. S'il y en a un à côté d'un livre, portant le même nom, Paperback propose de l'importer lorsque vous ouvrez le livre. L'importation remplace les signets que vous avez déjà dans ce livre.

`Ctrl+Alt+E` enregistre vos signets et vos notes dans un fichier texte ou HTML, que vous pouvez lire ou envoyer à quelqu'un.

## Écoute

Paperback peut vous lire n'importe quel document à voix haute, et il lit aussi les livres audio. `Ctrl+Space` (`Control+Space` sur macOS) démarre et arrête les deux.

### Lecture à voix haute

Appuyez sur `Ctrl+Space`, et Paperback commence la lecture à partir du curseur. Cela fonctionne sous Windows et macOS, mais pas encore sous Linux.

Le curseur suit la lecture, et si vous le déplacez, la lecture continue à partir de là. Vous pouvez appuyer sur `H` ou utiliser Rechercher au milieu d'une phrase et simplement continuer à écouter.

* `'` passe au paragraphe suivant, et `;` revient au précédent.
* `Ctrl+Shift+.` accélère la lecture, et `Ctrl+Shift+,` la ralentit.
* `Ctrl+'` augmente le volume, et `Ctrl+;` le réduit.

Sous Windows, les boutons de lecture, de pause et de saut d'un casque ou d'un clavier fonctionnent également. La lecture s'arrête lorsque vous passez à un autre document.

### Choisir une voix

Les voix se trouvent dans le groupe Lecture à voix haute de l'onglet Audio des Paramètres, avec leur vitesse et leur hauteur. Écouter un échantillon vous permet d'entendre la voix que vous avez choisie. Vous pouvez également ajouter une pause allant jusqu'à une seconde après chaque paragraphe.

Sous Windows, il existe aussi une liste de moteurs :

* OneCore est le moteur par défaut et propose les voix fournies avec Windows.
* SAPI 5 propose la plupart des voix que vous avez achetées ou installées vous-même, y compris d'anciennes voix 32 bits. Si vous avez la même voix en 32 bits et en 64 bits, vous pouvez masquer celle en 32 bits.
* SAPI 4 propose de très anciens synthétiseurs, tels que Microsoft Sam. Il n'apparaît dans la liste que s'il est installé.

Pour donner à un livre sa propre voix, ouvrez les Paramètres pendant que vous êtes dans ce livre, choisissez la voix, puis cochez « Utiliser cette voix, cette vitesse et cette hauteur pour ce livre uniquement ».

### Le dictionnaire de parole

Si une voix se trompe régulièrement sur un mot, vous pouvez le corriger avec Dictionnaire de parole, dans l'onglet Audio des Paramètres. Choisissez Ajouter, saisissez le mot sous Motif, puis saisissez sa prononciation sous Remplacement. Les majuscules doivent correspondre. Si vous laissez le remplacement vide, le mot est ignoré.

Une règle peut s'appliquer à toutes les voix ou seulement à certaines d'entre elles. Quand l'option « Mots entiers uniquement » est cochée, une règle pour « Ann » ne touche pas « Annual ».

Les expressions régulières fonctionnent aussi. Réglez « S'applique à » sur « Paragraphes entiers », puis cochez « Expression régulière ». Dans le remplacement, `\1` correspond à ce que le premier groupe a capturé.

### Livres audio

Paperback lit les fichiers M4B, MP3, FLAC, Ogg, Opus, WAV et AIFF, les livres DAISY, ainsi que les fichiers zip contenant des fichiers MP3 ou M4B. Il se souvient du moment exact où vous vous êtes arrêté.

* `'` et `;` avancent et reculent de 10 secondes. `Shift+'` et `Shift+;` permettent de modifier cette valeur, de 5 secondes à une heure.
* `Ctrl+Shift+.` et `Ctrl+Shift+,` modifient la vitesse, de 0.5x à 4x. Elle est la même pour tous vos livres audio.
* `Ctrl+'` et `Ctrl+;` modifient le volume, de 10% à 200%. Chaque livre a le sien.
* `Ctrl+J` permet d'aller à un instant précis, par exemple `1:23:45`. Vous pouvez aussi saisir `+5:00` pour avancer de cinq minutes, ou `-5:00` pour reculer. Cela ne fonctionne pas dans certains livres DAISY, car ils n'indiquent pas la durée de leurs enregistrements.
* `=` indique où vous en êtes dans le livre, et `Shift+=` où vous en êtes dans le chapitre.

Certains livres DAISY contiennent le texte intégral en plus de l'enregistrement. Dans ce cas, le curseur suit la narration, et aller à un titre déplace l'enregistrement à cet endroit. Vous pouvez désactiver ce comportement avec « Sync caret to audio playback » dans l'onglet Audio des Paramètres.

Si l'avance ou le recul s'arrête à la fin d'un chapitre, activez « Seeking past the end of a chapter continues into the next », dans le même onglet.

### La minuterie de veille

`Ctrl+Shift+S` règle une minuterie de veille. Lorsque le délai est écoulé, Paperback enregistre votre position et se ferme. Appuyez de nouveau sur `Ctrl+Shift+S` pour l'annuler. La barre d'état indique le temps restant.

## Numérisation et OCR

L'OCR transforme une image de texte en texte que vous pouvez lire. Paperback utilise l'OCR intégré à Windows et macOS, qui reconnaît les langues que vous avez ajoutées dans les paramètres de votre système. Sous Linux, installez Tesseract et ses paquets de langues depuis votre gestionnaire de paquets.

### PDF numérisés

Certains PDF ne sont que des images de leurs pages. Paperback affiche « [Image only. Press enter to OCR.] » sur chacune d'elles, et appuyer sur `Enter` à cet endroit lit la page.

Pour toutes les lire, appuyez sur `Ctrl+Shift+O` pour OCR par lot et choisissez OCR. Vous pouvez plutôt indiquer une plage de pages. Les pages qui contiennent déjà du texte sont ignorées, sauf si vous cochez « Include text pages too ». Pour l'arrêter, appuyez de nouveau sur `Ctrl+Shift+O`.

Certains PDF contiennent un texte dénué de sens, souvent issu d'un mauvais OCR réalisé par quelqu'un d'autre. `Ctrl+Shift+R` relit la page où vous vous trouvez et remplace le texte existant. Cela fonctionne aussi dans les bandes dessinées.

Paperback enregistre le texte qu'il reconnaît, et celui-ci est toujours présent la prochaine fois que vous ouvrez le document.

### Texte dans les images

Appuyez sur `Enter` sur une image pour lire le texte qu'elle contient. Si l'image est aussi un lien, `Enter` suit le lien, et le menu contextuel (`Shift+F10`) contient la commande permettant de la lire. Le même menu enregistre l'image dans un fichier.

### Numériser du papier

Fichier > Numériser un document numérise du papier avec votre scanner et l'ouvre comme un document. Paperback énonce chaque étape à voix haute, et la fenêtre propre au scanner ne s'ouvre jamais.

Tout scanner qui fonctionne dans l'application de numérisation de votre système devrait fonctionner ici, y compris les scanners en réseau. Sous Linux, installez `sane-utils`, ainsi que `sane-airscan` pour les scanners en réseau.

La première fois, Paperback recherche les scanners et les affiche dans une liste. Ensuite, il utilise celui que vous avez utilisé en dernier. Rechercher d'autres scanners relance la recherche. Vous pouvez choisir :

* Source : la vitre du scanner, ou une face ou les deux faces de chaque feuille dans le chargeur de documents.
* Couleur : niveaux de gris ou couleur. L'OCR lit les deux aussi bien, et les fichiers en niveaux de gris sont trois fois plus petits.
* Résolution : 300 DPI est idéal pour l'OCR.
* Ignorer les pages vides : cette option est destinée au chargeur de documents, et elle est désactivée par défaut. Une page ne comportant qu'une signature discrète peut sembler vide.

Paperback retient ces choix pour chaque scanner.

### Utilisation du scanner à plat

Posez une page face vers le bas sur la vitre et choisissez Numériser. Paperback la lit, l'ouvre comme un document et vous indique ce qu'il a obtenu, par exemple « Page 1: 245 words. » Le focus se place ensuite sur Numériser la page suivante, sous le texte. Posez la page suivante et appuyez sur `Enter`, ou appuyez sur `Shift+Tab` pour lire ce que vous avez obtenu jusqu'ici.

Si une page semble vide, elle est probablement placée du mauvais côté. Retournez-la et choisissez Renumériser, ou choisissez Ignorer pour l'omettre. Si une page contient très peu de texte, ou si son texte dépasse du bord, elle n'est probablement pas droite, et Paperback propose aussi Renumériser dans ce cas.

### Utiliser le chargeur de documents

Chargez vos pages et choisissez Numériser. Le document s'ouvre dès que la première page a été lue, et vous pouvez commencer à lire pendant que les autres sont numérisées. Les nouvelles pages sont ajoutées à la fin et ne vous déplacent pas. Lorsque le chargeur est vide, Paperback indique combien de pages il a numérisées et lesquelles ont posé problème. Pour en ajouter d'autres, chargez-les, appuyez sur `Tab` pour accéder à Numériser plus sous le texte, puis appuyez sur `Enter`. Arrêter se trouve au même endroit pendant la numérisation des pages.

Les pages qui étaient à l'envers ou de côté sont remises à l'endroit, qu'elles proviennent de la vitre ou du chargeur.

Lorsque « Ignorer les pages vides » est activée, une page comportant de l'encre est toujours conservée, même si l'OCR ne parvient pas à la lire. Les photos et l'écriture manuscrite sont conservées. Sans cette option, les pages vides sont conservées, et Paperback vous indique lesquelles c'étaient.

Vous ne pouvez pas enregistrer ni fermer une numérisation tant que sa dernière page n'a pas été lue.

### Ajouter des pages plus tard

Tout document que vous avez numérisé avec Paperback comporte un bouton Numériser plus sous son texte, même s'il a été enregistré puis rouvert. Vous pouvez ainsi garder tout un tas de courrier dans un seul document. Les pages ajoutées à une numérisation enregistrée sont enregistrées au fur et à mesure de leur numérisation.

Fichier > Numériser d'autres pages fait la même chose depuis n'importe quel endroit du document. Cette commande n'a pas de raccourci tant que vous ne lui en attribuez pas un avec Personnaliser les raccourcis clavier, dans l'onglet Général des Paramètres.

### Enregistrer une numérisation

Fichier > Enregistrer la numérisation sous, ou Enregistrer sous le texte, enregistre une archive de bande dessinée (`.cbz`) des pages, avec leur texte à l'intérieur. Paperback l'ouvre sur n'importe quel ordinateur sans relancer l'OCR, et les autres lecteurs de bandes dessinées affichent les pages.

Vous pouvez aussi enregistrer un PDF, ou un JPEG de chaque page, pour l'imprimer ou l'envoyer à quelqu'un. Ceux-ci ne contiennent que les images et non le texte, donc Paperback considère toujours la numérisation comme non enregistrée. Pour le texte seul, utilisez Fichier > Exporter.

Paperback demande une confirmation avant de fermer une numérisation que vous n'avez pas enregistrée. Si vous quittez avec une numérisation ouverte, ou si Paperback plante, la numérisation est toujours là au prochain démarrage.

## Livres braille

Paperback ouvre les fichiers BRF, PEF, eBraille et BES, ainsi que les livres braille de BARD, et les rétro-traduit en imprimé. Ils fonctionnent avec la synthèse vocale, Rechercher et tout le reste, comme n'importe quel autre livre.

Les fichiers BRF en anglais n'indiquent pas s'ils sont en EBAE ou en UEB, donc Paperback le déduit du texte. S'il se trompe pour un livre, choisissez le bon code dans Affichage > Code braille. Pour les autres langues, choisissez le code sous « Code braille des livres BRF et PEF » dans l'onglet Documents des Paramètres. Les livres eBraille et BARD indiquent eux-mêmes leur code.

Les livres japonais ressortent en kana, car le braille n'enregistre pas les kanji.

Si vous lisez sur un afficheur braille, activez « Conserver les livres braille en braille, pour les lire sur un afficheur braille » dans l'onglet Documents. Vous obtenez alors le braille tel qu'il a été écrit.

## Modifier l'apparence des livres

Tout se trouve dans l'onglet Apparence des Paramètres :

* Police, avec sa taille et sa couleur. Choisir la police ouvre la fenêtre de police de votre système.
* Couleur d'arrière-plan. Utiliser la couleur du papier donne un blanc cassé chaleureux, ou un noir chaleureux presque pur si votre texte est clair.
* Retour à la ligne automatique, que vous pouvez aussi activer et désactiver avec `Ctrl+Alt+W`.
* Limiter la longueur des lignes maintient les lignes à environ le nombre de caractères que vous choisissez, de 20 à 200. Le retour à la ligne automatique doit être activé. Votre lecteur d'écran lit aussi les lignes plus courtes.
* Espacement des lignes, des paragraphes et des lettres.
* Alignement du texte.

`F11` (`Control+Cmd+F` sur macOS) active le plein écran.

## Modifier la façon dont les documents sont lus

### PDF dont la lecture se fait dans le désordre

Un PDF peut stocker son texte dans n'importe quel ordre, et certains placent la deuxième colonne au milieu de la première. Ouvrez Affichage > Mise en page et essayez ceci :

* Automatique suit l'ordre donné par le PDF et réunit ses lignes en paragraphes. C'est le réglage par défaut.
* Par colonnes ignore cet ordre et détermine les colonnes d'après l'emplacement du texte sur la page.
* Par colonnes, chaque ligne séparément fait la même chose, sans réunir les lignes. C'est idéal pour la poésie et le code.
* Chaque ligne séparément, dans l'ordre du document suit l'ordre du PDF sans réunir les lignes.

Paperback mémorise votre choix pour ce document. Pour le modifier pour tous les documents, utilisez l'onglet Documents des Paramètres. Les fichiers XPS fonctionnent de la même manière.

Paperback supprime également les en-têtes et pieds de page qui se répètent sur chaque page. Si cela retire un élément dont vous aviez besoin, désactivez « Remove repeated page headers and footers » dans l'onglet Documents.

### Fichiers texte pleins de mauvaises lettres

Un ancien fichier texte peut ne pas indiquer quel encodage de caractères il utilise, et Paperback devine parfois de travers. Choisissez le bon dans Affichage > Rouvrir avec un encodage, et Paperback le mémorise pour ce fichier. Cela fonctionne pour le texte brut, HTML, Markdown et reStructuredText.

### Lignes vides dans les fichiers texte

Lorsqu'un fichier TXT ou RTF contient plusieurs lignes vides d'affilée, Paperback n'en affiche qu'une. Pour n'en afficher aucune, activez l'option « Supprimer les lignes vides des documents TXT et RTF » dans l'onglet Documents. Laissez-la désactivée pour les livres dont les lignes sont coupées à une largeur fixe, comme ceux du Projet Gutenberg, où une ligne vide marque la fin d'un paragraphe.

### Mathématiques

« Afficher les mathématiques sous forme de » dans l'onglet Documents des Paramètres permet de choisir comment les formules sont écrites dans le texte : AsciiMath (`x^2 + 1/2`), mots simples, Braille Nemeth ou Braille anglais unifié. La lecture à voix haute les prononce toujours en mots. `Enter` sur une formule l'ouvre pour les commandes mathématiques propres à votre lecteur d'écran.

Paperback lit comme des mathématiques le texte placé entre des signes dollar dans Markdown. Si vos fichiers utilisent des signes dollar pour des prix, désactivez cette option dans le même onglet.

### Liens, images et tableaux

Ces options se trouvent aussi dans l'onglet Documents :

* « Mark links in the text » est ce qui fait dire « lien » à votre lecteur d'écran. Cette option est activée par défaut, sous Windows et macOS.
* « Hide images and figures » retire du texte les images et leurs descriptions. Les pages numérisées et les bandes dessinées conservent les leurs.
* « Render tables inline » place le texte d'un tableau dans le document. Désactivez-la pour obtenir à la place un lien vers chaque tableau.

### Livres comportant plusieurs versions

Certains livres EPUB contiennent plusieurs versions d'un même texte, par exemple l'original et une traduction. `F8` permet d'aller à la version suivante, et `Shift+F8` à la version précédente. Vous restez au passage que vous étiez en train de lire, et Paperback indique de quelle version il s'agit.

`Ctrl+F8` (`Cmd+F8` sur macOS) affiche la liste des versions. Décochez-en une, et `F8` l'ignorera dans ce livre.

Paperback ouvre un livre dans la version marquée pour votre langue, ou à défaut dans la première. Une fois que vous avez choisi une version, il ouvre le livre dans celle-ci.

### Fichiers qui changent et fichiers provenant du web

Si un fichier change alors que vous l'avez ouvert, Paperback le relit et conserve votre position. Vous pouvez désactiver ce comportement dans l'onglet Général des Paramètres, et appuyer sur `F5` pour le faire vous-même.

`Ctrl+L` (`Cmd+Option+O` sur macOS) ouvre un document depuis un lien web. `F5` le télécharge de nouveau. Au démarrage, Paperback télécharge de nouveau ceux que vous aviez ouverts s'ils faisaient 2 Mo ou moins.

### Le document original

`Ctrl+Shift+V` ouvre ce que vous lisez dans la Vue web, une petite fenêtre de navigateur. `Escape` la ferme. `Ctrl+U` ouvre la source du document dans un nouvel onglet.

## Exportation

`Ctrl+E` exporte le document en texte brut. Fichier > Exporter propose également HTML et Markdown, qui conservent les titres, les liens et les listes. Outils > Exporter la sélection exporte uniquement le texte que vous avez sélectionné, dans l'un de ces trois formats.

Pour convertir beaucoup de fichiers à la fois, utilisez [pb](#pb-the-command-line-tool).

## Scribe for Documents

Scribe for Documents est le service en ligne de Pneuma Solutions pour rendre les documents accessibles. Il lit les pages numérisées et décrit les images. Un compte est nécessaire, et chaque page que vous convertissez utilise l'une de vos pages Scribe. Paperback fonctionne avec ce service sous Windows et macOS.

### Connexion

Choisissez Se connecter dans l'onglet Scribe des Paramètres, connectez-vous dans votre navigateur, puis revenez à Paperback. L'onglet indique alors le nombre de pages qu'il vous reste et contient les paramètres de votre compte pour les nouvelles conversions, comme la langue, la voix et la table braille. Ils sont partagés avec le site web de Scribe.

### Convertir un document

Services > Scribe > Convertir le document convertit le document ouvert, ou un autre que vous choisissez. Paperback vous indique combien de pages il utilisera avant de commencer. Si vous n'en avez pas assez, Scribe convertit un aperçu gratuit des premières pages.

Vous pouvez commencer à lire pendant que le reste est en cours de conversion. Pour un PDF, la barre d'état indique l'avancement.

### Vos documents Scribe

Services > Scribe > Mes documents répertorie tout le contenu de votre compte. Vous pouvez ouvrir un document, le placer dans la corbeille ou l'enregistrer au format EPUB, Word, PDF, HTML, braille, DAISY, MP3 ou MOBI. La création du fichier peut prendre un certain temps. Si vous annulez, Scribe poursuit le travail, et choisir de nouveau Enregistrer sous le récupère.

Une conversion reste dans votre compte Scribe, et Paperback n'en conserve aucune copie. Enregistrez-la en tant que fichier si vous voulez y conserver votre position de lecture et vos signets. Scribe supprime définitivement les documents de la corbeille après 7 jours.

## iPhone, iPad et Android

Paperback est disponible sur l'App Store pour iPhone et iPad (iOS 17 et versions ultérieures) et sur Google Play pour Android (7 et versions ultérieures). Il ouvre les mêmes formats que sur un ordinateur.

### Ouvrir un livre

Appuyez sur Ouvrir un livre, ou ouvrez un fichier depuis une autre application et choisissez Paperback. Si vous n'avez pas de livre sous la main, Essayer un livre d'exemple ouvre une version illustrée d'*Alice au pays des merveilles*.

Appuyez longuement sur Ouvrir un livre, ou utilisez ses actions du lecteur d'écran, pour importer et exporter des fichiers `.paperback`. Documents récents s'y trouve aussi sur iOS, et Android dispose d'une commande pour ouvrir un lien web.

Android dispose également de son propre navigateur de fichiers, que vous pouvez activer dans les Paramètres. Il nécessite l'autorisation d'accès à tous les fichiers et ouvre les gros fichiers sans les copier au préalable.

### Écouter et lire

Le commutateur situé sous les onglets propose deux choix. Dans Lire, vous lisez le texte avec votre lecteur d'écran, ou à l'œil. Dans Écouter, Paperback vous fait la lecture, et continue en arrière-plan et lorsque l'écran est verrouillé. Les livres audio lisent leur propre enregistrement dans Écouter.

Écouter affiche le chapitre dans lequel vous vous trouvez et un curseur Progression du livre, qui permet de parcourir le livre d'un pour cent à la fois. Sur Android, Show Chapter Progress ajoute votre avancement dans le chapitre.

### La barre de lecture

La barre située en bas de l'écran contient :

* L'unité de déplacement, comme le paragraphe, le titre ou la page. Balayez vers le haut ou vers le bas dessus pour la changer.
* Précédent, lecture et suivant.
* La vitesse de parole. Balayez vers le haut ou vers le bas pour la modifier.

Vous pouvez aussi balayer vers le haut ou vers le bas sur le bouton de lecture pour vous déplacer. Si vous le faites tout le temps, activez « Hide previous and next buttons » dans les Paramètres. « Swipe up moves forward » change le sens des balayages.

### Signets et notes

Le bouton de signet en haut place un signet sur votre paragraphe, ou retire celui qu'il porte. Dans un livre audio sans texte, il conserve l'instant exact. Appuyez longuement dessus, ou utilisez ses actions du lecteur d'écran, pour écrire une note ou ouvrir la liste des signets.

Dans Lire, chaque paragraphe dispose d'actions du lecteur d'écran pour son signet et sa note. Sur iOS, le rotor de VoiceOver propose aussi Signets. Dans Écouter, la note d'un paragraphe s'affiche en dessous, et vous appuyez dessus pour la modifier.

Balayez un signet de la liste sur iOS, ou appuyez longuement dessus sur Android, pour modifier sa note ou le supprimer. Les actions du lecteur d'écran font la même chose.

Dès qu'un livre contient des signets, vous pouvez vous déplacer de signet en signet sur la barre de lecture.

### Versions d'un livre

Vous pouvez passer d'une version à l'autre d'un livre qui en compte plusieurs. Vous restez au passage que vous étiez en train de lire.

* Pour choisir dans une liste, sélectionnez Versions dans Plus d'options. Appuyez-y sur Modifier pour désactiver une version. Les gestes de balayage la sautent alors dans ce livre, mais vous pouvez toujours la choisir dans la liste.
* Dans Écouter, la version se trouve juste au-dessus du curseur Progression du livre. Balayez vers le haut ou vers le bas dessus pour la changer, ou appuyez deux fois dessus pour afficher la liste.
* Dans Lire sur iOS, faites un balayage rapide vers la gauche avec trois doigts pour la version suivante, et vers la droite pour la version précédente. VoiceOver indique de quelle version il s'agit.

### Plus d'options

Ce menu contient tout le reste :

* Table des matières s'ouvre au chapitre que vous lisez.
* Versions répertorie les versions d'un livre qui en compte plusieurs.
* Éléments répertorie les titres ou les liens du document.
* Rechercher fonctionne comme sur un ordinateur. Après une recherche dans Écouter, vous pouvez aussi vous déplacer d'occurrence en occurrence sur la barre de lecture. Paperback s'arrête après la lecture d'une occurrence, sauf si vous désactivez « Stop reading after search matches » dans Paramètres.
* Aller à permet de sauter à une ligne, à une page ou à un pourcentage.
* Documents récents répertorie tout ce que vous avez ouvert. Si vous avez déplacé un fichier, utilisez Localiser pour le retrouver.
* Informations sur le document indique le titre, l'auteur, votre progression et le nombre de mots.
* Exporter enregistre le document en texte brut, en HTML ou en Markdown.
* Minuterie de veille arrête la lecture après la durée que vous choisissez. Ouvrez-la de nouveau pour voir le temps restant ou pour l'annuler.
* Speech for This Book, sur iOS, donne à ce livre sa propre voix, sa propre vitesse ou sa propre hauteur.
* Rouvrir avec un encodage, sur Android, corrige les fichiers texte dont les caractères sont incorrects.

Pour fermer tous les documents sur iOS, appuyez longuement sur un onglet. Sur Android, Fermer tout se trouve dans ce menu.

### Paramètres sur téléphone

Les voix, la vitesse de parole, la hauteur, la pause entre les paragraphes et le dictionnaire de parole se trouvent dans la section synthèse vocale. Android y propose aussi un choix de moteur de synthèse.

Lisibilité comprend la taille du texte, l'espacement, l'alignement, une police à empattements, le texte à contraste élevé et Page papier, un arrière-plan chaud activé par défaut. iOS peut aussi être réglé sur clair ou sombre.

Vous pouvez également modifier la mise en page des PDF, la façon dont les formules mathématiques sont écrites et le masquage des images. Ces options fonctionnent comme [sur un ordinateur](#changing-how-documents-are-read).

### Claviers et casques

Si vous connectez un clavier, les lettres de déplacement et les raccourcis pour les signets, Rechercher, Aller à, la table des matières et la minuterie de veille sont les mêmes que sur un ordinateur. Utilisez `Cmd` à la place de `Ctrl` sur iOS. `Space` lance la lecture et la met en pause. `F8` et `Shift+F8` permettent d'aller à la version suivante et à la version précédente d'un livre, et sur Android `Ctrl+F8` répertorie les versions. Sur iOS, les lettres ne fonctionnent que si la navigation rapide par lettre unique de VoiceOver est désactivée.

Sur Android, appuyez une fois sur le bouton de votre casque pour lancer la lecture ou la mettre en pause, deux fois pour avancer et trois fois pour revenir en arrière.

## Types de fichiers actuellement pris en charge

Paperback prend en charge les formats et extensions suivants :

* Fichiers audio (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`), divisés en chapitres lorsqu'un fichier FLAC, Ogg ou Opus en contient
* Livres braille BARD de la National Library Service, lus comme un seul livre de tous leurs volumes, rétro-traduits avec le code braille nommé dans leur paquet (le `.zip` téléchargé par BARD, ou son `.bopf` une fois décompressé)
* Fichiers Prêt braille et livres au format Portable Embosser Format, rétro-traduits en imprimé avec la table braille que vous choisissez (`.brf`, et `.brl` de Duxbury et MicroBraille, `.pef`). Un livre en anglais est lu dans le code dans lequel il est écrit, EBAE ou UEB, même lorsque votre table est l'autre, car le fichier n'indique pas lequel. Affichage > Code braille définit manuellement le code pour un seul livre.
* Fichiers braille japonais de BES et des éditeurs qui l'écrivent, rétro-traduits en kana avec le traducteur de braille japonais de [MOMO](https://github.com/ji6czd/momo) (`.bes`, `.bet`). Les kanji ne peuvent pas être restitués, car la transcription d'un texte en braille ne conserve que sa lecture. Les lignes que le transcripteur a marquées comme des titres sont aussi des titres dans Paperback et forment la table des matières.
* Archives de bandes dessinées (`.cbz`, `.cbr`)
* Fichiers d'aide CHM (`.chm`)
* Livres DAISY (`.opf`, `.zip`)
* Livres eBraille, lus en caractères d'imprimerie s'ils les incluent, sinon rétro-traduits avec le code braille qu'ils nomment (`.ebrl`, ou le `.opf` d'un qui n'est pas compressé)
* Livres EPUB (`.epub`, ou le `.opf` d'un qui n'est pas compressé)
* Livres FB2 (`.fb2`)
* Manuels GNU Info (`.info`, compressés ou non, et manuels divisés ouverts à partir de n'importe quelle partie)
* Documents HTML (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Livres Kurzweil 1000, avec leurs signets comme table des matières, leurs liens et leurs notes textuelles (`.kes`)
* Pages de manuel, à la fois `man` et BSD `mdoc` (`.1` à `.9`, `.man`, `.roff`, et les formes compressées de chacun)
* Documents Markdown (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Documents Microsoft Word (`.docx`, `.docm`, `.doc`)
* Livres audio M4B (`.m4b`)
* Livres MOBI/Kindle (`.mobi`, `.azw`, `.azw3`)
* Livres audio MP3 (`.mp3`)
* Présentations OpenDocument (`.odp`, `.fodp`)
* Fichiers texte OpenDocument (`.odt`, `.fodt`)
* Fichiers et livres d'aide OS/2, avec leurs images (`.inf`, `.hlp`)
* Documents PDF (`.pdf`)
* Fichiers d'aide Qt, la documentation que Qt Assistant et Qt Creator lisent, comme celle de Qt et CMake (`.qch`)
* Livres QRead, les copies que QRead a enregistrées de chaque livre qu'il a ouvert (`.qrd`)
* Présentations PowerPoint (`.pptx`, `.pptm`, `.ppt`)
* Archives RAR de livres, qui s'ouvrent comme le fait un zip, avec une liste à choisir quand l'une en contient plusieurs (`.rar`)
* Documents reStructuredText (`.rst`, `.rest`)
* Documents RTF (`.rtf`)
* Documents Windows Write (`.wri`)
* Fichiers WinHelp (`.hlp`)
* Documents XPS et OpenXPS (`.xps`, `.oxps`)
* Fichiers texte brut et fichiers journaux (`.txt`, `.log`)

## Raccourcis clavier

Vous pouvez tous les modifier avec Personnaliser les raccourcis clavier, dans l'onglet Général des Paramètres. Sur un Mac, utilisez `Cmd` à la place de `Ctrl`, sauf lorsqu'une autre touche est indiquée.

La ponctuation est désignée d'après les touches d'un clavier américain. Sur une autre disposition, appuyez sur la touche située au même endroit. Sur un clavier hongrois, par exemple, la touche marquée `é` fonctionne comme `;`.

Un raccourci fonctionne depuis n'importe quel programme sous Windows et Linux : `Ctrl+Alt+P` affiche ou masque Paperback. Vous pouvez le modifier dans l'onglet À l'échelle du système de Personnaliser les raccourcis clavier.

### Fichier

* `Ctrl+O` : Ouvrir un document.
* `Ctrl+L` (`Cmd+Option+O` sur macOS) : Ouvrir un document depuis un lien web.
* `Ctrl+F4` (`Cmd+W` sur macOS) : Fermer le document.
* `Ctrl+Shift+F4` (`Cmd+Shift+W` sur macOS) : Fermer tous les documents.
* `Ctrl+Shift+T` : Rouvrir le dernier document fermé.
* `Ctrl+R` : Lister tous les documents que vous avez ouverts.
* `Ctrl+Shift+C` : Afficher le fichier dans son dossier.
* `Ctrl+E` : Exporter en texte brut.
* `Ctrl+Shift+E` : Exporter les signets, les notes et la position de lecture vers un fichier `.paperback`.
* `Ctrl+Shift+I` : Importer un fichier `.paperback`.
* `Ctrl+Alt+E` : Exporter les signets et les notes en texte ou en HTML.
* `Ctrl+Q` : Quitter.

Numériser un document, Enregistrer la numérisation sous, ainsi que l'exportation en HTML et en Markdown n'ont pas de raccourci tant que vous ne leur en attribuez pas.

### Modifier

* `Ctrl+F` : Rechercher.
* `F3` (`Cmd+G` sur macOS) : Rechercher le suivant.
* `Shift+F3` (`Cmd+Shift+G` sur macOS) : Rechercher le précédent.
* `F6` : Sélectionner davantage : mot, phrase, ligne, paragraphe, page, puis le document entier. macOS et Linux ignorent la ligne.
* `Shift+F6` : Sélectionner moins.
* `Ctrl+F6` : Lire la sélection.
* `Alt+F9` (`Cmd+F9` sur macOS) : Marquer le début d'une sélection.
* `Alt+F10` (`Cmd+F10` sur macOS) : Copier depuis la marque jusqu'au curseur.
* `Alt+Shift+F9` (`Cmd+Shift+F9` sur macOS) : Revenir à la marque.

### Affichage

* `F5` : Recharger le document.
* `F8` / `Shift+F8` : Version suivante ou précédente d'un livre qui en contient plusieurs.
* `Ctrl+F8` (`Cmd+F8` sur macOS) : Lister les versions du livre.
* `Ctrl+Alt+W` : Activer ou désactiver le retour à la ligne automatique.
* `F11` (`Control+Cmd+F` sur macOS) : Plein écran.
* `Ctrl+Shift+V` : Ouvrir dans la vue web.
* `Ctrl+U` : Afficher la source.

### Aller

Ajoutez `Shift` aux lettres et aux chiffres pour aller à l'élément précédent.

* `Ctrl+T` : Table des matières.
* `F7` : Liste des éléments.
* `Ctrl+G` (`Cmd+L` sur macOS) : Aller à une ligne.
* `Ctrl+Shift+G` (`Cmd+Shift+L` sur macOS) : Aller à un pourcentage.
* `Ctrl+P` : Aller à une page.
* `=` : Indiquer l'avancement dans le document, ainsi que la page ou le temps.
* `Alt+Left` (`Cmd+[` sur macOS) : Retour.
* `Alt+Right` (`Cmd+]` sur macOS) : Avancer.
* `[` et `]` : Section précédente et suivante.
* `H` : Titre suivant.
* `1` à `6` : Titre suivant à ce niveau.
* `P` : Page suivante.
* `K` : Lien suivant.
* `L` : Liste suivante.
* `I` : Élément de liste suivant.
* `T` : Tableau suivant.
* `G` : Image suivante.
* `F` : Figure suivante.
* `M` : Formule suivante.
* `S` : Séparateur suivant.
* `,` : Aller après la fin d'une liste ou d'un tableau. `Shift+,` va à son début.

### Signets

* `Ctrl+Shift+B` : Ajouter ou supprimer un signet.
* `Ctrl+Shift+N` : Ajouter ou modifier une note.
* `Ctrl+Shift+W` (`Control+Shift+W` sur macOS) : Lire la note dans sa propre fenêtre.
* `B` et `Shift+B` : Signet suivant et précédent.
* `N` et `Shift+N` : Note suivante et précédente.
* `Ctrl+B` : Lister les signets et les notes.
* `Ctrl+Alt+B` : Lister uniquement les signets.
* `Ctrl+Alt+M` : Lister uniquement les notes.
* `/` : Définir votre signet temporaire.
* `\` : Aller à votre signet temporaire.

### Audio

* `Ctrl+Space` (`Control+Space` sur macOS) : Lecture ou pause.
* `'` et `;` : Avancer et reculer dans l'audio.
* `Shift+'` et `Shift+;` : Avancer ou reculer de plus ou moins à chaque fois.
* `Ctrl+Shift+.` et `Ctrl+Shift+,` : Plus rapide et plus lent.
* `Ctrl+'` et `Ctrl+;` : Plus fort et moins fort.
* `Ctrl+J` : Aller à un moment précis d'un livre audio.
* `Shift+=` : Annoncer l'avancement dans le chapitre et ce qu'il reste à lire.

### Outils et aide

* `Ctrl+W` (`Control+W` sur macOS) : Nombre de mots et temps de lecture, pour la sélection s'il y en a une.
* `Ctrl+I` : Informations sur le document.
* `Ctrl+Shift+O` : OCR par lot.
* `Ctrl+Shift+R` : Reconnaître la page actuelle avec l'OCR.
* `Ctrl+Shift+S` : Définir ou annuler la minuterie de veille.
* `Ctrl+,` : Paramètres.
* `F1` : Ouvrir ce manuel dans votre navigateur.
* `Shift+F1` : Ouvrir ce manuel dans Paperback.
* `Ctrl+Shift+U` : Rechercher des mises à jour.
* `Ctrl+D` : Faire un don.
* `Ctrl+F1` : À propos de Paperback.

### Onglets et document

* `Ctrl+Tab` et `Ctrl+Shift+Tab` : Document suivant et précédent.
* `Ctrl+1` à `Ctrl+9` : Aller à l'un des neuf premiers documents.
* `Delete`, sur la rangée d'onglets : Fermer ce document.
* `Enter` ou `Space` : Suivre un lien, ou ouvrir un tableau ou une formule.
* `Enter` sur une page numérisée ou une image : Lire son texte avec l'OCR.
* `Shift+F10` : Ouvrir le menu contextuel.

## Paramètres

Appuyez sur `Ctrl+,` pour ouvrir les Paramètres. Sur macOS, les modifications s'appliquent au fur et à mesure. Partout ailleurs, elles s'appliquent lorsque vous appuyez sur OK.

### Général

* « Restaurer les documents précédemment ouverts au démarrage » est activé par défaut.
* « Recharger automatiquement les documents modifiés » est activé par défaut.
* « Nombre de documents récents à afficher » correspond au nombre de documents présents dans le menu Documents récents. Tout afficher, dans ce menu, les affiche toujours tous.
* « Démarrer en plein écran » ouvre la fenêtre de Paperback en taille maximale.
* « Réduire dans la zone de notification » est réservé à Windows.
* « Rechercher les mises à jour au démarrage », ainsi que le délai d'attente avant de redemander si vous refusez.
* « Langue » est la langue de Paperback lui-même.
* Personnaliser les raccourcis clavier.

### Lecture

* « Afficher le menu Aller compact » place les commandes pour les titres, les liens, etc. dans des sous-menus. Désactivez-le pour les avoir toutes dans un seul long menu.
* « Navigation en boucle » repart de l'autre extrémité lorsqu'il n'y a plus de titres, de liens, etc.
* « Aller au début de la ligne » place le curseur au début de chaque ligne sur laquelle vous vous déplacez avec les flèches. Cette option est destinée à Windows.
* « Surligner le texte trouvé » sélectionne ce que Rechercher trouve.
* « Développer la sélection à partir de la position d'origine du curseur » fait que chaque appui sur `F6` part de l'endroit où se trouvait le curseur, et non de ce qui est déjà sélectionné.
* « Vitesse de lecture (mots par minute) » sert au temps de lecture affiché dans Nombre de mots.

### Audio

Le chapitre [Écoute](#listening) présente les voix et le dictionnaire de parole.

* « Sons des signets et des notes » permet de choisir quand ils sont lus.
* « Synchroniser le curseur avec la lecture audio » déplace le curseur en même temps que la narration.
* « Saut audio » correspond à la durée de saut de `'` et `;` dans les livres audio.
* « Le saut au-delà de la fin d'un chapitre se poursuit dans le suivant ».

### Apparence et documents

Voir [Modifier l'apparence des livres](#changing-how-books-look), [Modifier la façon dont les documents sont lus](#changing-how-documents-are-read) et [Livres en braille](#braille-books).

### Scribe

Voir [Scribe for Documents](#scribe-for-documents). Cet onglet est disponible sous Windows et macOS.

### Avancé

* « Update Channel » peut être Stable ou Développement. Développement vous donne chaque modification dès que je l'apporte, bogues compris.
* « Niveau de journalisation » correspond à la quantité d'informations que Paperback écrit dans son journal. Laissez-le sur Débogage, car c'est ce qui m'aide à corriger un problème que vous signalez.

## pb, l'outil en ligne de commande

`pb` convertit tout document que Paperback peut ouvrir en texte brut, en HTML ou en Markdown. Il est fourni avec Paperback. Sous Windows, le programme d'installation peut l'ajouter à votre `PATH`. Sous Linux, la boîte de dialogue de configuration s'en charge.

Cette commande affiche un livre sous forme de texte :

```
pb book.epub
```

Cette commande convertit tous les PDF d'un dossier en Markdown et place les résultats dans un dossier nommé `out` :

```
pb *.pdf --format markdown --output-dir out
```

Voici les options que vous êtes le plus susceptible d'utiliser, et `pb --help` donne les autres :

* `-f` ou `--format` : `text`, `html` ou `markdown`.
* `-o` ou `--output` : le fichier à écrire, pour un seul document.
* `--output-dir` : le dossier dans lequel écrire, pour plusieurs documents.
* `--force` : remplace les fichiers déjà présents.
* `--files-from` : convertit les documents listés dans un fichier.
* `--pages`, `--lines` ou `--percent` : ne convertit qu'une partie, par exemple `--pages 5-10,55`.
* `--ocr-image-pages` : lit les pages numérisées avec l'OCR.
* `--layout` : la manière de lire les pages PDF : `automatic`, `columns`, `lines` ou `drawn-lines`.
* `--metadata` : affiche le titre, l'auteur, etc.
* `--password` : le mot de passe du document.
* `--no-prompt` : ne s'arrête jamais pour demander un mot de passe. Cette option est destinée aux scripts.
* `--list-formats` : liste tous les formats que `pb` peut lire.

Vous pouvez également lui fournir des liens web. Mettez entre guillemets un lien contenant `?` ou `&`.

## En cas de problème

### Signaler un problème

Choisissez Signaler un problème dans le menu Aide, puis décrivez ce que vous faisiez au moment où il s'est produit. Paperback envoie son journal, sauf si vous décochez « Inclure le journal », et Aperçu vous montre tout ce qui sera envoyé. Ajoutez votre adresse e-mail si vous souhaitez une réponse. Si Paperback se ferme de façon inattendue, il propose de le faire au prochain démarrage.

Vous pouvez aussi m'écrire depuis la [page d'assistance](https://paperback.dev/support). Si le problème vient d'un livre en particulier, envoyez-le si possible.

### JAWS et afficheurs braille

Si vous utilisez JAWS avec un afficheur braille, il se peut que les longs paragraphes soient coupés lorsque vous faites défiler vers l'avant. La commande qui lit le paragraphe courant est également affectée. Il s'agit d'un bogue dans la gestion du contrôle de texte RICHEDIT50W par JAWS, et non d'un problème de Paperback lui-même, un bogue dont la correction a mis un certain temps à arriver, vu l'enthousiasme de Vispero à répondre aux problèmes signalés sur les logiciels open source.

La solution de contournement est venue du groupe de discussion JAWS, après des mois d'attente. Modifiez `paperback.jcf` et réglez « Braille Presentation and Panning » sur « Always use DOM if available ». Activez aussi « Pan Text by Paragraph », sinon votre afficheur reste sur le même paragraphe.

### JAWS ne prononce pas les messages de Paperback

Si JAWS ne dit rien lorsque vous appuyez sur `H` dans un document sans titres, appuyez sur `Insert+6` avec Paperback ouvert pour accéder au Centre des paramètres. Recherchez « notification » et cochez « Enable accessible notification events ». Cela ne modifie le paramètre que pour Paperback.

### Un fichier ne s'ouvre pas

* Si Paperback ne reconnaît pas le type du fichier, il demande comment vous souhaitez l'ouvrir.
* Si un document est protégé par un mot de passe, Paperback le demande.
* Paperback ne peut pas ouvrir les livres protégés par DRM, ce qui inclut la plupart des livres Kindle.

### Mises à jour

Paperback recherche les mises à jour au démarrage. Si vous en refusez une, il attend 12 heures avant de la proposer à nouveau. Vous pouvez modifier ce délai, ou désactiver la vérification, dans l'onglet Général des Paramètres. Aide > Rechercher les mises à jour effectue toujours la vérification.

## Langues prises en charge

Paperback est disponible en anglais et dans les langues ci-dessous. Si vous souhaitez ajouter la vôtre ou en améliorer une, consultez le [guide de traduction](https://paperback.dev/translations).

* Bosniaque
* Tchèque
* Néerlandais
* Finnois
* Français
* Allemand
* Hongrois
* Japonais
* Polonais
* Portugais (Brésil)
* Russe
* Chinois simplifié
* Serbe
* Espagnol
* Ukrainien
* Vietnamien

## Crédits

### Développement
* Quin Gillespie : développeur principal et fondateur du projet.
* Aryan Choudhary : contributeur principal.

### Dons
Les personnes suivantes ont fait des dons de diverses tailles au développement de Paperback. Si vous faites un don, votre nom ne sera pas automatiquement ajouté ici, je n'ajoute que les personnes qui souhaitent que leur don soit public.

Note : Je considère un sponsor public GitHub comme une raison automatique d'inclusion dans cette liste.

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

## Historique des modifications

L'[historique des modifications](https://paperback.dev/changelog-fr.html) présente les nouveautés de chaque version.
