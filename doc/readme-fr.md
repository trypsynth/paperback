<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,f997a1b8); please review and edit as needed -->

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

### Version 1.3

#### Ajouté

##### iOS
* Un commutateur Écouter et Lire sous les onglets remplace les éléments de mode du menu. Écouter affiche le chapitre et un passage plus long, avec un curseur parcourant le livre, et les contrôles de la barre de lecture ressemblent à des boutons.
* Lire affiche les images d'un livre, avec leurs descriptions comme légendes.
* Les couleurs propres à Paperback, une Page papier chaleureuse, et le choix d'une police à empattements pour le texte des livres. Sur un iPad, les lignes gardent une largeur confortable.
* Quand aucun livre n'est ouvert, Paperback explique ce qu'il fait, propose Ouvrir un livre, et propose Essayer un livre d'exemple, qui ouvre une édition illustrée d'Alice au pays des merveilles.

##### Numérisation
* Enregistrer la numérisation sous enregistre aussi une numérisation sous forme d'images JPEG ou de PDF. Ceux-ci conservent uniquement les images, pas le texte reconnu.
* Sur Windows, Numériser un document fonctionne avec les caméras de documents, comme le PEARL de Freedom Scientific. Chaque appui sur Numériser la page suivante prend une image, et l'image est éclaircie pour l'OCR.

##### Lecture à voix haute
* Sur Windows, les voix 32 bits lisent aussi à voix haute. Les synthétiseurs SAPI 4, comme Microsoft Sam, Mary et Mike, TruVoice et IBM ViaVoice, ont leur propre moteur dans l'onglet Audio des Paramètres une fois l'un d'eux installé, et les voix SAPI 5 32 bits sont répertoriées avec les autres sous SAPI 5. Le nom de chaque voix SAPI 5 indique si elle est en 32 bits ou en 64 bits, et une case à cocher masque les voix 32 bits qui existent aussi en version 64 bits. Si un ancien synthétiseur plante, votre livre reste ouvert et la lecture continue.

##### Nouveaux formats
* Fichiers braille japonais de BES et des éditeurs qui l'écrivent (`.bes`, `.bet`), rétro-traduits en kana, avec les titres marqués par le transcripteur.

##### Général
* Sur Windows et macOS, les images sont affichées dans le texte, sous le paragraphe auquel elles appartiennent.
* Sur macOS, VoiceOver dit « lien » sur les liens d'un document et les répertorie dans son rotor Liens, et cliquer sur un lien le suit, tout comme `Enter` le fait.
* Les livres Kindle achetés sur Amazon, et les livres EPUB verrouillés par Adobe, Apple ou Readium LCP, indiquent qu'ils sont protégés par DRM au lieu d'échouer comme s'ils étaient endommagés.
* Une mise en page qui garde chaque ligne séparée dans l'ordre propre au PDF, sans chercher de colonnes, de sorte qu'un tableau dont les cellules s'étendent sur plusieurs lignes garde chaque cellule d'un seul bloc. Elle se trouve dans l'onglet Documents des Paramètres et dans Affichage > Mise en page, et l'ancien paramètre qui gardait les lignes séparées est maintenant reporté sur elle. `pb --layout drawn-lines` fait la même chose.
* Rouvrir avec un encodage, dans le menu Affichage, et dans Plus d'options sur Android, définit l'encodage des caractères d'un document texte, HTML, Markdown ou reStructuredText dont les lettres s'affichent mal. `pb --encoding` fait la même chose, et `pb --list-encodings` liste les encodages.

#### Modifié
* Les fichiers texte dans un ancien encodage, comme Windows-1250 ou Windows-1251, sont reconnus plus souvent quand ils sont dans la langue de Paperback ou de votre système.
* La vue de lecture a un nouvel aspect par défaut : retour à la ligne automatique, une police plus grande, des titres en gras, des marges et un espace entre les paragraphes.
* Après que vous avez répondu Non à une mise à jour, Paperback attend 12 heures avant de redemander, au lieu de demander à chaque démarrage. Choisissez 1 heure, 1 jour ou le prochain démarrage dans l'onglet Général des Paramètres. Rechercher des mises à jour vérifie toujours.
* iOS : Plus d'options est regroupé, Documents récents se trouve dans Ouvrir un livre, Fermer tout se trouve dans les onglets, et Nombre de mots a disparu du menu. Informations sur le document affiche toujours les mots.
* iOS : la vitesse de parole et la hauteur dans Paramètres, ainsi que la vitesse de la barre de lecture, sont chacune un seul contrôle ajustable pour VoiceOver, et le curseur de progression n'indique que son pourcentage.
* Linux : l'installation pose les mêmes questions que le programme d'installation Windows, Paperback apparaît dans Ouvrir avec pour chaque format qu'il lit, et les gestionnaires de fichiers reconnaissent désormais les fichiers braille, Info, OS/2 et Kindle.

#### Corrigé
* Les livres chinois et japonais comptent chaque caractère et kana comme un mot, si bien que leurs nombres de mots et leurs temps de lecture ne sont plus beaucoup trop bas.
* Une archive zip de parties de livre audio créée sur un Mac ne répertorie plus les fichiers cachés du Mac comme des pistes, et s'ouvre beaucoup plus vite.
* iOS : les longs paragraphes sont lus jusqu'au bout sur iOS 27.2, au lieu de passer au paragraphe suivant.
* iOS : l'écran de verrouillage indique votre progression dans un livre audio et sa durée.
* iOS : les livres rouverts au lancement apparaissent comme ouverts dans Documents récents, chaque livre n'est listé qu'une fois, et un livre dans le dossier propre à Paperback est retrouvé après une réinstallation.
* Linux : l'interligne et l'espacement des paragraphes fonctionnent.
* Pages PDF lues par colonnes : un exposant, comme le 2 dans O(n²), reste dans sa ligne au lieu d'être lu sur une ligne à part, et un numéro de page placé à côté de la dernière ligne de texte est retiré au lieu d'être lu au milieu d'une phrase.

### Version 1.2

#### Ajouté

##### Numérisation
* Fichier > Numériser un document numérise du papier à partir d'un scanner à plat ou à chargeur de documents, d'un côté ou des deux, grâce à la prise en charge de la numérisation du système, scanners réseau compris. Paperback énonce chaque étape à voix haute, lit chaque page avec l'OCR à son arrivée, redresse les pages qui sont entrées à l'envers ou de côté, et ouvre la numérisation comme un document que vous pouvez lire, rechercher et exporter.
* Rescanner remplace une page qui est mal venue, les pages vierges peuvent être omises dans les numérisations recto-verso, et Enregistrer la numérisation sous conserve la numérisation, avec son texte, à l'endroit de votre choix. Une numérisation interrompue par un plantage est récupérée jusqu'à sa dernière page complète.

##### Lecture à voix haute
* Écoutez n'importe quel document à voix haute, avec les voix OneCore ou SAPI 5 sur Windows et les voix du système sur macOS. `Ctrl+Space` démarre et arrête la lecture, les touches de navigation sautent les paragraphes, et les touches de vitesse et de volume fonctionnent comme pour les livres audio.
* Choisissez la voix, la vitesse, la hauteur et la pause entre paragraphes dans l'onglet Audio des Paramètres, testez-les avec un bouton d'exemple, et donnez à un livre sa propre voix.
* La lecture commence au curseur, recommence partout où vous le déplacez, et déplace le curseur à chaque mot prononcé.
* Un dictionnaire de synthèse vocale, à partir de l'onglet Audio des Paramètres, change la façon dont les mots sont lus à voix haute : chaque règle remplace un mot ou un motif, peut correspondre à des mots entiers uniquement ou être une expression régulière, et peut être activée ou désactivée.

##### Braille
* Les fichiers Braille Prêts (`.brf`) et les livres PEF s'ouvrent rétro-traduits en caractères d'imprimerie, dans le code braille que vous choisissez dans Paramètres.
* Les livres eBraille (`.ebrl`) s'ouvrent en caractères d'imprimerie quand ils les comportent, et sont sinon rétro-traduits avec le code braille qu'ils désignent.
* Les livres braille NLS BARD, à partir du zip ou de son `.bopf`, s'ouvrent comme un seul livre de tous leurs volumes, dans le code braille que leur paquet désigne.
* Pour lire des livres braille sur un afficheur braille, un paramètre dans l'onglet Documents de Paramètres les garde en braille, en tant que braille Unicode, pour que le lecteur d'écran affiche le braille du transcripteur au lieu de traduire les caractères d'imprimerie en braille. `pb --keep-braille` fait la même chose.
* Les fichiers braille écrits dans le code ASCII braille d'un autre pays, comme le norvégien, le danois, le français, l'espagnol, le slovaque, le tchèque ou le hongrois, sont reconnus.

