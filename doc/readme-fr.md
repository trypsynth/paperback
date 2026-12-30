<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback - version 1.3

## Introduction

Paperback est un lecteur de livres électroniques, de documents et de livres audio. Les EPUB, les PDF, les fichiers Word et bien d'autres s'ouvrent côte à côte dans des onglets, et vous les parcourez, y effectuez des recherches et y ajoutez des signets avec les mêmes commandes. Il peut aussi tous les lire à voix haute.

Paperback fonctionne parfaitement avec les lecteurs d'écran, mais il n'est pas réservé aux lecteurs aveugles : vous pouvez choisir la police, la taille, les couleurs et l'espacement qui vous conviennent.

## Configuration requise

Paperback s'exécute sur Windows 10 et versions ultérieures, macOS 15 et versions ultérieures, et la plupart des systèmes Linux. Sur iPhone et iPad, il nécessite iOS 17 ou version ultérieure, et sur Android, il nécessite Android 7 ou version ultérieure. Les applications pour téléphone se trouvent sur l'App Store et Google Play.

## Fonctionnalités

* Ne nécessite aucun autre logiciel pour commencer à lire.
* Les gros livres s'ouvrent en un instant, même sur un ordinateur ancien.
* Garde ouverts autant de documents que vous le souhaitez dans des onglets.
* Enregistre votre position de lecture exacte dans chaque document que vous ouvrez.
* Mémorise optionnellement les documents que vous aviez ouverts lors de la fermeture du programme, et les restaure au prochain lancement.
* Inclut une fonctionnalité de navigation similaire à celle que l'on trouve dans le mode de navigation Web de nombreux lecteurs d'écran pour naviguer rapidement et facilement dans les documents.
* Inclut une boîte de dialogue de recherche robuste, avec des fonctionnalités telles que l'historique et la prise en charge des expressions régulières.
* Peut être exécuté entièrement de manière portable, ou installé avec les associations de fichiers configurées automatiquement.
* Ouvre plus de vingt formats, listés sous Types de fichiers actuellement pris en charge.
* Met en page un livre pour une lecture visuelle confortable : images à leur place, espace autour des titres, page de couleur papier en option et, sous Paramètres > Apparence, lignes limitées à un nombre approximatif de caractères que vous choisissez, que le lecteur d'écran lit alors aussi ligne par ligne.
* Lit n'importe quel document à voix haute avec la voix de votre choix, aussi vite ou aussi lentement que vous le souhaitez.
* Lit les audiolivres, avec vitesse ajustable et signets qui mémorisent l'heure exacte.
* Lit les pages PDF numérisées avec l'OCR intégré à Windows et macOS, ou avec Tesseract sous Linux.
* Numérise les documents papier à partir d'un scanner à lit plat ou alimentateur automatique de documents, en énonçant chaque étape à haute voix, et les lit avec OCR.
* Signets et notes, vous permettant de marquer votre place et d'y revenir.
* Chaque raccourci clavier peut être modifié.
* Ouvre les documents directement à partir de liens http et https, et les télécharge à nouveau lorsque vous les rouvrez ou appuyez sur `F5`, en conservant votre position de lecture et vos signets. Lors de la restauration des documents que vous aviez ouverts, il télécharge à nouveau ceux provenant de liens de 2 Mo ou moins.
* Est livré avec `pb`, un outil en ligne de commande qui convertit tout document pris en charge en HTML, Markdown ou texte brut. Il accepte autant de documents que vous lui en donnez, développe `*.pdf` et autres de lui-même pour que la même ligne de commande fonctionne sur Windows, et peut écrire un fichier par document dans un dossier, en convertissant plusieurs à la fois (`--jobs` définit le nombre). Il peut également lire une liste de documents à partir d'un fichier ou depuis stdin avec `--files-from`, et convertir des documents directement à partir de liens http et https.
* Convertit les documents avec Scribe pour Documents, le service d'accessibilité de Pneuma Solutions, sur Windows et macOS, et lit le résultat à mesure qu'il arrive.

## Compatibilité avec les lecteurs d'écran

Paperback fonctionne bien avec tous les principaux lecteurs d'écran. Il y a cependant deux problèmes connus pour les utilisateurs de JAWS.

### JAWS et afficheurs braille

Si vous utilisez JAWS avec un afficheur braille, vous constaterez peut-être que les longs paragraphes sont tronqués lors du défilement avant avec les touches de navigation de votre afficheur. La commande de lecture du paragraphe actuel est également affectée. Il s'agit d'un bug dans la gestion par JAWS du contrôle de texte RICHEDIT50W, et non de quelque chose dans Paperback lui-même, et il a fallu un certain temps avant qu'une correction ne soit disponible vu l'enthousiasme de Vispero pour répondre aux problèmes des logiciels libres.

La solution de contournement, finalement surfacée par le groupe de discussion JAWS après des mois d'attente, est d'éditer `paperback.jcf` et de régler « Braille Presentation and Panning » sur « Always use DOM if available ». Vous voudrez également activer « Pan Text by Paragraph », sinon votre afficheur restera sur le paragraphe actif au lieu d'avancer. Avec les deux paramètres en place, le défilement devrait fonctionner correctement.