##### Scribe pour les documents
* Convertissez les documents avec Scribe for Documents de Pneuma Solutions, sur Windows et macOS, via Services > Scribe > Convertir un document, et commencez à lire pendant l'arrivée des pages. Une conversion du document ouvert apparaît dans son onglet.
* Connectez-vous à Scribe dans l'onglet Scribe des Paramètres, où vous pouvez également voir les pages qui vous restent et définir les valeurs par défaut de conversion de votre compte.
* Services > Scribe > Mes documents ouvre à nouveau vos conversions antérieures, ou les déplace à la corbeille.

##### Nouveaux formats
* Documents XPS et OpenXPS.
* Archives RAR et comics RAR (`.cbr`).
* Manuels GNU Info, compressés ou divisés, avec leurs menus, références croisées et index.
* Fichiers et livres d'aide OS/2 (`.inf`, `.hlp`), avec leurs images et liens.
* Livres PalmDOC.
* Pages `.shtml` et livres EPUB non compressés, ouverts par leur `.opf`.
* Une archive zip de fichiers MP3 ou M4B s'ouvre comme un seul livre audio.
* Fichiers d'aide Qt (`.qch`), la documentation que Qt Assistant et Qt Creator lisent, comme celle de Qt et CMake.
* Livres QRead (`.qrd`), les copies que QRead a sauvegardées de chaque livre qu'il a ouvert, qui s'ouvrent où QRead s'était arrêté la première fois.

##### Livres Audio
* Aller à l'heure (`Ctrl+J`) accède à une heure, par exemple `1:23:45` ou `+5:00`.
* `=` indique également votre progression dans le livre et sa durée totale, et `Maj+=` dit la même chose pour le chapitre, également disponible dans le menu Audio sous Annoncer l'heure du chapitre.
* Aller au pourcentage lance la lecture à partir de ce point, non du début du chapitre où il se situe.
* Les boutons de lecture, pause et passage à la piste suivante du casque contrôlent le livre, et la lecture bascule vers un nouveau périphérique de sortie par défaut lors de son changement.

##### Général
* Signaler un problème, dans le menu Aide, envoie un rapport de ce qui s'est mal passé, et est proposé au prochain démarrage après la fermeture inattendue de Paperback.
* `Maj+` dans un livre en texte indique votre progression dans le chapitre et combien de mots restent.
* Les images avec une description vide dans les livres EPUB et HTML s'affichent lorsqu'elles sont suffisamment grandes pour être du contenu, comme les lettres numérisées et les figures.
* Les formules à l'intérieur des liens et des cellules de tableau peuvent être parcourues.
* L'export HTML conserve les blocs de citation, les figures, les listes de définitions, les apartes, les sauts de ligne, les exposants et les indices.
* Sur Windows, les lecteurs d'écran disent « lien » sur les liens d'un document lors de la lecture, et cliquer sur un lien le suit, tout comme `Entrée` le fait.
* Un paramètre de mise en page pour les PDF lus hors de l'ordre, dans l'onglet Documents des Paramètres et pour un document dans Affichage > Mise en page : par colonnes trouve les colonnes d'où le texte se situe au lieu de suivre le document, et peut garder chaque ligne séparée. Il remplace le paramètre qui gardait les lignes séparées. `pb --layout` fait la même chose.

##### iOS et Android
* Aller à a un mode Heure pour les livres audio, avec `Cmd+J` sur un clavier iPad, et l'écran de lecture indique votre progression et la durée du livre.
* Chaque livre se souvient de son unité de navigation.
* Fermer tout, dans le menu Plus d'options, ferme tous les documents ouverts.
* Signets et notes, à partir d'un bouton dans la barre supérieure du lecteur : maintenez-le enfoncé ou utilisez les actions du lecteur d'écran pour ajouter une note ou ouvrir la liste des Signets. Ce sont les mêmes signets que le bureau conserve, ils se déplacent donc dans les fichiers `.paperback`, et les touches de signet du bureau fonctionnent avec un clavier.
* Appuyer sur la progression sous la barre de Lecture à voix haute la bascule vers celle du chapitre : son nom, le pourcentage et les mots restants, ou ses durées dans un livre audio.
* Le paramètre de Mise en page pour les PDF lus hors de l'ordre se trouve dans Paramètres, et dans le menu Plus d'options pour un document PDF ou XPS.
* Android dispose d'un dictionnaire vocal, dans Paramètres, et les deux applications lisent désormais leurs Règles exactement comme le bureau. Les Règles enregistrées sur iOS sont transférées la première fois qu'il s'ouvre.

##### pb
* pb est deux à quatre fois plus rapide sur la plupart des formats texte, et convertit autant de documents à la fois qu'il y a de processeurs, ou autant que `--jobs` le précise.
* `--braille-table` choisit le code d'un livre braille, `--list-braille-tables` liste les codes, et `--version` indique quelle version de pb il s'agit.

#### Changed
* Settings is split into six tabs, one for each kind of setting.
* PDFs, big CHM references, and MOBI books open faster.
* The Windows installer asks about less: Paperback shows in Open with for every format it reads, and setup only offers to make it the default app for EPUB books and PDFs. The Start Menu shortcut is now on by default.
* The Windows installer opens in your Windows display language when Paperback is translated into it, and asks which language to use when it isn't.

#### Corrigé

##### Général
* Les raccourcis de ponctuation fonctionnent sur chaque disposition de clavier, associés à la place de la touche sur un clavier américain.
* Paperback ne se fige plus quand un raccourci avec `Shift` et une ponctuation ouvre les Paramètres, quand un fichier qu'il ne peut pas lire est ouvert à partir de la ligne de commande, ou quand des résultats OCR, un fichier d'une autre copie ou le minuteur de veille arrivent alors qu'une boîte de dialogue est ouverte.
* Les documents HTML et XML très profondément imbriqués ne plantent plus.
* Une configuration qui ne se charge pas est conservée en tant que fichier `.bad` au lieu d'être écrasée, et l'enregistrement ne peut plus la laisser à moitié écrite.
* Fichier > Quitter enregistre la taille de la fenêtre et l'onglet ouvert, et supprime l'icône de la barre d'état système.
* Paperback masqué dans la barre d'état système ne maintient plus un cœur de processeur actif, et les boîtes de dialogue fermées ne restent plus en mémoire.
* L'ouverture de plusieurs fichiers pendant que Paperback est en cours d'exécution les ouvre tous.
* Le titre du document est annoncé quand il s'ouvre sans qu'une boîte de dialogue ne se ferme d'abord.
* Le numéro de chapitre d'une entrée de contenu est annoncé avec son titre.
* Sur macOS et Linux, un document trop long pour être chargé en une seule fois ne s'exécute plus jusqu'à sa fin et n'enregistre plus cela comme position de lecture.
* Sur macOS, la lecture bascule vers le nouveau périphérique de sortie par défaut, par exemple quand un casque est débranché, au lieu de devenir silencieuse jusqu'au redémarrage de Paperback.
* Sur macOS, VoiceOver lit les contrôles de chaque groupe des Paramètres à l'intérieur du groupe, nomme les champs numériques comme Vitesse de lecture d'après leurs libellés, et ne lit plus deux fois le nom d'une liste déroulante.

##### Documents
* Les pages qui utilisent un tableau pour leur mise en page se lisent comme du texte, donc Rechercher, `Enter`, et Titres fonctionnent dans celles-ci.
* Les listes de mots qui redémarrent leur numérotation numérotent de la même façon à chaque fois, à partir de leur valeur de redémarrage.
* Les lignes de tableau OpenDocument à l'intérieur des lignes d'en-tête et des groupes de lignes ne sont plus supprimées.
* Les listes imbriquées dans les livres DTBook conservent leurs niveaux.
* Les fichiers MOBI endommagés ne causent plus de plantage.
* Une page de manuel qui redirige vers une page non installée indique quelle page.
* Les fichiers texte dans une page de code d'Europe centrale ou autre page de code nationale, et les fichiers texte DOS, s'ouvrent avec les bons caractères au lieu de symboles à l'intérieur des mots.
* Une entrée de table des matières dont l'ancre se trouve à l'intérieur de sa ligne de titre, comme après une lettre ornée, atterrit au début de cette ligne, et son titre se lit comme la ligne est écrite.
* L'export Markdown n'écrit plus les marqueurs gras ou italiques vides.