### Messages de JAWS et de Paperback

Paperback énonce des messages comme « Aucune page. » ou « Ce document n'a pas d'audio. » en tant que notifications d'accessibilité, ce qui permet à un lecteur d'écran de les prononcer en plus de ce qu'il dit déjà. JAWS n'agit sur ces messages que lorsque « Enable accessible notification events » est activé pour l'application, et sur certains ordinateurs, ce n'est pas le cas.

Si JAWS ne dit rien quand vous appuyez sur une touche qui devrait signaler quelque chose, ouvrir Paramètres avec Paperback au premier plan (`Insert+6`), Rechercher « notification », et cochez « Enable accessible notification events ». Cela écrit le paramètre dans `paperback.jcf`, il s'applique donc à Paperback seul.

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

## Numérisation de documents

Fichier > Numériser un document numérise du papier avec votre scanner et l'ouvre en tant que document que vous pouvez lire, rechercher et exporter. Paperback utilise la prise en charge de la numérisation propre à votre système : Windows Image Acquisition sous Windows, Image Capture sous macOS et SANE sous Linux. Les scanners réseau qui fonctionnent avec l'application de numérisation native de votre système fonctionnent également ici, sans pilotes supplémentaires. Aucune fenêtre de scanner n'apparaît jamais : Paperback énonce plutôt chaque étape.

### Choisir un scanner

La première fois, Paperback cherche des scanneurs, ce qui peut prendre quelques secondes, et les liste. Après cela, il utilise le scanner que vous avez utilisé en dernier, ce qui fait qu'une numérisation est un élément de menu et une pression sur Entrée. Pour utiliser un scanner différent, choisissez Chercher d'autres scanneurs dans la boîte de dialogue Scanner un document.

Dans la boîte de dialogue Scanner un document, vous choisissez :

* Source : Plaque vitrée (le verre), Chargeur automatique, un côté, ou Chargeur automatique, deux côtés. Seules les sources disponibles sur votre scanner sont listées.
* Couleur : Niveaux de gris, par défaut, ou Couleur. L'OCR lit aussi bien les niveaux de gris que la couleur, et les pages en niveaux de gris font un tiers de la taille.
* Résolution : 300 DPI par défaut, ce qui fonctionne le mieux pour l'OCR. Tous les scanneurs ne proposent pas toutes les résolutions ; si le vôtre ne la propose pas, Paperback vous l'indique.
* Ignorer les pages vierges, pour le chargeur automatique. Cette option est désactivée à moins que vous l'activiez. Voir ci-dessous.

Paperback mémorise ces paramètres pour chaque scanner séparément.

### Numérisation à partir de la plaque vitrée

Placez une page face vers le bas sur la vitre et choisissez Numériser. Paperback la numérise, la lit avec l'OCR, ouvre le document et vous indique le numéro de page et le nombre de mots trouvés, par exemple « Page 1 : 245 mots ». Pour les langues écrites sans espaces entre les mots, comme le chinois, le japonais ou le thaï, il compte les caractères à la place. Placez ensuite la page suivante sur la vitre et appuyez sur Enter pour la numériser, ou appuyez sur Escape pour terminer. Lorsque vous avez terminé, vous êtes amené au document, à la première page.

### Numérisation à partir du chargeur automatique

Chargez les pages et choisissez Numériser. Paperback les numérise toutes, annonce la première page au fur et à mesure que son texte est lu, puis indique toutes les quelques secondes combien de pages il a pour l'instant, afin que la synthèse vocale ne prenne pas de retard par rapport au chargeur. Chaque page est conservée ; celle qui n'a rien dessus est notée comme semblant vide, car elle pourrait être à l'envers. Quand le chargeur est vide, il vous dit combien de pages il a numérisées, suivi de tout ce qu'il a remarqué sur des pages particulières (tournées, vides, mal alignées). Pour numériser d'autres pages dans le même document, chargez-les et appuyez sur Entrée ; appuyez sur Échap pour terminer. Si vous appuyez sur Échap alors que le chargeur est encore en cours de numérisation, Paperback vous demande avant de l'arrêter.

Chargeur automatique recto verso, numérise l'avant et l'arrière de chaque feuille et conserve les deux.

Si vous cochez Ignorer les pages vides, Paperback omet les pages ou les côtés vides, de sorte qu'une pile imprimée d'un seul côté ne contient que ses pages imprimées, et, en recto verso, quel que soit le sens dans lequel vous l'avez chargée. Une page compte comme vide si elle n'a pas d'encre dessus, ou si la seule encre qu'elle a est une transparence de l'autre côté d'un papier fin. Une page avec de l'encre que l'OCR ne peut pas lire, comme une photo, une écriture manuscrite, un tableau de chiffres ou une langue pour laquelle l'OCR n'est pas configuré, est conservée et notée comme n'ayant aucun texte détecté. Cette option est désactivée par défaut, car une page avec seulement une légère signature pourrait quand même sembler vide. Lorsqu'elle est activée, à la fin Paperback résume, par exemple « 5 feuilles, 7 pages, 3 côtés vides ignorés ». Si plusieurs pages consécutives ont de l'encre mais pas de texte lisible, Paperback mentionne que la langue de l'OCR pourrait ne pas correspondre au document.

Le document s'ouvre après que la première page ait été lue, et les pages suivantes y apparaissent au fur et à mesure qu'elles sont lues, vous pouvez donc regarder ce qui s'y trouve pendant que le reste est numérisé. Tant que la fenêtre Numérisation est ouverte, le document se met à jour toutes les secondes environ ; après l'avoir fermée, les pages encore en cours de lecture sont ajoutées une fois qu'elles sont toutes terminées, afin que le texte sous votre curseur ne change pas pendant que vous lisez, et Paperback vous indique le nombre final de pages à ce moment-là. Jusqu'à ce moment, vous ne pouvez pas enregistrer ou fermer la numérisation, et quitter demande d'abord confirmation, car les dernières pages seraient perdues.

Si une page ne peut pas être enregistrée, par exemple parce que le disque est plein, Paperback arrête la numérisation et vous le dit ; les pages précédentes sont sûres.

### Quand une page nécessite de l'attention

Paperback vous indique, en langage clair, quand quelque chose ne semble pas correct sur une page :

* Une page à l'envers ou de travers est tournée automatiquement dans le bon sens, et Paperback vous le signale brièvement, par exemple « La page 3 était à l'envers ; corrigée. » Vous n'avez rien à faire.
* Une page vide est généralement une page placée du mauvais côté. Sur la plaque vitrée, Paperback s'arrête et vous demande : retournez la page et choisissez Renumériser, ou choisissez Ignorer pour l'exclure. Depuis le chargeur de documents, une page vide est conservée et annoncée comme semblant vide, à moins que l'option Ignorer les pages vides ne soit activée, auquel cas elle est exclue et comptabilisée.
* Très peu de texte, ou un texte qui touche le bord de la numérisation, peut signifier que la page n'est pas correctement alignée. Paperback vous le signale mais ne s'arrête pas : sur la plaque vitrée, un bouton Rescanner s'affiche à côté de Scanner la page suivante. Redressez la page et choisissez Rescanner pour la scanner à nouveau à sa place, ou appuyez simplement sur Entrée pour passer à la page suivante. Depuis l'alimentateur de documents, il vous indique quelle page c'était.

### Enregistrement de ce que vous avez numérisé

Une nouvelle numérisation est un travail en cours, conservé dans le dossier `scans` du dossier des paramètres de Paperback jusqu'à ce que vous l'enregistriez. Pour la conserver, choisissez Fichier > Enregistrer la numérisation sous et sélectionnez où elle doit être enregistrée. Elle est enregistrée comme une archive de bande dessinée (`.cbz`) des images de page, que Paperback et d'autres lecteurs de bande dessinée ouvrent. Le texte lu par Paperback est stocké dans l'archive, à côté de chaque page, de sorte que la réouverture, même sur un autre ordinateur, n'exécute pas OCR à nouveau ; les autres lecteurs de bande dessinée l'ignorent simplement. Après l'enregistrement, la copie enregistrée est celle ouverte dans Paperback.

Pour envoyer ou imprimer une numérisation, choisissez un autre type de fichier dans Enregistrer la numérisation sous :

* Images JPEG (`.jpg`) enregistre chaque page sous forme d'image. Une seule page est enregistrée sous le nom que vous indiquez, et plusieurs pages reçoivent leur numéro après ce nom, comme `Receipt 1.jpg` et `Receipt 2.jpg`.
* Documents PDF (`.pdf`) conserve toutes les pages ensemble dans un seul fichier, chacune à sa taille sur papier.

Les deux ne contiennent que des images des pages, pas le texte lu par Paperback, de sorte que la numérisation reste ouverte et compte toujours comme non enregistrée. Si vous enregistrez l'un de ces formats lorsqu'on vous interroge sur la fermeture d'une numérisation non enregistrée, Paperback ferme la numérisation et la supprime une fois le fichier enregistré.

Lorsque vous fermez une numérisation que vous n'avez pas enregistrée, Paperback vous demande si vous souhaitez d'abord l'enregistrer. Si vous choisissez Ne pas enregistrer, la numérisation est supprimée.

Paperback ne supprime jamais une numérisation que vous n'avez pas choisi de supprimer. Une numérisation encore ouverte lorsque vous quittez réapparaît la prochaine fois si Paperback est configuré pour rouvrir vos documents. Sinon, ou si elle n'a pas été rouverte, Paperback vous indique au démarrage combien de numérisations non enregistrées il a trouvées la dernière fois et vous propose de les ouvrir : choisissez Ouvrir, Supprimer (qui vous demande de confirmer), ou Garder pour plus tard pour être demandé à nouveau la prochaine fois. Si Paperback s'est fermé de manière inattendue lors de l'ajout d'une page, la numérisation est réparée au démarrage suivant : chaque page qui était complète est conservée, et Paperback vous l'indique.

Pour enregistrer uniquement le texte, utilisez Fichier > Exporter en Texte brut ou Exporter en Markdown. Pour relire une page, utilisez Reconnaître la page actuelle (`Ctrl+Shift+R`).