##### iOS et Android
* iOS : la lecture à voix haute ne s'arrête plus après le premier paragraphe sur iOS 27.3.
* iOS : fermer un livre téléchargé le maintient fermé.
* Android : les liens, les images et les tableaux ne sont plus mal placés après un emoji sur la même ligne.
* Supprimer un document ouvert de Documents récents le ferme, comme sur Windows.
* iOS : VoiceOver ne propose plus Supprimer deux fois dans Documents récents, et Taille du texte et Pause entre paragraphes dans Paramètres sont chacun un contrôle ajustable.

##### Linux
* La version Linux s'exécute sur Ubuntu 24.04 et sur d'autres systèmes avec sa glibc, à nouveau.
* Un fichier envoyé à une copie en cours d'exécution s'ouvre immédiatement.

### Version 1.1

#### Ajouté

##### Général
* Une traduction hongroise et un guide utilisateur.
* Ouvrir un document à partir d'un lien, sur toutes les plateformes. `F5` le télécharge à nouveau.
* `F5` recharge le document.
* `Ctrl+1` à `Ctrl+9` accèdent à vos neuf premiers documents ouverts.
* `Ctrl+Tab` et `Ctrl+Shift+Tab` changent de document sur macOS et Linux.
* La boîte de dialogue Ouvrir un document et Tous les documents ouvrent chaque document que vous sélectionnez, chacun dans son propre onglet.
* Enregistrer une image à partir du menu contextuel.
* Exporter les signets et notes en tant que texte ou HTML.
* Paramètres du niveau de journalisation et pour savoir si Rechercher sélectionne sa correspondance.
* La touche de raccourci de la fenêtre peut être n'importe quelle touche, définie dans le nouvel onglet Système de Raccourcis clavier.
* La copie indique combien elle a copié, et le texte reste dans le presse-papiers après la fermeture de Paperback.
* Chaque élément de menu a sa propre touche d'accès dans chaque langue.
* Une archive zip illisible s'ouvre sous la forme d'une liste des documents qu'elle contient.

##### Nouveaux Formats
* Word pour Windows 1 et 2, Word pour DOS, Word pour Mac 4 et 5, et les éditions Unicode de Word 6 et 95.
* PowerPoint 95.
* FictionBook compressé (`.fb2.zip`).
* Livres DAISY 3 qui sont uniquement un DTBook dans une archive zip, ou uniquement audio.

##### OCR
* OCR sur Linux, via Tesseract.
* Reconnaître la page actuelle (`Ctrl+Maj+R`) relit la page sur laquelle vous êtes, même si elle contient du texte.
* `Entrée` sur une image lit son texte.
* Le texte reconnu suit la mise en page, et est mémorisé, donc un document numérisé s'ouvre avec son texte.
* OCR par lot peut refaire les pages qui contiennent du texte, lit plusieurs pages à la fois, et s'arrête quand vous fermez le document.

##### Livres audio
* Vitesses jusqu'à 4x partout, mémorisées entre les sessions.
* Contrôles de volume.

##### Documents PDF
* Un nouveau moteur PDF : plus rapide, utilise tous les cœurs du processeur et ne nécessite aucune bibliothèque pdfium.
* Titres trouvés dans les pages sans balises et meilleurs titres.
* Un paramètre pour conserver les en-têtes et pieds de page répétés.

##### Autres Documents
* Word : listes numérotées et à puces, notes de bas de page, notes de fin, commentaires, texte alternatif des images, navigation dans les listes et pages propres à Word.
* OpenDocument : notes de bas de page et commentaires après le texte.
* Titres et auteurs des métadonnées du document dans Word, PowerPoint, OpenDocument, RTF, Markdown et reStructuredText.
* Comics : titre, auteur, types de pages et signets depuis ComicInfo.xml.
* FB2 : titres, table des matières et lignes de vers séparées.
* Les images dans les livres MOBI, KF8 et DAISY compressés peuvent être enregistrées et lues avec OCR.
* Mathématiques délimitées par des dollars dans Markdown.
* Directives Sphinx dans reStructuredText.
* Les images sans description s'affichent en tant que [Image].

##### iOS et Android
* Une ligne Langue dans Paramètres.
* Informations du document affiche votre progression, et le nombre de fichiers et la durée totale d'un audiobook.
* Le mode texte est mémorisé.
* Continuez à lire sans interruption après une Rechercher.
* iOS : mode texte reconstruit pour VoiceOver. Lecture à voix haute parcourt tout le livre, les rotors y accèdent en entier, les listes et tableaux sont de vraies listes et tableaux, les balayages à trois doigts tournent les pages, et le tap à trois doigts affiche la page et le pourcentage.
* iOS : une voix, une vitesse et un ton par livre, à partir de Speech for This Book.
* iOS : documents protégés par mot de passe.
* iOS : partager des livres DAISY compressés et des audiobooks MP3 vers Paperback.
* iOS : le minuteur de veille arrête les audiobooks.
* iOS : slovaque et ukrainien.
* Android : les modifications de vitesse et de ton s'appliquent au paragraphe en cours de lecture, et fonctionnent avec le moteur par défaut du système.
* Android : fonctionne sur les appareils x86_64.

##### macOS
* Une application universelle, native sur Intel et Apple silicon.
* pb est inclus dans l'application.

##### pb
* Convertir par page, un dossier entier, une liste de fichiers (`--files-from`), ou un lien.

#### Changed
* The menu bar is reorganized into eight menus.
* The status bar says "Progression" instead of "Lecture".
* Menu commands announce what they did, instead of being drowned out as the menu closes.
* Updates close Paperback normally and bring it back to the front.
* Huge text files open with a fraction of the memory, and the 4 GB limit is gone.
* MOBI, Word, and HTML conversion, Find All, and All Documents search are faster.
* The Windows executable is 3 MB smaller.

#### Corrigé

##### Général
* Raccourcis de ponctuation sur les dispositions de clavier qui nécessitent Maj pour les taper ; Raccourcis clavier signale tous ceux que votre disposition ne peut pas taper.
* Le focus revient au document après `Win+D`.
* Plantages à l'ouverture de signets pour un nouveau document, dans Trouver tout, et sur certains fichiers MOBI endommagés.
* Rechercher avec expression rationnelle sélectionne la correspondance entière.
* La barre de statut d'un livre audio ne bascule plus entre la progression audio et texte.
* Le nombre de mots inclut le texte lu avec OCR.
* Les pages numérisées n'annoncent plus leur propre image.
* L'option PATH du programme d'installation.
* Les mises à jour Linux trouvent leurs téléchargements, et une AppImage se met à jour en tant qu'AppImage.
* La ligne de commentaire dans les fichiers Word et OpenDocument est traduite.

##### Documents
* Fichiers Windows Write qui s'ouvraient en binaire.
* PDF : texte répété aux sauts de page dans les PDF balisés, deuxième colonnes lues en premier, espaces perdus et tirets de fin de ligne, texte dans les polices Type 3, et contenu des chefs de file de points.
* RTF : terminaisons de lignes CR nues, listes à puces tiret, texte avant le premier paragraphe, texte accentué et CJK, texte perdu après une barre oblique inverse échappée, et RTF enregistré en tant que `.doc`.
* Fichiers Word et PowerPoint avec des conteneurs endommagés que Word ouvre toujours.
* Texte Word dans les modifications suivies, les champs et les cellules de tableau.
* Liens PowerPoint, diapositives sans texte et emoji.
* `<` et `&` dans les cellules de tableau Word, PowerPoint et OpenDocument.
* Fichiers OpenDocument protégés par mot de passe à partir de LibreOffice actuel.
* Fichiers CHM dans leur page de code, et fichiers HTML et DAISY dans leur encodage déclaré.
* Livres DAISY compressés dont les références utilisent la mauvaise casse, et livres DAISY 2.02 lisant uniquement la première phrase d'une section.
* Pages man qui redirigent avec `.so`.
* Matière première Markdown lue comme texte.

##### macOS
* Navigation au début de ligne, activation au clavier et annonces de copie.
* La commande du menu contextuel de VoiceOver ouvre celui de Paperback.
* Les raccourcis de menu ne sont plus annoncés par rapport à ce qu'ils font.

##### iOS et Android
* iOS : le lancement n'est plus interrompu lors de la restauration de gros livres.
* iOS : réouvre l'onglet que vous lisiez, fermer un onglet ne lit plus le livre précédent, et les Documents récents conservent leur ordre.
* iOS : les audiolivres ne sont plus extraits à chaque lancement.
* iOS : les règles de regex du dictionnaire de synthèse vocale acceptent `\1`.
* Android : lecture à voix haute des documents protégés par mot de passe.
* Android : le bouton Précédent en haut ne relit plus le premier paragraphe, et le mode texte ne fait plus sauter le défilement.
* Android : consommation batterie réduite lors de la lecture et en pause.

### Version 1.0

1.0 est la première version sur les cinq plateformes : Windows, macOS, Linux, iOS et Android, avec les applications iOS et Android dans l'App Store et Google Play.

#### Ajouté

##### Général
* Support Linux, en tant que AppImage ou tar.gz, avec intégration au bureau pour que les documents s'ouvrent depuis votre gestionnaire de fichiers.
* Marquez le début d'une sélection avec `Alt+F9`, copiez tout de là à votre position actuelle avec `Alt+F10`, et retournez à la marque avec `Alt+Shift+F9`, pour copier un long passage de texte sans utiliser les flèches Maj. Les trois se trouvent sous Outils > Sélectionner et copier.
* Le raccourci `=` annonce maintenant la page ainsi que le pourcentage, par exemple « 15 %, page 30 », et reste tel qu'il était pour les documents sans numéros de page.
* La boîte À propos affiche maintenant la licence de Paperback et chaque traducteur.
* Une traduction ukrainienne.

##### Nouveaux formats
* Archives de bandes dessinées (`.cbz`).
* Audiobooks M4B, divisés en chapitres.
* Pages de manuel, `man` et BSD `mdoc`, compressés ou non.
* Audiobooks MP3, divisés en chapitres lorsque le fichier les contient.
* Documents reStructuredText.
* Fichiers Windows Write (`.wri`).
* Fichiers WinHelp (`.hlp`).
* Documents Word 6 et Word 95.

##### OCR
* Les pages PDF numérisées peuvent maintenant être reconnues avec l'OCR intégré à Windows et macOS. Appuyez sur `Entrée` sur une page numérisée pour la reconnaître, ou utilisez OCR par lot (`Ctrl+Maj+O`) pour une plage de pages.

##### Navigation
* Les formules MathML dans les fichiers EPUB et HTML sont rendues en AsciiMath via MathCAT. Utilisez `M` ou `Maj+M` pour naviguer dans les formules, puis `Entrée` ou `Espace` pour ouvrir le MathML original dans Affichage des formules.
* Un bouton Trouver tout dans la boîte de dialogue Rechercher, répertoriant chaque ligne contenant une correspondance pour que vous puissiez accéder directement à celle que vous voulez.
* Vues Tableaux, Listes et Pages dans la liste des éléments (`F7`).
* Aller à la ligne, Aller à la page et Aller au pourcentage acceptent maintenant `+n` et `-n` pour se déplacer par rapport à votre position actuelle.
* Les livres EPUB, MOBI et CHM sans titres propres bénéficient maintenant de la navigation par titres à partir de leur table des matières.
* Les livres KF8 (AZW3) supportent maintenant la navigation par sections.
* Les pages EPUB qui ne sont que des images affichent maintenant une ligne pour celles-ci, pour que vous puissiez les atteindre au lieu de les sauter directement.

##### Livres audio
* Contrôles de vitesse de lecture, de la moitié de la vitesse à trois fois plus rapide. Utilisez `Ctrl+Shift+.` et `Ctrl+Shift+,`, ou le menu Outils.
* Les signets et notes dans les livres audio uniquement se souviennent maintenant de l'heure exacte à laquelle vous les avez définis.
* Les positions suivante et précédente (`Alt+Left` et `Alt+Right`) fonctionnent maintenant dans les livres audio.
* La progression dans un livre audio est maintenant mesurée par son enregistrement, de sorte que Aller au pourcentage et la barre d'état correspondent à votre réelle progression.

##### Documents récents
* Un élément Effacer les documents récents dans le sous-menu Documents récents.

##### Documents PDF
* Un paramètre pour garder chaque ligne d'un PDF séparée, plutôt que de les joindre en paragraphes.
* Les images et figures dans les PDF sont maintenant annoncées.
* Les PDF qui contiennent une structure de lecture mais ne balisent aucune de leurs images annoncent maintenant ces images, plutôt que de les omettre entièrement du livre.

##### Vue web
* N'importe quel document peut maintenant être ouvert dans la vue web, pas seulement EPUB, HTML et Markdown.

##### Lisibilité
* Les titres sont maintenant affichés à une taille qui correspond à leur niveau, et les images et les tableaux sont séparés du texte qui les entoure.

##### pb
* `pb --list-formats` liste tous les formats que pb peut lire.
* pb indique maintenant quel fichier il n'a pas pu lire et pourquoi.

#### Corrigé

##### Général
* Un livre réouvert au démarrage se lit maintenant immédiatement, au lieu de rester silencieux jusqu'à ce qu'il soit fermé et réouvert.
* Un document dont le fichier a disparu peut maintenant être supprimé de Tous les documents, au lieu de rester dans la liste quel que soit le nombre de fois où vous confirmez.
* Correction d'un plantage lors de la fermeture de Paperback.
* La fermeture de Paperback masque maintenant la fenêtre immédiatement, au lieu de la laisser à l'écran pendant qu'elle s'enregistre.
* Les gros livres avec peu de formatage s'ouvrent maintenant en environ la moitié du temps.
* Les messages choisis dans un menu, comme « Ce document n'a pas d'audio », ne sont plus interrompus par le lecteur d'écran avant que vous les entendiez.
* L'ouverture d'un document ne laisse plus Rouvrir le dernier fermé activé quand il n'y a rien à rouvrir.
* Paperback ne réessaie plus les documents de votre liste récente qui ont disparu, et limite le nombre de documents récents qu'il stocke.
* L'ancien fichier de paramètres INI est maintenant supprimé une fois qu'il a été transféré au nouveau format.
* Les titres des dialogues de police et de couleur, ainsi que le menu Exporter sous en vietnamien, sont maintenant traduits.
* La mise à jour amène maintenant la fenêtre relancée au premier plan, au lieu de la laisser derrière toutes les autres fenêtres dans Alt+Tab.
* Le retour à la ligne s'applique maintenant immédiatement sur les gros documents, au lieu de recharger la totalité.

##### Navigation
* `Alt+Left` revient maintenant à l'endroit d'où vous avez sauté, plutôt qu'à une position plus ancienne.
* Les sons des signets ne se jouent maintenant que lorsque vous vous déplacez sur un signet, et non lorsque vous atterrissez sur la ligne où il se trouve.
* La fermeture de la table des matières, de la liste des éléments et des boîtes de dialogue Aller à vous place maintenant directement sur la ligne atteinte, au lieu de vous faire attendre que le lecteur d'écran relise la fenêtre.
* Aller à la ligne, Aller à la page et Aller au pourcentage refusent maintenant les nombres situés en dehors du document au lieu d'aller discrètement ailleurs.
* NVDA ne coupe plus l'annonce lorsqu'un document n'a pas de pages.
* Appuyer sur OK dans la table des matières sans vous déplacer va maintenant à l'entrée déjà sélectionnée.
* La table des matières, la liste des éléments et la liste des signets ne ralentissent ni ne se figent plus sur les livres comportant des milliers d'entrées.
* Les flèches Haut et Bas mémorisent maintenant leur colonne par document, au lieu de la conserver lorsque vous changez d'onglet.

##### Audio Books
* La lecture audio utilise désormais `Control+Space` sur macOS, car `Command+Space` est réservé à Spotlight.

##### Documents PDF
* Correction des fichiers PDF exportés depuis Apple Pages qui étaient lus comme du texte brut, sans les titres ni les listes avec lesquels ils avaient été rédigés.
* Correction de la division des paragraphes et des titres PDF à chaque ligne, et de la séparation des mots aux espaces.
* Correction des titres PDF numérotés qui se regroupaient en un seul titre.
* Correction des fichiers PDF dont l'arborescence de structure ne conduisait à aucun texte qui s'ouvrait vide.
* Les lignes définies dans une police à espacement fixe, comme le code, ne sont plus fusionnées dans les paragraphes.
* Les en-têtes et les pieds de page des fichiers PDF ne sont plus lus à voix haute sur chaque page des PDF sans balises.
* Les fichiers PDF qui marquent leurs en-têtes et pieds de page comme du texte ordinaire ne répètent plus le titre et le numéro de page entre deux paragraphes sur chaque page.
* Les fichiers PDF affichent désormais leur vrai titre, plutôt que leur nom de fichier.

##### Livres MOBI/AZW3
* Les gros livres MOBI ne manquent plus de mémoire et ne sont plus coupés après 20 Mo.
* Les livres MOBI et AZW3 s'ouvrent maintenant beaucoup plus rapidement.
* Correction de la perte de la liste des chapitres dans les livres MOBI.
* Correction du texte garbled dans les livres MOBI lors du passage d'un enregistrement à l'autre.

##### Vue web
* La vue web ne charge plus l'intégralité d'un énorme livre à la fois.
* La vue web affiche maintenant les documents en entier lorsque le lecteur les affiche en entier, plutôt que de n'en afficher qu'une partie.