Sur Linux, la numérisation nécessite SANE : installez `sane-utils` et `sane-airscan` pour les scanneurs réseau à partir de votre gestionnaire de paquets. Si SANE n'est pas installé, Paperback vous l'indique.

## Raccourcis clavier

Paperback est conçu pour une utilisation en priorité au clavier. Voici les raccourcis actuels.

Les raccourcis ci-dessous sont pour Windows. Là où macOS diffère, l'équivalent est noté entre parenthèses — principalement parce que Ctrl+G, Ctrl+W, et Alt+Left/Right sont déjà utilisés par d'autres conventions système ou d'application sur cette plateforme.

Les raccourcis de ponctuation sont nommés d'après les touches d'un clavier US. Sur une autre disposition, appuyez sur la touche au même endroit, quel que soit son libellé : sur un clavier hongrois, la touche libellée `é` fonctionne comme `;` et celle libellée `á` comme `'`, donc `Ctrl+'` signifie Ctrl et la touche `á`. Sur Windows et macOS, les menus affichent plutôt les touches que votre propre disposition utilise, et sur Windows, Personnaliser les raccourcis clavier fait de même.

### Menu Fichier

* `Ctrl+O`: Ouvrir un document.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Ouvrir un document à partir d'un lien web.
* Scanner un document et Enregistrer la numérisation sous n'ont pas de raccourcis propres; vous pouvez leur en attribuer un dans Personnaliser les raccourcis clavier.
* `Ctrl+F4` (macOS: `Cmd+W`): Fermer le document actuel.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Fermer tous les documents ouverts.
* `Ctrl+Shift+T`: Rouvrir le dernier document fermé.
* `Ctrl+R`: Afficher la boîte de dialogue « Tous les documents » (à partir de Documents récents).
* `Ctrl+Shift+C`: Ouvrir le dossier contenant.
* `Ctrl+Shift+E`: Exporter les données du document (`.paperback`).
* `Ctrl+Alt+E`: Exporter les signets et les notes sous la forme d'un fichier texte ou HTML lisible.
* `Ctrl+Shift+I`: Importer les données du document (`.paperback`).
* `Ctrl+E`: Exporter le document actuel en texte brut.
* `Ctrl+Q`: Quitter (Windows uniquement; sur macOS, cela se trouve dans le menu de l'application).

### Menu Modifier

* `Ctrl+F` : Afficher la boîte de dialogue Rechercher.
* `F3` (macOS : `Cmd+G`) : Rechercher le suivant.
* `Shift+F3` (macOS : `Cmd+Shift+G`) : Rechercher le précédent.
* `Alt+F9` (macOS : `Cmd+F9`) : Marquer le début d'une sélection, afin que tout ce qui se trouve à partir d'ici jusqu'où vous allez puisse être copié en une seule fois.
* `Alt+F10` (macOS : `Cmd+F10`) : Copier tout depuis le début marqué de la sélection jusqu'à la position actuelle.
* `Alt+Shift+F9` (macOS : `Cmd+Shift+F9`) : Revenir au début marqué de la sélection, en laissant la marque en place.
* `F6` : Étendre la sélection progressivement par mot, phrase, ligne, paragraphe, page, puis document entier. Sur macOS et Linux, l'étape de la ligne est ignorée, car elle sélectionnerait le même texte que l'étape du paragraphe.
* `Shift+F6` : Réduire la sélection progressive d'un niveau, en restaurant les limites de la sélection précédente.
* `Ctrl+F6` (macOS : `Cmd+F6`) : Lire le texte actuellement sélectionné (en annonçant uniquement ce qui est sélectionné, par exemple « Page sélectionnée. », « 2 pages sélectionnées. » ou « Document sélectionné. », lorsque la sélection correspond à des pages entières ou au document entier).

### Affichage

* `F5`: Relire le document actuel à partir du disque, ou le télécharger à nouveau s'il a été ouvert depuis un lien. Fonctionne que l'option « Recharger automatiquement les documents modifiés » soit activée ou non dans Paramètres.
* `Ctrl+Alt+W`: Activer/désactiver le retour à la ligne automatique.
* `F11` (macOS: `Control+Cmd+F`, soit Control+Command+F): Activer/désactiver le mode plein écran.
* `Ctrl+Shift+V`: Ouvrir le contenu actuel dans Vue web.
* `Ctrl+U`: Afficher la source du document dans un nouvel onglet.

Si les lettres d'un document en texte brut, HTML, Markdown ou reStructuredText s'affichent de travers, choisissez l'encodage de caractères dans lequel il a été écrit depuis Affichage > Rouvrir avec un encodage. Paperback relit le document dans cet encodage et s'en souvient pour ce document. Détecter automatiquement permet de revenir à la détection par Paperback.

### Menu Aller

* `Ctrl+T` : Afficher la table des matières.
* `F7` : Afficher la liste des éléments.
* `Ctrl+G` (macOS : `Cmd+L`) : Aller à la ligne.
* `Ctrl+Shift+G` (macOS : `Cmd+Shift+L`) : Aller au pourcentage.
* `Ctrl+P` : Aller à la page (si pris en charge par le document actuel).
* `=` : Annonce votre pourcentage de lecture actuel et la page, par exemple « 15 %, page 30 ». La page est omise pour les documents sans numéros de page. Dans un livre audio, le temps écoulé et la durée totale apparaissent ensuite, par exemple « 15 %, 1:02:03 sur 10:30:00 ».
* `Alt+Left` (macOS : `Cmd+[`) : Aller en arrière dans l'historique de navigation.
* `Alt+Right` (macOS : `Cmd+]`) : Aller en avant dans l'historique de navigation.
* `[` : Section précédente.
* `]` : Section suivante.
* `Shift+H` : Titre précédent.
* `H` : Titre suivant.
* `Shift+1` à `Shift+6` : Titre précédent de niveau 1-6.
* `1` à `6` : Titre suivant de niveau 1-6.
* `Shift+P` : Page précédente.
* `P` : Page suivante.
* `Shift+K` : Lien précédent.
* `K` : Lien suivant.
* `Shift+G` : Image précédente.
* `G` : Image suivante.
* `Shift+F` : Figure précédente.
* `F` : Figure suivante.
* `Shift+T` : Tableau précédent.
* `T` : Tableau suivant.
* `Shift+M` : Formule précédente.
* `M` : Formule suivante.
* `Shift+S` : Séparateur précédent.
* `S` : Séparateur suivant.
* `Shift+L` : Liste précédente.
* `L` : Liste suivante.
* `Shift+I` : Élément de liste précédent.
* `I` : Élément de liste suivant.
* `Shift+,` : Aller au début du conteneur actuel (liste ou tableau).
* `,` : Aller au-delà de la fin du conteneur actuel (liste ou tableau).

### Signets

* `Ctrl+Shift+B`: Basculer le signet à la sélection/curseur actuel.
* `Ctrl+Shift+N`: Ajouter ou modifier la note de signet à la sélection/curseur actuel.
* `Shift+B`: Signet précédent.
* `B`: Signet suivant.
* `Shift+N`: Note précédente.
* `N`: Note suivante.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, c'est-à-dire la touche Control physique et non Cmd): Afficher le texte de la note à la position actuelle.
* `Ctrl+B`: Aller à tous les signets et notes.
* `Ctrl+Alt+B`: Aller aux signets uniquement.
* `Ctrl+Alt+M`: Aller aux notes uniquement.
* `/`: Définir votre signet temporaire.
* `\`: Aller à votre signet temporaire.

### Menu Audio

* `Ctrl+Space` (macOS : `Control+Space`, c'est-à-dire la touche Control physique, puisque Cmd+Space ouvre Spotlight) : Jouer/mettre en pause la narration audio.
* `Ctrl+J` : Aller à un moment de l'enregistrement. Tapez-le sous la forme `1:23:45`, `23:45` ou `45` secondes, ou mettez `+` ou `-` devant pour vous déplacer à partir de votre position actuelle, par ex. `+5:00`. La boîte de dialogue indique votre position et la durée totale du livre.
* `Shift+=` : Indiquez votre progression dans ce chapitre et ce qu'il en reste, par ex. « Chapitre 3, 4:10 sur 12:00, 7:50 restant ». Dans un livre sans audio enregistré, le pourcentage du chapitre et le nombre de mots restant, par ex. « Chapitre 3, 42 %, 1850 mots restant ».
* `'` : Avancer la narration audio.
* `;` : Reculer la narration audio.
* `Shift+'` : Augmenter le déplacement audio.
* `Shift+;` : Diminuer le déplacement audio.
* `Ctrl+Shift+.` : Accélérer la narration audio.
* `Ctrl+Shift+,` : Ralentir la narration audio.
* `Ctrl+'` : Augmenter le volume de la narration audio.
* `Ctrl+;` : Diminuer le volume de la narration audio.

### Menu Outils

* `Ctrl+W` (macOS: `Control+W`, c'est-à-dire la touche Control physique et non Cmd) : Afficher le nombre de mots du document actuel.
* `Ctrl+I` : Afficher les informations du document.
* `Ctrl+Shift+O` : Reconnaître une plage de pages PDF numérisées avec OCR.
* `Ctrl+Shift+R` : Reconnaître la page PDF ou de bande dessinée sur laquelle se trouve le curseur avec OCR, en remplaçant tout texte qu'elle contient déjà.
* `Ctrl+Shift+S` : Basculer la minuterie de sommeil.
* `Ctrl+,` : Ouvrir Paramètres (macOS: dans le menu de l'application).

### Menu Aide

* `Ctrl+F1`: Afficher la boîte de dialogue À propos.
* `F1`: Afficher l'aide dans votre navigateur par défaut.
* `Shift+F1`: Afficher l'aide dans Paperback.
* `Ctrl+Shift+U`: Vérifier les mises à jour.
* `Ctrl+D`: Ouvrir la page de don dans votre navigateur par défaut.

### Touches supplémentaires de la vue document

* `Delete` / `Numpad Delete` sur le contrôle d'onglet : Fermer le document actuel onglet sélectionné.
* `Ctrl+1` à `Ctrl+9` (macOS : `Cmd+1` à `Cmd+9`) dans le texte du document ou sur le contrôle d'onglet : Aller aux neuf premiers documents ouverts, dans l'ordre dans lequel ils ont été ouverts.
* `Ctrl+Tab` et `Ctrl+Shift+Tab` : Aller au document ouvert suivant ou précédent, avec retour aux extrémités.
* `Enter` ou `Space` dans le texte du document : Suivre un lien ou ouvrir une vue de tableau ou de formule au curseur.
* `Enter` sur une page PDF numérisée : Reconnaître la page avec OCR.
* `Enter` sur une image qui n'est pas un lien : Afficher le texte reconnu dans l'image, dans une vue que `Escape` ferme. L'image elle-même n'est pas modifiée, et le texte du document n'est pas changé.
* `Shift+F10` ou la touche Menu/Application dans le texte du document : Ouvrir le menu contextuel. Sur une image dans un PDF, EPUB, HTML, Markdown, CHM, FB2 ou une bande dessinée, il propose également d'enregistrer l'image dans un fichier, et sur Windows et macOS de lire le texte qu'elle contient, ce qui permet de lire une image qui est aussi un lien.

## Mises à jour

Paperback recherche les mises à jour au démarrage, sauf si vous désactivez cette option dans l'onglet Général des Paramètres. Si vous refusez une mise à jour, il attend 12 heures avant de la proposer de nouveau au démarrage. Dans le même onglet, vous pouvez remplacer ce délai par 1 heure ou 1 jour, ou choisir qu'il la propose de nouveau dès le prochain démarrage. Rechercher les mises à jour, dans le menu Aide, lance toujours la vérification immédiatement.

## Scribe for Documents

Scribe for Documents est le service en ligne de Pneuma Solutions pour rendre les documents accessibles : il lit les pages numérisées et décrit les images. Sous Windows et macOS, Paperback peut lui envoyer un document et lire ce qu'il retourne. Vous avez besoin d'un compte Scribe, et chaque conversion utilise une de vos pages Scribe pour chaque page du document.

* **Connexion en cours :** sur l'onglet Scribe de Paramètres, Se connecter ouvre votre navigateur. Connectez-vous là, puis retournez à Paperback. L'onglet affiche alors votre compte et combien de pages vous avez restantes, et Gérer le compte ouvre votre compte sur le site Scribe. Paperback conserve la connexion dans Credential Manager sous Windows et dans le Keychain sur macOS, et Se déconnecter l'oublie.
* **Paramètres de conversion :** l'onglet Scribe définit également les paramètres par défaut de votre compte pour les nouvelles conversions : la langue et le dialecte, la voix, son sexe et sa vitesse d'élocution, et la table braille et les cellules par ligne. Le site Scribe et les applications partagent ces paramètres. Ils sont enregistrés quand vous choisissez OK.
* **Services > Scribe > Convertir le document** convertit le document ouvert, ou un autre que vous choisissez. Avant de commencer, Paperback indique combien de pages il utilisera et combien vous avez restantes. Si vous n'en avez pas assez, Scribe convertit un aperçu gratuit des premières pages. La conversion se remplit à mesure que Scribe envoie les pages, vous pouvez donc commencer à lire avant qu'elle soit terminée. Pour un PDF, la barre d'état indique la progression de la conversion. Une conversion du document ouvert apparaît dans l'onglet de ce document.
* **Services > Scribe > Mes documents** liste les documents de votre compte Scribe, pour en ouvrir un à nouveau, l'enregistrer dans un fichier ou le déplacer à la corbeille. « Enregistrer sous » enregistre un livre EPUB, un document Word, un PDF, une page web, un fichier braille, un livre parlé DAISY, un audio MP3 ou un livre MOBI, puis propose de l'ouvrir. La création du fichier peut prendre un certain temps. Si vous annulez, Scribe continue, et choisir de nouveau « Enregistrer sous » reprend à partir de là. Scribe supprime définitivement un document de la corbeille après 7 jours.

Paperback ne garde aucune copie d'une conversion : elle reste dans votre compte Scribe. Pour conserver votre position et vos signets dans une conversion, enregistrez-la dans un fichier et lisez ce fichier.

## iOS et Android

Les applications iOS et Android utilisent le même moteur de lecture que la version de bureau, elles ouvrent donc les mêmes formats et mémorisent votre position de la même manière. Elles sont conçues pour être utilisées avec VoiceOver sur iOS et TalkBack sur Android.

### Ouverture de documents

* Utilisez le bouton Livre ouvert, ou ouvrez un document depuis l'application Fichiers ou une autre application et choisissez Paperback.
* Quand aucun document n'est ouvert, Essayer un livre d'exemple ouvre *Alice's Adventures in Wonderland* en version illustrée, fourni avec l'application. Sur iOS, il est enregistré dans le dossier de Paperback de l'application Fichiers, vous pouvez donc l'y supprimer.
* Sur Android, vous pouvez activer le navigateur de fichiers intégré dans Paramètres à la place. Il nécessite la permission d'accès à tous les fichiers et ouvre les fichiers volumineux directement au lieu de les copier d'abord.
* Appuyez longuement sur le bouton Ouvrir un livre, ou utilisez ses actions de lecteur d'écran, pour importer ou exporter les données d'un document (`.paperback`), les mêmes fichiers que ceux utilisés par l'application de bureau. Sur iOS, elles ouvrent aussi les Documents récents, et sur Android elles permettent aussi d'ouvrir un document depuis un lien web.

### Lecture et écoute

Chaque application offre deux façons de lire un document. En mode texte, vous lisez le texte avec votre lecteur d'écran. En mode lecture à voix haute, Paperback lit le texte pour vous avec la voix que vous choisissez dans Paramètres, et continue de fonctionner en arrière-plan et depuis l'écran de verrouillage. Le commutateur Écouter et Lire situé sous les onglets permet de passer de l'un à l'autre.

Les livres audio, comme DAISY, M4B et les livres MP3, lisent leur propre enregistrement à la place.

En mode lecture à voix haute, le chapitre en cours est indiqué en haut de l'écran, et un curseur Progression du livre montre votre avancement dans le livre. Balayez-le vers le haut ou vers le bas, ou faites-le glisser, pour avancer dans le livre d'un pour cent à la fois, ou dans l'enregistrement pour un livre audio. Sur Android, Afficher la progression du chapitre, sous le curseur, indique votre progression dans le chapitre et combien de mots il en reste, par exemple « Chapitre 3, 42 %, 1 850 mots restants ». Dans un livre audio, cela affiche l'heure, par exemple « Chapitre 3, 4:10 sur 12:00, 7:50 restants ». Appuyez à nouveau dessus pour le masquer.

### La barre de lecture

La barre en bas de l'écran contient, de gauche à droite :

* L'unité de navigation, telle qu'un paragraphe, un titre, une page ou un lien. Faites glisser vers le haut ou vers le bas pour la modifier.
* Les boutons précédent, lecture et suivant. Précédent et suivant se déplacent selon l'unité de navigation.
* La vitesse de lecture. Faites glisser vers le haut ou vers le bas pour modifier la vitesse de lecture de Paperback.

Vous pouvez également faire glisser vers le haut ou vers le bas sur le bouton de lecture pour vous déplacer selon l'unité de navigation, sans avoir à atteindre les boutons précédent et suivant. Si c'est tout ce que vous utilisez, le paramètre Masquer les boutons précédent et suivant les retire du chemin de votre lecteur d'écran. Le paramètre Le balayage vers le haut avance détermine la direction du balayage.

### Signets et notes

Le bouton Signet en haut de l'écran marque votre place. Appuyez dessus pour ajouter un signet au paragraphe où vous êtes, et appuyez de nouveau pour retirer le signet. Votre lecteur d'écran dit Selected quand le paragraphe en a déjà un. Retirer un signet qui a une note demande d'abord une confirmation.

* En mode Lecture à voix haute, le signet va au début du paragraphe en cours de lecture, donc revenir à ce signet relit ce paragraphe depuis le début. En mode texte, il va sur le paragraphe où vous êtes.
* Dans un audiobook sans texte, comme un livre MP3, le signet garde l'heure exacte à la place, comme sur le bureau.
* Appuyez longtemps sur le bouton Signet, ou utilisez ses actions de lecteur d'écran, pour ajouter ou modifier une note, ou pour ouvrir la liste des Signets. Pendant que vous écrivez une note, la lecture s'arrête et redémarre quand vous fermez la note.
* En mode Lecture à voix haute, la note d'un paragraphe s'affiche sous celui-ci. Appuyez sur la note pour l'modifier.
* En mode texte, chaque paragraphe a des actions de lecteur d'écran pour ajouter ou retirer un signet et pour ajouter ou modifier une note. Sur iOS, un paragraphe avec signet dit Bookmark, ou sa note, après son texte, et le rotor Signets se déplace entre eux.
* **Signets** dans le menu Plus d'options liste tous les signets et notes, avec Tous, Signets, et Notes pour les filtrer. Il s'ouvre sur celui le plus proche de votre position. Choisissez-en un pour y aller. Glissez sur un signet sur iOS, ou appuyez longtemps dessus sur Android, ou utilisez les actions du lecteur d'écran, pour modifier sa note ou le supprimer.
* Une fois qu'un document a des signets, Bookmark rejoint les unités de navigation sur la barre de lecture, donc le précédent et le suivant se déplacent entre eux.

Les signets et les notes sont les mêmes que ceux qu'utilise le bureau, ils se déplacent donc entre eux dans le fichier `.paperback` d'un document.

### Plus d'options

Le menu Plus d'options contient tout le reste, regroupé sous Naviguer et Ce livre. Certains éléments fonctionnent un peu différemment selon l'application.

* **Lecture à voix haute (Android, dans Lecture) :** démarre et met en pause la lecture à voix haute sans quitter Lecture.
* **Table des matières :** les chapitres du livre, ouverts à celui que vous lisez. Sélectionnez-en un pour y accéder directement. Les entrées ayant des chapitres sous elles peuvent être développées et réduites à l'aide des actions du lecteur d'écran.
* **Signets :** vos signets et notes dans ce document, décrits ci-dessus.
* **Éléments :** une liste des titres ou des liens du document. Basculez entre les deux à l'aide du sélecteur Type sur iOS, ou des onglets sur Android, puis sélectionnez-en un pour y accéder.
* **Rechercher :** tapez ce que vous recherchez, ou sélectionnez une recherche antérieure dans l'Historique de recherche, et choisissez si vous voulez respecter la casse, ne chercher que des mots entiers, ou utiliser une expression régulière. Rechercher le précédent et Rechercher le suivant accèdent à une correspondance et indiquent où elle se trouve, et Rechercher reste ouvert pour que vous puissiez continuer. En mode de lecture à voix haute, Rechercher apparaît aussi comme une unité de navigation sur la barre de lecture, vous permettant de parcourir les correspondances à partir de là aussi. **Stop reading after search matches** dans Paramètres sous Synthèse vocale est activée par défaut et s'arrête après la lecture du paragraphe contenant une correspondance. Désactivez-la pour continuer à lire à partir de la correspondance tandis que les contrôles précédent et suivant de la barre de lecture naviguent toujours par Rechercher.
* **Aller à :** accédez à une ligne, une page, ou un pourcentage dans le document. Choisissez lequel avec le sélecteur Mode.
* **Documents récents** (sur iOS, par l'appui long sur le bouton Ouvrir un livre ; quand aucun document n'est ouvert, les derniers figurent aussi sur l'écran principal) **:** chaque document que vous avez ouvert, marqué comme actuellement ouvert, fermé, ou fichier manquant. Chacun a deux actions de lecteur d'écran : Retirer l'enlève de la liste, et Localiser vous permet de trouver un document dont le fichier a été déplacé. Effacer les documents récents vide la liste sans supprimer aucun document.
* **Fermer tout** (sur iOS, un appui long ou une action de lecteur d'écran sur n'importe quel onglet, lorsque plusieurs documents sont ouverts) **:** ferme tous les documents ouverts.
* **Rouvrir avec un encodage** (Android, dans les documents en texte brut, HTML, Markdown et reStructuredText) **:** relit le document avec l'encodage de caractères que vous choisissez, pour un document dont les lettres s'affichent mal, et le mémorise pour ce document.
* **Informations sur le document :** le titre, l'auteur, le nom du fichier, votre progression dans le document, et le nombre de mots, de lignes et de caractères. Pour un livre audio, il affiche aussi le nombre de fichiers qu'il contient et, quand Paperback peut le déterminer, la durée totale et moyenne de leur lecture.
* **Exporter :** enregistre le document en texte brut, HTML, ou Markdown.
* **Minuterie de veille :** arrête la lecture après 5, 10, 15, 30, 45, ou 60 minutes, ou un délai de votre choix. Ouvrez-la à nouveau pendant qu'elle s'exécute pour voir le temps restant, ou pour l'annuler.
* **Aide :** ouvre ce fichier readme.
* **Paramètres :**
    * **Synthèse vocale :** la voix, la vitesse de parole et la hauteur, un bouton Lire un échantillon pour les entendre, et la pause entre les paragraphes. Android vous permet aussi de choisir le moteur de synthèse vocale. Sur iOS, c'est aussi ici que se trouve le dictionnaire de parole : des règles qui modifient la façon dont les mots sont prononcés, pour chaque voix ou seulement certaines.
* **Lisibilité :** taille du texte, interligne, espacement des paragraphes, alignement, texte à contraste élevé, une police à empattements, et une Page papier chaleureuse, activée par défaut. iOS propose aussi l'apparence claire et sombre. Les deux applications affichent les images d'un livre dans Lecture, où votre lecteur d'écran lit toujours leurs descriptions.
    * **Comportement :** si vous voulez rouvrir vos documents au démarrage de l'application, dans quelle direction un balayage sur le bouton de lecture se déplace, et si vous voulez masquer les boutons précédent et suivant. Android a aussi le navigateur de fichiers dans l'application ici.

### Claviers et casques audio

Avec un clavier, les raccourcis de bureau pour ouvrir des livres, les documents récents, Rechercher, Aller à, la table des matières, le nombre de mots (sur Android), les informations sur le document, l'exportation et la minuterie de veille fonctionnent tous, en utilisant `Cmd` à la place de `Ctrl` sur iOS. Il en va de même pour les touches à une seule lettre permettant de naviguer par titre, page, lien et autres, et `Space` permet de lire et de mettre en pause. Les touches de signet correspondent également à celles du bureau : `B` et `Shift+B` passent au signet suivant et précédent, `N` et `Shift+N` à la note suivante et précédente, `Ctrl+Shift+B` ajoute ou supprime un signet, `Ctrl+Shift+N` ajoute ou modifie une note, et `Ctrl+B` ouvre la liste des Signets. Sur iOS, les touches à une seule lettre ne sont accessibles que dans Paperback tant que la navigation rapide à une seule lettre de VoiceOver est désactivée.

Sur Android, un bouton de casque audio lit et met en pause avec un appui, avance avec deux appuis et revient en arrière avec trois appuis.

## Langues prises en charge

Paperback est traduit dans de nombreuses langues différentes, et d'autres sont ajoutées régulièrement. Une liste complète suit ci-dessous.

Pour savoir comment contribuer, veuillez lire notre [Guide de traduction](translating.md).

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