##### Autres formats
* Les livres FictionBook (.fb2) écrits en windows-1251, ce qui est le cas de la plupart d'entre eux, s'ouvrent désormais au lieu de ne pas pouvoir être lus.
* Les livres FictionBook qui utilisent un espace de noms ou une entité HTML qu'ils n'ont jamais déclarés s'ouvrent désormais, au lieu d'être refusés comme étant corrompus.
* Les livres avec des encodages hérités s'ouvrent désormais beaucoup plus rapidement.
* Correction de certains fichiers texte chinois s'ouvrant sous forme de texte garbled.
* Les fichiers OpenDocument protégés par mot de passe demandent désormais leur **Mot de passe**, au lieu d'être signalés comme corrompus.
* Les fichiers PowerPoint hérités protégés par mot de passe s'ouvrent désormais, et les diapositives PowerPoint hérités ne perdent plus leur texte.
* Les fichiers texte brut enregistrés avec une extension `.rtf` s'ouvrent désormais en tant que texte, au lieu de ne pas s'ouvrir avec une erreur.
* Les mots de contrôle RTF n'apparaissent plus sous forme de texte.

#### iOS et Android

Les applications iOS et Android ouvrent tous les formats que la version bureau supporte, et incluent :

* Lecture à voix haute, avec le choix de la voix, de la vitesse et de la hauteur ; un contrôle de la vitesse de parole directement sur la barre de lecture ; et une pause facultative entre les paragraphes.
* Lecture des livres audio DAISY, M4B et MP3, qui continue en arrière-plan et depuis l'écran de verrouillage.
* Navigation par titres, pages, liens, tableaux, listes et plus encore depuis la barre de lecture, ainsi que la table des matières et Rechercher.
* Un minuteur de sommeil, un nombre de mots et un export de document, plus un dictionnaire de parole sur iOS. Sur iOS, l'export se fait par la feuille de partage, donc un livre peut aller vers une autre application ou vers Fichiers, dans un autre format ou exactement tel qu'il est.
* Options de taille du texte, d'espacement et de texte à contraste élevé.
* Raccourcis clavier qui correspondent à la version bureau.

### Version 0.9.2
* Les livres audio ne font plus lire par votre lecteur d'écran une succession d'espaces lorsque vous donnez le focus au champ de texte.
* Les livres audio nomment maintenant le fichier à mesure que vous les parcourez par section.
* Les livres audio rapportent maintenant leur durée réelle, au lieu de prétendre que chaque fichier qu'ils contiennent dure 24 heures.
* Fermer la Vue web avec Escape ne déclenche plus une alerte de débogage après avoir suivi un lien à l'intérieur.
* Copier après Sélectionner tout vous donne maintenant le document entier, au lieu de seulement la partie actuellement chargée.
* Rechercher accède maintenant directement à la ligne qu'il a trouvée, au lieu de vous faire écouter le lecteur d'écran relire la fenêtre pendant que le focus revient au livre.
* Correction des EPUB qui contiennent un bloc ZIP64 aberrant refusant de s'ouvrir avec « En-tête de fichier local invalide ».
* Correction des longs documents revenant à leur début pendant qu'un lecteur d'écran les lisait continuellement.
* Les liens dans la Vue web vous font maintenant aller à la section vers laquelle ils pointent, au lieu d'échouer avec « Fichier non trouvé ».
* L'annonce automatique « Document rechargé » n'interrompt plus votre lecteur d'écran en pleine phrase, attendant plutôt qu'il termine ce qu'il disait.
* L'onglet Général de la boîte de dialogue Paramètres parcourt maintenant ses options dans l'ordre dans lequel elles apparaissent à l'écran, avec le canal de mise à jour directement après l'option de vérification des mises à jour.
* Windows affichera maintenant toujours « Paperback » dans le menu Ouvrir avec, au lieu de la ligne d'accroche complète du programme.
* Nombre de Mots et Informations du document affichent maintenant combien de fichiers contient un livre audio et sa durée totale.

### Version 0.9.1
* Les sons des signets et des notes sont maintenant lus sur macOS.
* Les livres DAISY lisent maintenant leur audio sur macOS, au lieu de s'ouvrir et de suivre leur chronologie en silence.
* Correction des guillemets courbes, des tirets cadratins et des caractères similaires qui disparaissaient des documents RTF, collant les mots voisins entre eux.
* Correction des images RTF qui divulguaient leurs données brutes dans le document sous forme de texte brouillé.
* Correction du sous-menu Documents récents conservant des entrées obsolètes jusqu'à ce que quelque chose d'autre ne le reconstruise.
* Les accélérateurs clavier sont de retour dans chaque traduction, les menus russes ont à nouveau un accès au clavier.
* Les grands documents CHM s'ouvrent maintenant jusqu'à sept fois plus rapidement.
* Les documents ouverts sont maintenant enregistrés auprès de Windows, ils s'affichent donc dans la liste de saut de la barre des tâches et dans la liste récente du menu Démarrer.
* Les Paramètres ont été renommés (anciennement Options), pour correspondre aux applications mobiles et, sur macOS, à la convention de la plateforme.
* Paperback se souvient maintenant de la position de sa fenêtre, de sa taille et de son état maximisé entre les exécutions.
* Les formes plurielles sont maintenant traduites, les messages qui comptent les choses se lisent correctement dans les langues qui nécessitent plus d'une forme.
* La sélection du fichier ncc.html d'un livre DAISY ouvre maintenant le livre audio complet au lieu de simplement son texte.
* Les noms d'actions de la boîte de dialogue Personnaliser les raccourcis clavier peuvent maintenant être traduits.
* Le titre du document vient maintenant en premier dans la barre de titre, les livres ouverts peuvent être distingués dans la barre des tâches et Alt+Tab.
* La boîte de dialogue de mise à jour est maintenant traduite.

### Version 0.9.0

#### Ajouté

##### Général
* Un outil CLI, appelé pb, pour convertir rapidement n'importe quel format supporté par Paperback en HTML, Markdown ou texte brut.
* Une option pour recharger les documents qui ont été modifiés par d'autres programmes sur le disque.
* Une option Afficher la source pour ouvrir la source d'un document dans un nouvel onglet, utile par exemple pour modifier du Markdown.
* Le texte du document est maintenant paginé, ce qui signifie que vous pouvez charger des livres avec des dizaines de millions de mots en seulement quelques secondes. Veuillez signaler tout problème trouvé avec ceci.

##### Prise en charge des plateformes
* Prise en charge d'ARM64 Windows !
* Prise en charge native de macOS !
* Un bouton bascule en plein écran.

##### Boîte de dialogue Tous les documents
* Un bouton de localisation pour localiser les livres manquants dont le chemin vient de changer.
* Un filtre d'état et une barre d'état, pour que vous puissiez filtrer par état du document et voir combien de documents sont affichés et sélectionnés.
* Le raccourci `Ctrl+Maj+A` pour désélectionner tous les documents.

##### Options et Lisibilité
* Un onglet Lisibilité, avec les options suivantes :
    * Retour à la ligne (déplacé depuis Général) ;
    * Rendu des tableaux en ligne (nouveau dans cette version, voir ci-dessous) ;
    * Police ;
    * Couleur de fond ;
    * Interligne ;
    * Espacement entre les paragraphes ;
    * Espacement des lettres ;
    * Alignement du texte.
* Un élément de menu Retour à la ligne et un raccourci clavier correspondant.
* Un bouton bascule pour déterminer comment vous souhaitez afficher les tableaux, et unification de l'affichage des tableaux entre les documents.

##### Navigation
* Prise en charge de la navigation par conteneur.
* Une option pour déplacer automatiquement le curseur au début de la ligne lors de la navigation entre les lignes, similaire au mode de navigation dans les lecteurs d'écran.
* Le raccourci clavier égal pour annoncer votre pourcentage actuel dans un document.

##### Signets
* Signets temporaires : vous pouvez en avoir un par document, et ils persistent. Utilisez la barre oblique pour en définir un et la barre oblique inversée pour y accéder.

##### Nombre de Mots
* Temps de lecture estimé dans la boîte de dialogue Nombre de mots, ainsi que la possibilité de définir votre vitesse de lecture pour rendre cette métrique vraiment utile.
* Si une sélection est active lorsque vous ouvrez la boîte de dialogue Nombre de mots, le nombre de mots sélectionnés s'affichera maintenant.

##### Raccourcis clavier
* La possibilité de personnaliser tous les raccourcis clavier de l'application par le biais d'une simple boîte de dialogue.
* Un raccourci clavier configurable pour restaurer Paperback à partir de la barre d'état système.

##### Langue
* Néerlandais, finnois et polonais.

##### Exporter
* Menu Exporter développé pour permettre l'exportation en HTML et Markdown, en plus du texte brut.

##### Mise à jour
* Un bouton Annuler dans la boîte de dialogue de mise à jour en cours.
* Le programme de mise à jour valide désormais que le fichier téléchargé n'a pas été altéré.

##### Vue web
* La vue web s'ouvre maintenant à votre position de lecture actuelle.

##### Livres DAISY
* Prise en charge des livres DAISY 2.0.
* Prise en charge de la lecture audio DAISY 2.02.

##### Audio Books
* The ability to play audio books, currently supporting both DAISY audio (including DAISY audio + text) and zips of audio files.
* Keyboard shortcuts and menu items to play/pause narration, seek forward and backward, and adjust the seek amount.
* Options to sync the reading caret to audio playback, set the audio seek amount, and choose whether seeking past the end of a chapter continues into the next.

##### Documents CHM
* Support des listes, des éléments de liste, des figures et des images.

##### PowerPoint
* Les documents PowerPoint prennent désormais en charge les tableaux.

#### Corrigé

##### Général
* Les documents encodés dans les anciens encodages CJK, tels que GBK, Big5 et Shift_JIS, s'affichent maintenant correctement au lieu d'être transformés en charabia.
* « Rouvrir le dernier fermé » tentant de rouvrir le fichier readme fourni.
* Votre onglet sélectionné ne recevant pas correctement le focus après le redémarrage de Paperback.
* Gestion par Paperback des fichiers sur les lecteurs réseau Windows : appuyer sur Afficher le fichier dans le dossier met maintenant correctement en avant le fichier sur le stockage réseau, et les chemins ne contiennent plus de caractères étranges.
* Les fichiers .paperback ne seront plus chargés de force lors de la restauration de document ; au lieu de cela, vous serez invité à confirmer lorsqu'un fichier est trouvé.
* Ouvrir le dossier contenant met maintenant en avant le fichier donné dans l'explorateur.
* L'ouverture du fichier readme respectera maintenant votre langue sélectionnée.
* L'interface utilisateur de Paperback s'adaptera maintenant correctement sur les écrans haute DPI.
* Le menu se met maintenant à jour correctement, et le focus se déplace vers le contrôle de texte, lors de l'ouverture de l'aide dans Paperback.
* Passage à une méthode beaucoup plus sécurisée de communication interprocessus sur Windows.
* Le titre du document actif sera maintenant lu lors du basculement entre les onglets.
* Utilisation mémoire réduite sur les documents volumineux en réduisant de moitié la taille des tables d'index internes par caractère.

##### Dialogue Tous les documents
* Échap ne ferme pas les dialogues Informations du document et Tous les documents.
* La barre de titre ne se met pas à jour après la fermeture d'un document à partir du dialogue tous les documents.
* Readme.html ne sera plus ajouté à votre liste tous les documents lorsqu'il est ouvert via Maj+F1.
* La suppression de documents du dialogue documents récents fermera maintenant également leur onglet actif.
* Votre filtre de recherche est maintenant conservé après la suppression d'un document.

##### Navigation
* Annonce de texte de ligne incorrect lors de la navigation par page dans certaines situations.
* Aller à la ligne, Aller à la page et Aller au pourcentage plaçant votre curseur à la mauvaise position dans les grands documents.
* Rechercher et Rechercher le suivant ne respectant pas la fenêtre du document chargé dans les grands documents.

##### Signets
* Les sons des signets/notes devraient maintenant se reproduire correctement en exclusivité lorsque vous naviguez sur un mot en contenant un.

##### Lisibilité
* L'application du retour à la ligne vous ramène au début de votre document.

##### Vue web
* La boîte de dialogue Vue web n'était pas redimensionnable et s'ouvrait à une très petite taille initiale.
* Les images doivent maintenant s'afficher correctement dans la vue web intégrée.

##### Updater
* The updater now properly shows the content of markdown code tags in release notes.

##### Livres DAISY
* Les livres DAISY affichant des informations incorrectes dans la barre d'état.
* Chargement des livres DAISY avec des déclarations d'encodage incorrectes.

##### Documents RTF
* Analyse des documents RTF contenant des caractères non-latins.
* Groupes RTF `\pict` afin que les données d'image intégrées ne s'échappent plus dans le texte du document.

##### Livres Mobi/AZW3
* Les ancres Filepos dans les livres Mobi divisant les balises HTML et introduisant du contenu indésirable dans le texte du livre.
* Les liens dans les anciens livres Mobi.
* Analyse AZW3 considérablement améliorée.

##### Documents Word
* Les documents Word avec des noms de styles spécifiques à la locale ne restituent pas correctement leurs titres.

##### Documents HTML/XHTML
* Les éléments dl, dt et dd ne produisant pas de sauts de ligne dans les documents XHTML.

##### Documents PDF
* Paperback bascule désormais vers l'extraction de texte brut pour les PDF mal étiquetés.
* Les documents PDF contenant des caractères de contrôle dans leurs titres et/ou signets ne font plus planter Paperback à l'ouverture.

### Version 0.8.5
* Ajout de la prise en charge des pages pour les livres epub.
* Ajout de la prise en charge des documents Microsoft Office chiffrés. Actuellement, Word ancien, Word moderne et PowerPoint moderne sont pris en charge, PowerPoint ancien étant prévu pour l'avenir.
* Ajout de la prise en charge des documents Microsoft Word hérités !
* Ajout de la prise en charge des présentations PowerPoint anciennes !
* Ajout de la prise en charge des livres mobi et AZW3 !
* Ajout de la prise en charge des fichiers PDF balisés !
* Ajout du raccourci Ctrl+Q pour quitter l'application.
* Ajout de la prise en charge des livres compressés de Bookshare (DAISY et Word) !
* Le texte alternatif des images intégrées devrait désormais s'afficher correctement.
* Les documents CHM prennent désormais correctement en charge la navigation des liens internes.
* Correction du problème « Aller à la page » étant décalé de 1.
* Correction de la touche Échap qui ne fonctionnait pas pour fermer la boîte de dialogue Ouvrir sous.
* Correction du menu contextuel du lecteur ne s'affichant pas au clic droit ou à la touche Applications.
* Correction du mauvais document parfois mis en focus à l'ouverture de documents depuis la ligne de commande.
* Les fichiers PDF contenant uniquement des images sont à nouveau détectés et vous alertent de leur existence.
* Il est maintenant possible de naviguer dans les images et les figures avec G/Maj+G et F/Maj+F, respectivement.
* Paperback respectera désormais votre paramètre de mode sombre de l'application.
* Suppression de la prise en charge de DAISY XML, car elle n'est plus nécessaire.
* Retour à la navigation native Win32 par première lettre dans l'arborescence de la table des matières.
* La boîte de dialogue d'erreur de chargement affiche désormais des messages d'erreur plus détaillés.
* La vue web s'ouvrira désormais beaucoup plus rapidement et en douceur.

### Version 0.8.2
* Ajout de la prise en charge des pages pour les documents RTF !
* Correction d'un bug où l'ouverture de la Vue web dans les ePubs contenant des liens externes les activait automatiquement.
* Correction d'un bug où l'analyseur RTF n'ajoutait pas d'espace entre les mots dans de rares cas.
* Correction des paragraphes divisés en plusieurs lignes courtes dans certains documents PDF.
* Les documents PDF ont maintenant une prise en charge de base de la navigation par lien et titre !
* Les tabulations et sauts de ligne RTF sont maintenant rendus exactement comme ils apparaissent dans le document.
* Retour à la bibliothèque pdfium éprouvée pour l'analyse des PDF, rendant le rendu des PDF beaucoup plus fiable à nouveau.

### Version 0.8.1
* Added Ctrl+Maj+T to Rouvrir le dernier fermé.
* The Tous les documents dialog now supports selecting multiple documents to open at once.
* Fixed a few bugs with the RTF parser.
* Fixed file paths containing non-ASCII characters (such as Bosnian š, č, ć, ž) becoming corrupted when opening a file via a second Paperback instance.
* Fixed PDF text being read in the wrong order, and incorrect spacing around capitalized words.
* Fixed slow document loading when opening large files.
* Fixed the localization of the Yes/No buttons in confirmation dialogs.

### Version 0.8.0
* Ajout des traductions en japonais, chinois simplifié et vietnamien !
* Ajout d'un programme de mise à jour automatique qui remplacera désormais votre version actuellement installée de Paperback au lieu de simplement télécharger la nouvelle version !
* Ajout d'un retour sonore facultatif pour atteindre un signet ou une note, merci à Andre Louis pour les sons !
* Ajout de la prise en charge des documents RTF !
* Ajout de la prise en charge des documents DAISY XML.
* Ajout de la prise en charge des fichiers Flat Open Document Text !
* Ajout de la prise en charge des présentations Flat Open Document !
* Ajout de la prise en charge des séparateurs avec s et shift+s.
* Tout mouvement supérieur à 300 caractères ajoutera désormais automatiquement à votre historique de navigation.
* Correction de la restauration de la fenêtre de Paperback à partir de la barre d'état système.
* Correction des documents Markdown affichant du texte brut au lieu du HTML rendu dans la Vue web.
* Correction du rendu incorrect des tableaux dans les fichiers Markdown.
* Les PDF contenant uniquement des images vous avertissent désormais de leur existence lorsque vous tentez d'en charger un.
* Intégration correcte des informations de version dans l'exécutable Paperback.
* Répartition de la boîte de dialogue des options en onglets pour faciliter l'utilisation et la navigation.
* Passage à Hayro pour l'analyse des PDF, ce qui améliore la fiabilité, la vitesse et réduit le nombre de DLL.
* Réécriture de l'intégralité de l'application en Rust. La nouvelle base de code est plus sécurisée, charge les documents plus rapidement et est plus facile à maintenir et à étendre.
* Le menu contextuel du contrôle de texte inclura désormais des actions spécifiques au lecteur au lieu d'éléments génériques tels que couper et coller.

### Version 0.7.0
* Added table support for HTML and XHTML-based documents! Navigate between tables using T and Shift+T, and press Enter to view one in a webview.
* Added a basic web rendering feature! Press Ctrl+Maj+V to open the current section of your document in a web-based renderer, useful for content like complex formatting or code samples.
* Added a Russian translation, thanks Ruslan Gulmagomedov!
* Added a Tout effacer button to the Tous les documents dialog.
* The update checker now displays release notes when a new version is available.
* Fixed restoring the window from the system tray.
* Fixed Yes/No button translations in confirmation dialogs.
* Fixed loading configs when running as administrator.
* Fixed comment handling in XML and HTML documents.
* Fixed TOC parsing in Epub 2 books.
* Fixed navigating to the next item with the same letter in the table of contents.
* Fixed the find dialog not hiding properly when using the next/previous buttons.
* Fixed epub TOC's occasionally throwing you to the wrong item.
* Fixed various whitespace handling issues in XML, HTML, and pre tags.
* Fixed off-by-one error in link navigation.
* Fixed some books having trailing whitespace on their lines.
* Fixed various parser issues.
* Bookmark-related menu items as well as the elements list are now properly disabled when no document is open.
* Improved list handling in various document formats.
* Improved the translation workflow for contributors.
* Many internal refactors, moving the majority of the application's business logic from C++ to Rust for improved performance and maintainability.

### Version 0.6.1
* Ajout de la prise en charge des PDF protégés par mot de passe !
* Ajout d'une fonctionnalité très basique de navigation vers la position précédente/suivante. Si vous appuyez sur Entrée sur un lien interne et que cela déplace votre curseur, cette position sera maintenant mémorisée et pourra être consultée avec les flèches Alt+Gauche/Droite.
* Ajout d'une liste d'éléments ! Actuellement, elle affiche uniquement un arborescence de tous les titres de votre document ou une liste de liens, mais il est prévu de l'étendre à l'avenir.
* Ajout d'une option pour démarrer Paperback en mode maximisé par défaut.
* Correction des liens dans certains documents Epub qui ne fonctionnaient pas correctement.
* Correction de l'analyse des TDM Epub contenant des chemins d'accès relatifs.
* Correction de certains documents Epub n'affichant pas de titre ou d'auteur.
* Correction des titres de certains chapitres Epub ne s'affichant pas correctement dans le dialogue de la TDM.
* Correction de l'impossibilité d'utiliser la barre d'espace pour activer les boutons OK/Annuler dans le dialogue de la TDM.
* Amélioration de la gestion des titres dans les documents Word.
* Vous recevrez maintenant une rétroaction vocale si la liste des documents récents est vide lorsque vous essayez d'afficher le dialogue.

### Version 0.6.0
* Une nouvelle option pour afficher le menu Aller à dans une forme beaucoup plus compacte a été ajoutée au dialogue Options, cochée par défaut.
* Ajout d'une option pour faire que la navigation par éléments structurels se répète.
* Ajout d'une option au menu Outils pour ouvrir le dossier contenant le document actuellement actif.
* Ajout d'un système de mise à jour assez simple, mais très efficace.
* Ajout d'une fonction minuteur de veille basique, accessible avec Ctrl+Maj+S.
* Ajout de la prise en charge de l'analyse des ebooks FB2 !
* Ajout de la prise en charge de l'analyse des présentations OpenDocument !
* Ajout de la prise en charge de l'analyse des fichiers OpenDocument Text !
* Les Signets peuvent maintenant être définis pour marquer une ligne entière, ou pour marquer uniquement du texte spécifié. Si vous n'avez pas de sélection active lors de la création d'un signet, le comportement est comme avant la version 0.6, et il marquera la ligne entière. Cependant, si vous sélectionnez du texte, seul ce texte sera inclus dans le signet.
* Les Signets peuvent maintenant avoir des notes de texte optionnelles attachées ! Naviguez entre les signets contenant des notes avec N et Maj+N, ou ouvrez le dialogue Signets et notes avec tous les signets, uniquement les notes, ou uniquement les signets sans notes sélectionnés avec des raccourcis clavier spécifiques.
* Les Signets dans le dialogue Signets et notes n'auront plus d'ennuyant préfixe « signet x ».
* Les livres Epub contenant du contenu HTML se faisant passer pour du XML seront maintenant traités correctement.
* Correction du chargement de grands documents Markdown.
* Correction de l'appui sur la barre d'espace dans la vue en arborescence de la table des matières activant le bouton OK.
* Correction de la gestion des espaces blancs au début des balises pre dans les documents HTML et XHTML.
* Correction du contrôle de texte ne regagnant parfois pas le focus lors du retour à la fenêtre de Paperback.
* Correction du champ de texte du dialogue Aller au pourcentage ne mettant pas à jour la valeur du curseur.
* Correction du rendu des ID HTML personnalisés dans les documents Markdown.
* Le HTML à l'intérieur des blocs de code Markdown sera maintenant rendu correctement.
* Si vous chargez un livre avec un paramètre de ligne de commande tandis qu'une instance Paperback existante est en cours d'exécution, vous n'obtiendrez plus d'erreur si le chargement de votre document prend plus de 5 secondes.
* Si vous exécutez Paperback en tant qu'administrateur, la configuration sera maintenant correctement chargée et enregistrée.
* Il est maintenant possible de supprimer un signet directement à partir du dialogue Signets et notes.
* Il est maintenant possible d'importer et d'exporter vos Signets et votre position de lecture pour un document particulier. Le fichier généré est nommé d'après le fichier avec une extension .paperback. Si un tel fichier est trouvé dans le même répertoire qu'un fichier lors de son chargement, il sera automatiquement chargé. Sinon, vous pouvez les importer manuellement à l'aide d'un élément dans le menu Outils.
* Les Liens à l'intérieur des documents sont maintenant entièrement pris en charge ! Utilisez k et maj+k pour vous déplacer vers l'avant et vers l'arrière à travers eux, et appuyez sur Entrée pour ouvrir/activer un lien.
* De nombreuses refactorisations internes, rendant l'application plus rapide et l'exécutable plus petit.
* Le contenu Markdown est maintenant prétraité afin d'être conforme à CommonMark avant le rendu.
* La navigation par Listes et leurs éléments est maintenant entièrement prise en charge ! Utilisez L et Maj+L pour naviguer dans les Listes elles-mêmes, et I et Maj+I pour naviguer dans les éléments de liste.
* La touche Suppr du pavé numérique fonctionne maintenant pour supprimer des documents de la barre d'onglets en plus de la suppression normale.
* Paperback peut maintenant optionnellement se minimiser dans votre plateau système ! Cette option est désactivée par défaut, mais l'activer fera que l'option Minimiser dans le menu Système mettra Paperback dans votre plateau, pouvant être restauré en cliquant sur l'icône générée.
* Paperback est maintenant entièrement traduisible ! La liste des langues qu'il supporte est actuellement assez petite, mais elle grandit constamment !
* Paperback a maintenant un site officiel, à [paperback.dev](https://paperback.dev) !
* Les documents PPTX afficheront maintenant une table des matières basique, contenant toutes les diapositives.
* Le chemin complet du document ouvert sera maintenant affiché dans le dialogue Informations du document.
* Le programme d'installation inclut maintenant une option pour afficher le fichier readme dans votre navigateur après l'installation.
* La liste des Documents récents a été considérablement agrandie ! Au lieu de vous montrer simplement les 10 derniers documents que vous avez ouverts, elle affichera maintenant un nombre personnalisable, les autres documents que vous avez jamais ouverts étant accessibles via un petit dialogue.
* Diverses petites améliorations des analyseurs dans l'ensemble, notamment l'ajout d'une ligne vide entre les diapositives dans les présentations PPTX, la correction de la gestion des sauts de ligne à l'intérieur des paragraphes dans les documents Word, et l'ajout de puces aux éléments de liste.

### Version 0.5.0
* Ajout de la prise en charge des documents Microsoft Word !
* Ajout de la prise en charge des présentations PowerPoint !
* Correction de certains éléments de menu qui n'étaient pas désactivés sans documents ouverts.
* Correction de l'orientation du curseur Aller au pourcentage.
* Correction de la table des matières dans les livres Epub avec chemins de fichiers codés en URL et/ou identifiants de fragment.
* Correction du blanc supprimé des titres XHTML de manière bizarre.
* Correction de la gestion des espaces blancs à l'intérieur des balises pre imbriquées dans les documents HTML.
* Les documents HTML et Markdown supportent maintenant la fonctionnalité de table des matières ! Lorsque vous chargez un document HTML/Markdown, Paperback construira sa propre table des matières à partir de la structure des titres de votre document, et l'affichera dans la boîte de dialogue `Ctrl+T`.
* Les documents HTML auront désormais le titre défini dans la balise title, s'il existe. Sinon, ils continueront à utiliser le nom de fichier sans l'extension.
* Passage de UniversalSpeech à l'utilisation d'une région dynamique pour signaler la parole. Cela signifie que plus aucune DLL de lecteur d'écran n'est fournie avec le programme, et plus de lecteurs d'écran seront désormais pris en charge, comme Microsoft Narrator.
* Changement des bibliothèques zip pour permettre l'ouverture d'un plus large éventail de livres epub.
* La boîte de dialogue vous demandant si vous souhaitez ouvrir votre document en tant que texte brut a été complètement refaite, et elle vous permet désormais d'ouvrir votre document en tant que texte brut, HTML ou Markdown.
* La boîte de dialogue Aller au pourcentage inclut désormais un champ de texte vous permettant de saisir manuellement un pourcentage pour accéder à.
* L'analyseur HTML reconnaît désormais dd, dt et dl comme éléments de liste.
* La table des matières dans les livres Epub sera à nouveau préservée exactement.
* L'espace insécable Unicode est désormais pris en compte lors de la suppression des lignes vides.
* Vous ne serez plus invité à choisir comment ouvrir un fichier non reconnu à chaque fois que vous le chargez, seulement la première fois.

### Version 0.4.1
* Added an optional start menu icon to the installer.
* The table of contents should now be cleaner in a few cases, for example if you have a child and parent item with the same text at the same position you'll now only see the parent item.
* Fixed the table of contents in certain CHM documents.
* Fixed the table of contents in Epub 3 books with absolute paths in them.
* CHM documents should now show their title as set in the metadata file.

### Version 0.4.0
* Ajout de la prise en charge des fichiers CHM!
* Ajout de la prise en charge des signets! Vous pouvez avoir autant de signets que vous le souhaitez dans autant de documents que vous le souhaitez. Vous pouvez naviguer vers l'avant et vers l'arrière à travers eux avec b et Maj+b, en définir un avec Ctrl+Maj+b, et afficher une boîte de dialogue pour accéder à un signet spécifique avec Ctrl+b.
* Ajout d'un programme d'installation aux côtés du fichier zip portable! Le programme d'installation installera Paperback dans votre répertoire Program Files et configurera automatiquement les associations de fichiers pour vous.
* Les fichiers texte avec BOM doivent maintenant être décodés correctement, et le BOM ne s'affichera plus au début du texte non plus.
* Ajout de beaucoup plus d'informations à la barre d'état. Elle affichera maintenant votre ligne actuelle, caractère et pourcentage de lecture.
* Les commentaires HTML, ainsi que le contenu des balises script et style, ne s'affichent plus dans la sortie texte.
* Si vous transmettez un chemin d'accès relatif à Paperback sur la ligne de commande, il le résoudra maintenant correctement.
* Le déplacement en pourcentage est maintenant géré par sa propre boîte de dialogue basée sur un curseur, accessible avec Ctrl+Maj+g.
* Les documents sans titres ou auteurs connus auront maintenant toujours une valeur par défaut.
* La logique de sauvegarde de position est maintenant beaucoup plus intelligente et ne devrait écrire sur le disque que si absolument nécessaire.
* Le document sur lequel vous aviez le focus lorsque vous avez fermé Paperback est maintenant mémorisé lors des redémarrages d'application.
* L'entrée dans les boîtes de dialogue « Aller à la ligne » et « Aller à la page » doit maintenant être assainie plus strictement.
* Navigation dans la table des matières fixée dans les livres EPUB 3 avec des chemins d'accès relatifs dans leurs manifestes.

### Version 0.3.0
* Correction de la table des matières dans les livres epub avec des manifestes codés en URL.
* Correction de la navigation par titres dans les documents HTML contenant des caractères Unicode multibytes.
* Correction de la consommation élevée du CPU dans les documents avec de longs titres en raison d'une régression dans wxWidgets.
* Correction du chargement des fichiers texte UTF-8.
* Correction des éléments TOC imbriqués dans les livres Epub plaçant votre curseur à la mauvaise position.
* Correction d'un plantage à la fermeture de l'application dans certains cas.
* Ajout d'une case à cocher dans la boîte de dialogue Options pour activer ou désactiver le retour automatique à la ligne!
* Il est maintenant possible de faire un don au développement de Paperback, soit via le nouvel élément Donate dans le menu Aide, soit via le lien sponsor this project au bas de la page principale du référentiel GitHub.
* Les documents Markdown auront maintenant toujours un titre, et Paperback devrait maintenant être capable de charger pratiquement n'importe quel fichier Markdown.
* Les documents PDF auront maintenant toujours un titre, même si les métadonnées sont manquantes.
* Passage aux bibliothèques PDF utilisées dans Chromium, conduisant à une analyse PDF beaucoup plus fiable dans tous les cas.
* Vous ne pouvez maintenant avoir qu'une seule instance de Paperback s'exécutant à la fois. L'exécution de `paperback.exe` avec un nom de fichier alors qu'il est déjà en cours d'exécution ouvrira ce document dans l'instance déjà en cours d'exécution.
* Vous pouvez maintenant appuyer sur Suppr sur un document dans le contrôle d'onglet pour le fermer.

### Version 0.2.1
* Ajout du nombre total de pages à l'étiquette de page dans la boîte de dialogue Aller à la page.
* Possibilité de naviguer en appuyant sur Tab du contenu du document à votre liste de documents ouverts.
* Correction d'un problème où les raccourcis de navigation par titres ouvraient parfois les Documents récents si vous en aviez suffisamment.
* Paperback supprime désormais les tirets conditionnels inutiles de la sortie de texte.
* Correction d'un problème où la navigation par titres vous plaçait parfois sur le mauvais caractère.

### Version 0.2.0
* Ajout de la prise en charge des documents Markdown !
* Ajout de la prise en charge des documents PDF, y compris la possibilité de naviguer entre les pages !
* Ajout de touches de clavier pour naviguer par titres dans le contenu HTML, y compris les livres EPUB et les documents Markdown. Ces touches ont été conçues pour fonctionner de manière similaire à un lecteur d'écran.
* Correction du chargement des EPUB avec des noms de fichiers codés en URL dans leurs manifestes.
* Correction du chargement des livres EPUB 3 avec XHTML intégré à l'intérieur.
* Un message est maintenant énoncé si le document ne prend pas en charge une table des matières ou des sections, au lieu que les éléments du menu soient désactivés.
* Ajout d'un menu de documents récents ! Il stocke actuellement vos 10 derniers documents ouverts, et l'appui sur Entrée sur l'un d'eux l'ouvrira pour la lecture.
* Réécriture complète de la boîte de dialogue Rechercher, la rendant beaucoup plus simple à utiliser, tout en ajoutant un historique de vos 25 dernières recherches et la prise en charge des expressions régulières !
* Les documents précédemment ouverts sont maintenant mémorisés lors du redémarrage de l'application. Ceci est configurable via le nouvel élément Options du menu Outils.
* Ajout de Maj+F1 pour ouvrir le fichier Lisez-moi directement dans Paperback lui-même.

### Version 0.1.0
* Version initiale.
