# Changelog

Toutes les évolutions notables de rustty sont consignées ici. Le format suit
[Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le projet respecte
[SemVer](https://semver.org/lang/fr/).

## 0.1.0-alpha.199 — 2026-12-11 · « Double licence MIT ou Apache 2.0 »

- rustty passe de GPL-3.0-only à la double licence **MIT OR Apache-2.0**, au choix de l'utilisateur, comme les autres projets de l'écosystème Silex (rustty en est le terminal).
- `LICENSE` (GPL) est remplacé par `LICENSE-MIT` et `LICENSE-APACHE` ; `license = "MIT OR Apache-2.0"` dans `Cargo.toml`, hérité par les six crates.
- README : section « Licence » réécrite (double licence, clause de contribution, polices inchangées, dépendances dont `option-ext` sous MPL-2.0, non modifiée) ; spec et plan de conception mis en accord.
- Inventaire des 391 dépendances : toutes permissives, sauf `option-ext` (MPL-2.0, copyleft par fichier, utilisée telle quelle). Les licences des polices embarquées ne changent pas.
- Note : 610 lignes réparties sur 13 fichiers (dont `macos_app.rs`) proviennent du commit `0cf2c46` (auteur `8@rney`) ; le changement vaut pour elles avec l'accord de cet auteur.

## 0.1.0-alpha.198 — 2026-12-03 · « La confirmation suit sa cible »

- Pendant qu'une modale de confirmation est ouverte, un panneau peut se fermer tout seul (programme terminé, erreur interne) et décaler les onglets. La demande en attente suit désormais l'onglet ou le panneau visé (ou l'onglet gardé pour « Fermer les autres onglets ») : Entrée ferme ce qu'on a demandé, pas l'onglet voisin.
- Si la cible de la demande disparaît d'elle-même, la modale se ferme sans rien faire au lieu de rester affichée pour un onglet ou un panneau qui n'existe plus. « Quitter rustty ? » n'est pas concerné.

## 0.1.0-alpha.197 — 2026-12-03 · « Modale de confirmation floutée »

- Les demandes de confirmation de fermeture (panneau, onglet, autres onglets, fenêtre, quand un programme tourne encore et que `confirm_close_with_running_children` vaut `true`) quittent le bandeau jaune du bas pour une **modale** : une boîte centrée dont le message dit ce qui va fermer (« Fermer ce panneau ? Un programme y tourne encore. », « Quitter rustty ? Des programmes tournent encore. »…), l'aide « Entrée pour confirmer, Échap pour annuler », et deux boutons « Annuler » / « Fermer » (« Quitter » pour la fenêtre) qui s'éclaircissent au survol.
- Derrière la boîte, **toute la fenêtre est floutée et assombrie** par le GPU : la scène est rendue dans une texture, réduite au quart (chaque pixel compte, rien ne scintille), floutée en deux passes gaussiennes, agrandie avec un voile à 45 % de noir. Aucun coût quand aucune modale n'est ouverte ; les textures ne sont créées qu'au changement de taille et rendues à la fermeture.
- La modale prend tout : clavier (Entrée, Échap, le reste est avalé), souris (clic hors des boutons, molette, onglets, barre de titre, pastilles, bords de fenêtre sans effet), glissers en cours annulés à l'ouverture, menu contextuel et infobulles fermés, curseur flèche ; à la fermeture le curseur reprend la forme de ce qu'il survole. Un bandeau d'erreur de configuration reste au fond, flouté, et réapparaît ensuite.
- `rustty-render` : étage `Blur` (`pipeline/blur.rs`, `shaders/blur.wgsl`) et chrome `dialog` (`layout_dialog`, `dialog_chrome`, `DialogLayout::hit`) ; nouvelle image de référence `confirm_dialog.png` et tests par pixels du flou ; le bandeau perd sa variante `Confirm`.
- Documentation : README (« Modale de confirmation »), `docs/e2e.md` (section dédiée), spec et plan dans `docs/superpowers/`.

## 0.1.0-alpha.196 — 2026-12-03 · « Barre de titre : boutons de taille de police »

- Deux boutons de plus à gauche de la barre de titre, après le dossier : A− (`text_decrease`) et A+ (`text_increase`) réduisent et agrandissent la police du panneau actif d'un point par clic, exactement comme `decrease_font_size` et `increase_font_size` (`ctrl+moins`, `ctrl+plus`) ; `ctrl+0` rend la taille configurée.
- Tables `[titlebar.buttons.font_smaller]` et `[titlebar.buttons.font_bigger]` : `visible` et toutes les clés de `[titlebar.button]`, bornes validées sous leur nom ; masquer un bouton rend sa place au titre.
- Police d'icônes Material régénérée avec neuf glyphes ; images de référence de la barre et de la fenêtre mises à jour.

## 0.1.0-alpha.195 — 2026-12-03 · « Contraste minimal du texte »

- `[colors] minimum_contrast` (`3.0` par défaut, `1.0` désactive, jusqu'à `21.0`) : l'avant-plan de chaque cellule de texte est rapproché du blanc (thème sombre) ou du noir (thème clair), en lumière linéaire pour garder sa teinte, juste assez pour atteindre ce rapport de contraste WCAG avec son fond. Les lignes atténuées (SGR 2) et grises de Claude Code, illisibles sur une fenêtre translucide, redeviennent lisibles.
- La transparence compte : avec `opacity` < 1, le fond pris pour référence est le fond configuré mêlé au pire arrière-plan possible (une page blanche quand le texte s'éclaircit, du noir quand il s'assombrit). Changer l'opacité au clavier ou au rechargement met la correction à jour.
- Jamais retouchés : le texte caché (SGR 8), les blancs, et les glyphes de dessin (filets et blocs U+2500–25FF, braille, zone privée des polices à icônes, symboles historiques U+1FB00–1FBFF), dont l'avant-plan est souvent voulu de la couleur du fond voisin.
- Nouvel exemple `rustty-vt` `replay` : rejoue un flux d'octets capturé (`script`, pty) dans un `Term` hors écran à une taille donnée, par morceaux au choix, et affiche l'écran final ; outil de diagnostic des programmes dont l'affichage se dérègle.

## 0.1.0-alpha.194 — 2026-11-25 · « Test du port fermé : délai de refus de Windows »

- Le test « serveur muet / port fermé » laisse au port fermé le délai de production (5 s) : Windows met plus de 300 ms à refuser une connexion locale, et le refus était pris pour un silence. Seul le test change.

## 0.1.0-alpha.193 — 2026-11-25 · « Infobulle : un serveur LanguageTool muet est signalé »

- Le client distingue désormais un serveur injoignable (`LookupError::Unreachable`) d'un serveur muet (`LookupError::Silent`) : connexion acceptée, rien reçu en 5 s. Cas vécu : un serveur lancé par une session Claude Code suspendue avec Ctrl+Z gèle avec elle et tient le port.
- Serveur muet : l'infobulle s'ouvre sur le mot survolé avec « LanguageTool ne répond pas sur <hôte> : serveur gelé ? » au lieu des suggestions, et un `warn` est journalisé ; pendant les 30 s qui suivent, survoler un souligné la rouvre aussitôt, sans nouvelle requête. Un serveur injoignable reste silencieux comme avant.
- `SpellState` garde la cause du dernier échec (`mark_failed`, `silent_recently`) ; l'ouverture de l'infobulle est factorisée (`open_spell_popup`).
- Tests : classement muet/injoignable contre un vrai socket local, état de l'échec, message ; `docs/e2e.md` (plan 10, cas « gelé »), spec et README à jour.
## 0.1.0-alpha.192 — 2026-11-21 · « Lanceur macOS : rustty.app »

- `--install-desktop` sous macOS écrit `~/Applications/rustty.app` (`Info.plist`, icône `.icns`, copie de l'exécutable posée par renommage atomique) le signe localement (signature ad hoc, pour que macOS retienne les autorisations) et le signale à LaunchServices : rustty apparaît dans le Launchpad, Spotlight et le Dock. À relancer après une mise à jour.
- Lancé depuis le bundle, rustty ouvre un shell de connexion (`-l`) et fixe `LANG` d'après `AppleLocale` (repli `en_US.UTF-8`) quand l'environnement n'a ni `LANG`, ni `LC_ALL`, ni `LC_CTYPE` : le Finder ne transmet ni le `PATH` du profil ni la locale. Lancé depuis un terminal, rien ne change.
- Bouton réglages : un éditeur introuvable (le `code` du modèle sans VS Code) cède la place au suivant (`$VISUAL`, `$EDITOR`, puis l'ouvreur) au lieu d'afficher « No such file or directory » ; sous macOS le repli est `open -t`, l'éditeur de texte par défaut, car aucune application n'est associée à `.toml`.
- Lancé depuis le bundle, rustty cherche l'éditeur et l'explorateur avec le `PATH` du shell de connexion (demandé en arrière-plan au démarrage).

## 0.1.0-alpha.191 — 2026-11-07 · « Revue : instantané pris seulement quand le survol en a besoin »

- `on_cursor_moved` : l'instantané du terminal n'est plus pris qu'au premier besoin (`cached_snapshot`), et partagé entre correcteur et liens ; correcteur désactivé, même cellule ou capture souris sans geste armé n'en prennent aucun, comme avant alpha.190.
- Commentaire sur `layout_dirty` (géométrie périmée jusqu'au prochain rendu) ; bloc orphelin retiré du découpeur APC.

## 0.1.0-alpha.190 — 2026-11-07 · « base64 unifié, un instantané par mouvement, bilan perf »

- `base64` 0.23 (plus qu'une version dans l'arbre des dépendances).
- Un seul `snapshot()` par mouvement de souris, partagé par le survol du correcteur et celui des liens (`spell_hover` et `link_hover` reçoivent l'instantané).
- `docs/perf.md` : colonne finale et bilan (binaire −34 %, parsing ×1,8 à ×2,3, resize ×4,4, rendu ×1,8, zéro objet GPU par image, zéro fonction de plus de 100 lignes).

## 0.1.0-alpha.189 — 2026-11-07 · « Assemblage de l'image séparé de la présentation, garde de taille »

- `render()` = `assemble()` (pur : groupes par taille, chrome de base, overlay, surgissants) puis `present()` (passes et présentation) ; `open()` délègue à `create_window` et `build_renderers`.
- `tooltip::panel_quads` partagé par l'infobulle et le menu du clic droit ; les cinq tests « point dans un rectangle » remplacés par `PixelRect::contains_point`.
- `crates/rustty/tests/code_shape.rs` : plus aucune fonction de plus de 100 lignes dans les sources (vérifié à chaque `cargo test`).

## 0.1.0-alpha.188 — 2026-11-07 · « Pipelines factorisés, pane_instances et draw découpés »

- `pipeline/common.rs` : `shader`, `instanced_pipeline`, `texture_layout`, `sampler` partagés par les trois pipelines (plus aucune fenêtre dupliquée).
- `pane_instances` découpé en `extend_run`, `cell_glyph`, `cell_decorations`, `cursor_quads` ; `Renderer::draw` en `collect` (CPU), `upload` (atlas, textures, tampons) et `pass` (rendu).
- `PixelRect::contains_point` / `contains_px` ; la barre de titre les utilise.
- Test de perf du reflow : 20 ms en release, 100 ms en debug (suite parallèle).

## 0.1.0-alpha.187 — 2026-11-07 · « Tampons et bind groups GPU persistants »

- `pipeline/common.rs` : `InstanceBuffer` (tampon de vertex persistant, doublé à la demande) et `GlobalsBinding` (uniforme du viewport et bind group partagés par les trois pipelines, réécrits sur place).
- Les pipelines ne construisent plus de lot par image : `draw` prend l'uniforme et le tampon ; le bind group de l'atlas n'est refait qu'avec l'atlas.
- Zéro objet GPU créé par image en régime établi (compteur `Renderer::gpu_objects`, testé) ; rendu hors écran 768 → 477 µs ; images de référence inchangées.

## 0.1.0-alpha.186 — 2026-11-07 · « Reflow allégé et relayout une fois par image »

- Reflow : entrées de 16 octets (combinants à part), lignes logiques sans caractère large ni curseur copiées par tranche. Redimensionnement 200→120→200 colonnes avec 10 000 lignes d'historique : 29,6 → 7 ms.
- Fenêtre : un glisser de barre de split ne redimensionne plus les terminaux qu'une fois par image (relayout différé au rendu), pas à chaque mouvement de souris.
- Tests : combinants suivis au reflow, borne de perf resserrée à 20 ms, lignes longues bornées ; e2e « Splits » complétée.

## 0.1.0-alpha.185 — 2026-11-07 · « Chemin d'impression rapide »

- `put_char` : chemin rapide pour un caractère étroit sur une cellule ordinaire (une lecture, une écriture, pas de gabarit d'effacement).
- `Line::set` n'interroge la table des combinants que si elle n'est pas vide ; `Grid::scroll_up` rend les lignes évincées sans les cloner.
- Jeu de caractères ASCII et largeur de l'ASCII imprimable court-circuités ; le découpeur APC saute d'un bloc jusqu'au prochain ESC.
- Texte brut 90 → 175 MiB/s, SGR dense 67 → 165 MiB/s, coût par caractère 7,7 → 4,2 ns. Benchmarks : meilleur de 5 répétitions.

## 0.1.0-alpha.184 — 2026-11-07 · « Profil release : LTO, une unité de codegen, symboles retirés »

- `[profile.release]` : `lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`. Binaire 21,9 → 14,4 MiB ; parsing 90 → 117 MiB/s sans toucher au code.
- `docs/perf.md` : tableau des benchmarks chantier par chantier ; plan d'exécution `docs/superpowers/plans/2026-11-07-optimisation.md`.

## 0.1.0-alpha.183 — 2026-11-07 · « Audit chiffré et conception de l'optimisation »

- `docs/superpowers/specs/2026-11-07-optimisation-design.md` : mesures (parsing 90 MiB/s contre 811 pour vte seul, resize 15 ms avec 10 000 lignes, 5 tampons GPU recréés par image, binaire 21,9 MiB sans profil release, fonctions de plus de 100 lignes, duplications) et chantiers ordonnés avec cibles chiffrées.
- Benchmarks reproductibles : `cargo run --release -p rustty-vt --example audit` et `-p rustty-render --example audit`.

## 0.1.0-alpha.182 — 2026-11-07 · « Clippy : is_multiple_of »

- Correctif : avertissement clippy (`manual_is_multiple_of`) dans la borne de rebalayage des liens.

## 0.1.0-alpha.181 — 2026-11-07 · « Hyperliens : correctifs de revue »

- `RIS` (`reset`) garde les liens de l'historique : la table est compactée, plus vidée, et un lien ancien ne désigne plus la cible d'un lien nouveau.
- Un caractère large (emoji, CJK) porte son lien sur ses deux cellules : plage entière, survol et soulignement sur la moitié droite.
- Un lien déjà connu ne copie plus la table partagée avec un instantané en cours de rendu.
- Table pleine de liens encore affichés : le balayage complet n'est retenté qu'un refus sur 1024, au lieu de chaque nouveau lien.

## 0.1.0-alpha.180 — 2026-11-07 · « Hyperliens : survol, infobulle et ouverture »

- Les liens `OSC 8` (`ls --hyperlink`, `gcc`…) se soulignent entiers au survol, même coupés par un retour automatique ; le curseur devient une main quand le geste est tenu ; après 400 ms une infobulle montre la cible (tronquée au milieu au-delà de 60 cellules) et le geste attendu.
- `ctrl+clic` (ou clic simple avec `[links] click = "plain"`) ouvre le lien dans le navigateur par défaut via l'ouvreur du bureau ; un glisser reste une sélection, le modificateur compte à l'appui, un double clic n'ouvre qu'une fois. Sous capture de la souris (`vim`, `tmux`), `shift` en plus, pour le survol comme pour le clic.
- Seuls les schémas de `[links] schemes` sont reconnus ; un schéma refusé à l'ouverture donne un bandeau. `Effect::OpenLink`, `spawn_detached` prend une cible `OsStr`.
- Documentation : README (section « Souris », paragraphe « Liens ») et `docs/e2e.md` (section « Liens »).

## 0.1.0-alpha.179 — 2026-11-07 · « Infobulle générique extraite du correcteur »

- `tooltip.rs` : message ancré, placement et dessin communs ; l'infobulle du correcteur s'y appuie et y ajoute ses rangées de remplacement, sans changement visible.

## 0.1.0-alpha.178 — 2026-11-07 · « Hyperliens : plage, geste et infobulle (logique pure) »

- Module `links` : plage contiguë d'un lien à travers les lignes repliées, geste armé selon `[links] click` et la capture de la souris (shift), machine de clic (appui et relâche sur le même lien, sans glisser, une ouverture par double clic), texte d'infobulle tronqué au milieu avec l'indication du geste. Pas encore relié à la fenêtre.

## 0.1.0-alpha.177 — 2026-11-07 · « Hyperliens : soulignement de la plage survolée »

- `rustty-render` : `PaneFrame.link_hover` (`CellRange`, lignes repliées comprises) souligne les cellules du lien survolé, même trait que `SGR 4`.
- Correctif : import inutilisé dans `rustty-config` (alpha.176).

## 0.1.0-alpha.176 — 2026-11-07 · « Hyperliens : section [links] »

- Configuration : section `[links]` avec `click` (`"ctrl"` par défaut, ou `"plain"`) et `schemes` (schémas d'URL soulignés et ouverts : `http`, `https`, `file`, `mailto`, `ftp`, `ssh`, `git`), validée (liste non vide, schémas bien formés, sans doublon), documentée dans le modèle et le README. Les liens eux-mêmes arrivent dans les versions suivantes.

## 0.1.0-alpha.175 — 2026-11-07 · « Hyperliens : OSC 8 mémorisé par cellule »

- `rustty-vt` : `OSC 8 ; id=… ; URI` ouvre un lien porté par les cellules imprimées jusqu'à `OSC 8 ; ;` ; indépendant du style (`SGR 0` ne le ferme pas) ; URI vide, trop longue (> 2083 octets), non UTF-8 ou avec caractère de contrôle = fermeture ; même `(URI, id)` = même lien ; écrans principal et alternatif partagent la table ; `RIS` la vide ; `ED 3` et la table pleine la compactent (liens encore affichés seulement) ; les effacements et le reflow respectent les liens ; `Snapshot::link_uri`.

## 0.1.0-alpha.174 — 2026-11-07 · « Hyperliens : identifiant de lien par cellule et table partagée »

- `rustty-vt` : chaque `Cell` porte un `link: Option<LinkId>` (deux octets dans le bourrage, la cellule reste à 16 octets) ; `LinkTable` déduplique les liens par `(uri, id)`, se borne à 65 535 entrées et se compacte (`retain_remapped`).

## 0.1.0-alpha.173 — 2026-11-07 · « Hyperliens : plan du jalon 1 »

- `docs/superpowers/plans/2026-11-07-links-1-liens-declares.md` : plan en sept tâches du jalon « Liens déclarés » (OSC 8 par cellule, `[links]`, soulignement, infobulle, clic configurable, ouverture).

## 0.1.0-alpha.172 — 2026-11-06 · « Hyperliens : spécification »

- `docs/superpowers/specs/2026-11-06-links-design.md` : conception des hyperliens (OSC 8 mémorisé par cellule, URL en clair détectées au survol, soulignement, infobulle de cible, geste d'ouverture et schémas configurables dans `[links]`), en deux jalons.

## 0.1.0-alpha.171 — 2026-11-06 · « Correctifs différés de la barre de titre »

- Fenêtre très étroite : les pastilles de fenêtre gagnent le clic sur les boutons d'outils qui les recouvrent.
- Une demande de fermeture à confirmer (croix du système, alt+F4) abandonne la saisie de nom en cours : Entrée va à la confirmation, le titre système reprend sa valeur.
- Souris dans le nuancier : le bouton couleur n'est plus surligné.
- Une pastille ou « Couleur du fichier » ne redessine que la barre, sans recalcul de la mise en page.
- `editor` / `file_manager` : un argument `""` entre guillemets est transmis vide ; une valeur réduite à `""` vaut blanc.
- Windows : l'ouvreur du bureau passe par `rundll32 url.dll,FileProtocolHandler` au lieu de `cmd /C start ""` (pas de console, pas d'échappement de `&` ou `^`).
- Tests hors écran : les boutons de la barre sont cherchés par identité, plus par rang.
- Carte vitrine : légende raccourcie dans la marge, police emoji cherchée aussi dans les polices utilisateur, message clair si `window.png` manque, Python 3.9 accepté, police emoji chargée une fois, séparateur absent détecté sans exception ; `__pycache__/` ignoré par git ; la docstring des tests donne la bonne commande.
- README : la capture est « comparée à son image de référence », la comparaison étant tolérante.

## 0.1.0-alpha.170 — 2026-11-06 · « Correctifs de la revue du jalon 4 »

- La clé `editor` est toujours respectée telle quelle, éditeur de terminal compris (choix explicite) ; seuls `$VISUAL` et `$EDITOR` sautent les éditeurs de terminal. `emacs` n'en est plus un (il ouvre une fenêtre), la casse est ignorée (`VIM.EXE`).
- La règle (guillemets, éditeurs de terminal ignorés dans l'environnement) est documentée dans le README, le modèle de configuration et la doc de la clé.

## 0.1.0-alpha.169 — 2026-11-06 · « Barre de titre : documentation finale »

- README : le statut alpha mentionne la barre de titre maison et le nombre de tests ; `docs/e2e.md` : la section « Barre de titre » sans numéros de plan ni de jalon ; spec : les quatre jalons sont livrés.

## 0.1.0-alpha.168 — 2026-11-06 · « Finitions : éditeurs de terminal, chemins entre guillemets, renommage et bandeau »

- Bouton réglages : un éditeur de terminal (`vi`, `vim`, `nvim`, `nano`, `micro`, `hx`, `emacs`, `ed`) trouvé dans `editor`, `$VISUAL` ou `$EDITOR` est ignoré au profit de la valeur suivante, puis de l'ouvreur du bureau : lancé détaché sans console, il ne s'ouvrait jamais.
- `editor` et `file_manager` acceptent des guillemets doubles autour d'un programme dont le chemin contient des espaces (`"C:\Program Files\Code\code.exe" --wait`).
- Pendant la confirmation de fermeture, ni le double clic sur le titre, ni `rename_window`, ni « Renommer » n'ouvrent une saisie : Entrée et Échap restent à la confirmation.
- Le bandeau « enregistrer la couleur » tient sur une ligne quand le fichier a une erreur de syntaxe (message seul, sans l'extrait du fichier).

## 0.1.0-alpha.167 — 2026-11-06 · « Script de composition de la carte vitrine »

- `scripts/showcase.py SORTIE.webp` compose la carte vitrine 1200×630 (logo, titre, tagline avec emojis, capture `window.png` du renderer, légende) ; `scripts/showcase_test.py` vérifie la taille et la présence de la capture. Pillow seulement.

## 0.1.0-alpha.166 — 2026-11-06 · « Capture de fenêtre complète produite par le renderer »

- Nouvelle image de référence `window.png` : la fenêtre entière (barre de titre maison avec icônes Material et survol du bouton couleur, barre d'onglets avec un onglet coloré, deux panneaux sous leurs bandeaux, texte en couleurs) composée hors écran par les fonctions de chrome du renderer et comparée pixel à pixel en CI.
- README : cette capture sous le logo, à la place d'une capture d'écran.

## 0.1.0-alpha.165 — 2026-11-06 · « Barre de titre : plan du jalon 4 »

- Plan d'implémentation du jalon 4 « Finitions » : capture de fenêtre complète produite par le renderer, script de carte vitrine, finitions différées par les revues, documentation finale, vitrines publiques.

## 0.1.0-alpha.164 — 2026-11-06 · « Correctifs de la revue du jalon 3 »

- « Par défaut » ne fait plus tomber rustty quand `titlebar` existe dans le fichier sans être une table (`titlebar = 3`, `[[titlebar]]`) : bandeau d'erreur à la place.
- L'écriture de la configuration suit un lien symbolique (dotfiles par stow, chezmoi…) : la cible est réécrite, le lien reste ; les permissions du fichier (`0600`…) sont conservées.
- Échap pendant le renommage de la fenêtre remet aussitôt le titre système (barre des tâches, alt-tab) ; le curseur `▌` apparaît dès l'ouverture de la saisie, même avec les décorations du système.

## 0.1.0-alpha.163 — 2026-11-06 · « Barre de titre : documentation du jalon 3 »

- README : renommage de la fenêtre par double clic ou `ctrl+shift+alt+w`, nuancier du bouton couleur, « Par défaut » et « Couleur du fichier », ordre de priorité du titre, actions `rename_window` et `pick_titlebar_color`.
- `docs/e2e.md` : vérifications manuelles « Titre et couleur » (saisie, Entrée, Échap, nom vide, 64 caractères, nuancier, rechargement de `[colors]`, « Par défaut » avec fichier absent, table en ligne, lecture seule, fichier invalide).
- Spec : la couleur de session est un index ANSI de la palette.

## 0.1.0-alpha.162 — 2026-11-06 · « « Par défaut » écrit la couleur de la barre dans la configuration »

- « Par défaut » du nuancier écrit la couleur de session dans `[titlebar] background` du fichier de configuration avec `toml_edit` : seule cette clé change, commentaires, ordre et formatage sont conservés ; la section est créée si elle manque, une table en ligne reste en ligne.
- Fichier absent : créé d'abord depuis le modèle complet, puis la surveillance démarre. Écriture atomique (temporaire puis renommage) ; un échec (fichier invalide, dossier en lecture seule) passe par le bandeau d'erreur et la couleur de session reste.
- Après l'écriture, la couleur de session s'efface et la barre garde la couleur écrite sans clignoter en attendant le rechargement à chaud.

## 0.1.0-alpha.161 — 2026-11-06 · « Nuancier de la barre de titre : couleur de session »

- Le bouton couleur de la barre (ou l'action `pick_titlebar_color`) ouvre le nuancier sous le bouton : douze pastilles de la palette, « Par défaut » et « Couleur du fichier ».
- Une pastille donne à la fenêtre, pour la session, cette couleur de fond de barre ; « Couleur du fichier » la retire. La couleur suit la palette `[colors]` au rechargement.
- « Par défaut » demande l'écriture de la couleur dans la configuration (l'écriture elle-même arrive à la version suivante).

## 0.1.0-alpha.160 — 2026-11-06 · « Double clic sur le titre : renommage de la fenêtre en place »

- Double-cliquer le titre de la barre maison (ou `ctrl+shift+alt+w`) ouvre l'édition du nom de la fenêtre dans la barre : tampon et curseur `▌`, Entrée valide, Échap annule, 64 caractères, nom vide = retour au titre du shell.
- Le titre dessiné dans la barre et celui donné au système (barre des tâches, alt-tab) sont le même texte : nom fixe de la fenêtre, sinon nom de l'onglet actif, sinon titre du shell, puis la version.

## 0.1.0-alpha.159 — 2026-11-06 · « Nom de fenêtre : cible de renommage et action rename_window »

- Le modèle sait renommer la fenêtre : nouvelle cible d'édition `Window`, nom fixe prioritaire sur le titre de l'onglet actif, un nom vide rend la main au titre du shell.
- Actions `[keys]` `rename_window` (raccourci par défaut `ctrl+shift+alt+w`) et `pick_titlebar_color` (sans raccourci ; l'ouverture du nuancier arrive avec le bouton couleur).

## 0.1.0-alpha.158 — 2026-11-06 · « Barre de titre : plan du jalon 3 »

- Plan d'implémentation du jalon 3 « Titre et couleur » : renommage de la fenêtre, nuancier de la barre, couleur de session et écriture de `[titlebar] background` dans la configuration.

## 0.1.0-alpha.157 — 2026-11-06 · « Correctifs de la revue du jalon 2 »

- Le bouton réglages démarre la surveillance du fichier de configuration quand son dossier n'existait pas au lancement : les modifications enregistrées ensuite sont rechargées à chaud sans redémarrer.
- Sur une barre de titre claire, le survol des boutons réglages, couleur et dossier reste visible : le voile de survol devient sombre, de même opacité.

## 0.1.0-alpha.156 — 2026-11-06 · « Barre de titre : documentation du jalon 2 »

- README : icônes Material, clés `icon_size`, `editor`, `file_manager`, boutons réglages et dossier et leurs actions `open_config`, `open_cwd`, titre de la fenêtre et nom d'onglet.
- `docs/e2e.md` : la section « Barre de titre » couvre les trois boutons d'outils, la création du fichier de configuration, les replis `$VISUAL`/`$EDITOR`/ouvreur, le bandeau d'erreur, `icon_size` à chaud, le fond clair et le nom d'onglet.
- Spec : chemin et licence de la police embarquée.

## 0.1.0-alpha.155 — 2026-11-06 · « Le titre de la fenêtre suit le nom d'onglet personnalisé »

- Le titre de la fenêtre (barre de titre maison et titre système) reprend le nom donné à l'onglet actif par « Renommer l'onglet » ; sans nom personnalisé, le titre du terminal comme avant.

## 0.1.0-alpha.154 — 2026-11-06 · « Réglages et dossier ouvrent l'éditeur et l'explorateur »

- Le bouton réglages (et l'action `open_config`) ouvre le fichier de configuration dans `titlebar.editor` ; clé vide : `$VISUAL`, puis `$EDITOR`, puis l'ouvreur du bureau (`xdg-open`, `open`, `start`). Le fichier est créé depuis le modèle s'il manquait, jamais réécrit.
- Le bouton dossier (et l'action `open_cwd`) ouvre le dossier courant du panneau actif dans `titlebar.file_manager` (vide : l'ouvreur du bureau), ou le dossier personnel quand le dossier courant ne se lit pas.
- Les programmes sont lancés détachés, sans bloquer l'interface ; un échec de lancement s'affiche dans le bandeau d'erreur.

## 0.1.0-alpha.153 — 2026-11-06 · « Six boutons et glyphes Material dans la barre »

- Les boutons réglages, couleur et dossier sont dessinés à gauche de la barre de titre avec les glyphes Material `settings`, `palette`, `folder_open`, au style commun `[titlebar.button]` ; `visible = false` sur l'un d'eux élargit la zone de titre. Sur un fond de barre clair, leurs icônes s'assombrissent comme le titre ; les pastilles de fenêtre gardent leur style.
- Cliquer sur réglages ou dossier émet les effets `OpenConfig` et `OpenCwd` (câblés à la version suivante) ; le bouton couleur attend le jalon 3.
- Image de référence `title_bar.png` régénérée avec les six boutons.

## 0.1.0-alpha.152 — 2026-11-06 · « Face d'icônes Material dans le renderer »

- Les icônes de la barre de titre sont rastérisées depuis la police Material embarquée, à leur propre corps (`icon_size` × facteur d'échelle), indépendamment de la police de texte ; jamais de repli vers une police du système. Chaque `ChromeIcon` porte son corps et le cache de glyphes le distingue.
- Les boutons de fenêtre (réduire, agrandir, restaurer, fermer) utilisent désormais les glyphes Material `remove`, `crop_square`, `filter_none`, `close`. Une icône ne dépasse jamais les quatre cinquièmes de son bouton : dans une pastille de 14 px, le carré d'agrandir fait 8 px au lieu de la remplir. Image de référence `title_bar.png` régénérée.

## 0.1.0-alpha.151 — 2026-11-06 · « Clés icon_size, editor, file_manager et actions open_config, open_cwd »

- `[titlebar]` accepte `icon_size` (8 à 32, défaut 14, pixels logiques), `editor` (défaut `"code"` ; vide : `$VISUAL`, `$EDITOR`, puis l'ouvreur du bureau) et `file_manager` (défaut vide : l'ouvreur du bureau). Documentées dans le modèle `--init-config`.
- Nouvelles actions `[keys]` `open_config` et `open_cwd`, sans raccourci par défaut ; elles ne font rien tant que le lancement n'est pas câblé (prochaines versions).

## 0.1.0-alpha.150 — 2026-11-06 · « Police Material Symbols embarquée »

- Nouvelle police d'icônes pour la barre de titre : Material Symbols Rounded (Apache 2.0, licence jointe) réduite aux sept glyphes réglages, palette, dossier, réduire, agrandir, restaurer, fermer ; 2,7 Ko embarqués dans `rustty-render` (`IconFace`, module `icons`). Script `scripts/material-icons.sh` pour la régénérer (fonttools dans un venv jetable).

## 0.1.0-alpha.149 — 2026-11-06 · « Icônes centrées dans les pastilles »

- Les symboles des boutons de la barre de titre (réduire, agrandir, restaurer, fermer) sont centrés dans leur pastille : ils étaient posés comme un caractère sur une cellule (bord gauche, ligne de base), d'où un décalage visible vers le haut. Nouveau `ChromeIcon` dans `rustty-render` : un glyphe seul centré sur un point par le centre de son encre, placé par le renderer d'après les bornes réelles du bitmap ; image de référence `title_bar.png` régénérée.

## 0.1.0-alpha.148 — 2026-11-05 · « Mineurs de la revue du jalon 1 »

- Le seuil de déplacement de la fenêtre par la barre (4 px) est en pixels logiques, mis à l'échelle de l'écran (8 px physiques à 200 %).
- Un relâchement hors de la fenêtre (coordonnées négatives) ne compte plus comme dans la barre : aucune pastille ne se déclenche.
- Entrer sur une pastille efface aussitôt le surlignage de l'onglet ou du bandeau quitté (plus d'image intermédiaire).
- Un appui dans la marge de redimensionnement pendant un glisser d'onglet ou de panneau annule ce glisser, dont le relâchement ne reviendrait pas.
- L'état « agrandie » n'est plus supposé avant la réponse du bureau : il est relu au redimensionnement qui suit, un bureau qui refuse ne laisse pas l'icône « restaurer ».
- `[titlebar] height` plus petit que la taille par défaut des boutons : l'erreur nomme `titlebar.height` et la taille du bouton, au lieu d'une borne sur une clé que l'utilisateur n'a pas écrite.
- Nettoyage : fermeture de menu redondante retirée de l'appui sur la barre ; les noms de clés des boutons viennent d'une table au lieu de 21 bras.

## 0.1.0-alpha.147 — 2026-11-05 · « Correctifs de la revue du jalon 1 »

- Après un déplacement de la fenêtre par la barre de titre, le premier clic suivant n'est plus avalé (sélection qui collait à la souris, onglet qui ne s'activait pas) : le système prend le pointeur dès le début du déplacement et la machine `TitleDrag` revient aussitôt au repos.
- Le survol d'une pastille s'efface quand la souris quitte la fenêtre d'un coup ou quand la fenêtre perd le focus ; l'appui et le glisser en cours sur la barre sont oubliés dans les mêmes cas.
- README et parcours E2E : `settings`, `color`, `folder` sont acceptés dans `[titlebar.buttons.*]` mais ne sont pas encore dessinés (la version précédente les disait visibles) ; trois vérifications ajoutées au parcours.

## 0.1.0-alpha.146 — 2026-11-05 · « Barre de titre maison : documentation du jalon 1 »

- Jalon 1 de la barre de titre maison (alpha.138 à alpha.145) : activée par défaut (`[titlebar] enabled = true`), rustty retire les décorations du système et dessine sa barre en haut de la fenêtre, au-dessus des onglets, avec le titre du shell actif et les pastilles réduire, agrandir/restaurer, fermer ; déplacement par la barre, redimensionnement par les bords et coins, bascule à chaud vers la barre du système, actions clavier `minimize_window` et `toggle_maximize`. Les boutons `settings`, `color`, `folder` sont visibles mais sans effet jusqu'au jalon 2.
- README : section `[titlebar]`, gestes de la barre dans « Souris », `decorations_theme` ne sert que si `enabled = false`.
- `docs/e2e.md` : parcours « Barre de titre (plan 11) » (affichage, boutons, déplacement et redimensionnement, configuration à chaud).
- Spec de la barre : le bouton fermer passe par `request_close_window`, pas par l'action `close_window` (qui ferme le panneau).

## 0.1.0-alpha.145 — 2026-11-05 · « Boutons de fenêtre, déplacement et redimensionnement »

- La barre de titre maison réagit à la souris : survol des pastilles, réduire, agrandir ou restaurer, fermer (avec la même confirmation que la croix du système quand un programme tourne encore), glisser la barre déplace la fenêtre, un clic simple ne la déplace pas, un menu d'onglet ou un renommage en cours se ferme en cliquant la barre.
- Les huit bords et coins de la fenêtre sans décorations redimensionnent (marge `titlebar.resize_border`) avec le curseur correspondant ; rien ne redimensionne quand la fenêtre est agrandie.
- Nouvelles actions clavier `minimize_window` et `toggle_maximize` (sans raccourci par défaut), citées dans `--init-config` et `docs/rustty.example.toml`.
- La demande de fermeture de la fenêtre est factorisée dans `OsWindow::request_close_window`, partagée par la croix du système et le bouton de la barre.

## 0.1.0-alpha.144 — 2026-11-05 · « Bords de redimensionnement et seuil de déplacement »

- Nouveaux modules purs dans `rustty`, pas encore branchés sur la souris : `window_edges::resize_direction` dit quel bord ou coin de la fenêtre sans décorations se trouve sous la souris (marge `resize_border`, rien quand la fenêtre est maximisée) et `resize_cursor` donne le curseur correspondant ; `title_input::TitleDrag` distingue un clic sur la zone de titre d'un déplacement de fenêtre (seuil de 4 px, bouton gauche seul).

## 0.1.0-alpha.143 — 2026-11-05 · « La barre de titre dans la fenêtre »

- La barre de titre maison s'affiche en haut de la fenêtre quand `[titlebar] enabled = true` : les décorations système sont retirées à l'ouverture (et remises ou retirées au rechargement de la configuration si la clé change), la barre d'onglets et les panneaux descendent de sa hauteur, le titre du shell actif y est dessiné avec les boutons de fenêtre, l'état maximisé suit la fenêtre et le style se recalcule au changement d'échelle d'écran.
- Nouveau module `title_bar` dans `rustty` (décorations voulues, changement de décorations, hauteur réservée, disposition et chrome de la barre).
- Les boutons ne réagissent pas encore à la souris : prochaine étape.

## 0.1.0-alpha.142 — 2026-11-02 · « La géométrie réserve la barre de titre »

- `geometry::window_geometry` accepte la hauteur de la barre de titre, toujours en haut : la barre d'onglets et les panneaux descendent d'autant, même quand la barre d'onglets est en bas ; une fenêtre minuscule ne déborde jamais. Encore appelée avec 0 : rien ne change à l'écran.

## 0.1.0-alpha.141 — 2026-11-02 · « Disposition et dessin de la barre de titre »

- `rustty-render` : module `chrome/title_bar` (pur) : `TitleBarStyle::from_config` convertit la section `[titlebar]` en pixels physiques selon le facteur d'échelle, `layout_title_bar` place les boutons de fenêtre à droite et la zone de titre entre les deux groupes, `hit_test` distingue bouton, titre et fond, `title_bar_chrome` produit le fond à reflet, le liseré, le séparateur, les pastilles (style de survol, rayon, bordure), leurs glyphes et le titre centré, tronqué, assombri sur un fond clair. Image de référence `title_bar.png`. Rien n'est encore branché dans la fenêtre.

## 0.1.0-alpha.140 — 2026-11-02 · « Quads à coins arrondis, bordure et dégradé »

- `rustty-render` : le pipeline de rectangles sait dessiner des coins arrondis (distance signée, antialiasés), une bordure intérieure et un dégradé vertical (`QuadStyle`, `QuadInstance::styled`, `Chrome.shapes`). Aux valeurs neutres, le rendu est identique au pixel près : les images de référence existantes sont inchangées ; nouvelle image `styled_quad.png`.

## 0.1.0-alpha.139 — 2026-11-02 · « Section [titlebar] de la configuration »

- Nouvelle section `[titlebar]` (sans effet visible encore) : `enabled`, `height`, `background`, `gloss`, `separator_color`, `title_color`, `padding`, `spacing`, `resize_border`, style commun `[titlebar.button]` et surcharges `[titlebar.buttons.<nom>]` pour `settings`, `color`, `folder`, `minimize`, `maximize`, `close` (`visible`, fond, bordure, rayon, couleur d'icône, et les mêmes au survol). Tailles en pixels logiques, bornes validées avec le nom de la clé.
- Les trois boutons de fenêtre ont un préréglage de pastille ronde que la table de l'utilisateur ne remplace que clé par clé.
- Modèle `--init-config` et `docs/rustty.example.toml` documentent la section.

## 0.1.0-alpha.138 — 2026-11-01 · « Couleurs avec alpha et design de la barre de titre »

- `rustty-config` : type `Rgba8` (`#rrggbb` ou `#rrggbbaa`) pour les couleurs avec opacité de la future section `[titlebar]` ; `rustty-render` : `Rgba::from_rgba8` et `Rgba::lighten`.
- Design `docs/superpowers/specs/2026-11-01-titlebar-design.md` et plan du jalon 1 `docs/superpowers/plans/2026-11-01-titlebar-1-barre-et-fenetre.md` : barre de titre maison (décorations système retirées, boutons paramétrables, icônes Material, nuancier, renommage).

## 0.1.0-alpha.137 — 2026-11-01 · « Décorations sombres de la fenêtre »

- `[window] decorations_theme` (`"dark"` par défaut, `"light"`, `"system"`) : thème de la barre de titre et des bordures que winit dessine côté client quand le compositeur ne fournit pas de décorations (GNOME Wayland). Fini le bandeau blanc au-dessus d'un terminal sombre. Le réglage ne concerne que la fenêtre de rustty, jamais la préférence du bureau, et se recharge à chaud.
- Modèle `--init-config`, `docs/rustty.example.toml` et README documentent la clé.

## 0.1.0-alpha.136 — 2026-10-30 · « Parcours E2E de l'infobulle de correction »

- `docs/e2e.md` : nouvelle section « Infobulle de correction (plan 10) » : survol (ouverture au-dessus ou en dessous, stabilité, fermetures), clic (correction dans Claude Code avec le mod ortho, occurrences multiples, clic hors suggestion), serveur (arrêt, 30 s, `enabled = false`, `url` invalide).
- README : ligne d'installation du mod ortho depuis GitHub.

## 0.1.0-alpha.135 — 2026-10-30 · « Survol : une lecture de grille par cellule »

- Infobulle de correction : la souris qui bouge à l'intérieur d'une même cellule ne relit plus la grille du panneau (une copie par cellule traversée, pas par mouvement) ; la cellule est relue dès que le panneau se redessine.

## 0.1.0-alpha.134 — 2026-10-30 · « Infobulle de correction au survol d'un mot souligné »

- Survol : quand la souris s'arrête sur une plage de cellules soulignées d'un panneau, rustty envoie la ligne à un serveur LanguageTool local (`POST /v2/check`, sur un thread) et, si une correspondance recouvre le mot, affiche au-dessus de lui une boîte à bordure dans le style du menu contextuel : message puis jusqu'à six suggestions survolables.
- Clic sur une suggestion : un jeton (`U+E000 ortho U+E001 mot U+E001 remplacement U+E001 rang U+E002`, entre marques de collage si le programme les demande) est écrit dans le pty ; le mod ortho de Claude Code le consomme et remplace le mot dans le brouillon. Le rang distingue les occurrences d'un même mot fautif.
- Fermeture : la boîte disparaît quand la souris quitte le mot et la boîte, à la première touche, au redimensionnement, et quand le panneau se redessine sans le mot au même endroit ; elle survit aux redessins qui le conservent.
- Serveur injoignable : pas de nouvelle requête pendant 30 s ; aucune requête tant que rien n'est souligné.
- Configuration : section `[spellcheck]` (`enabled = true`, `url = "http://127.0.0.1:8099"`), `url` validée (`http://` ou `https://`), exemple et README à jour.
- Spécification du contrat rustty ↔ mod ortho : `docs/superpowers/specs/2026-10-30-spell-popup-design.md`.
- Dépendance : `serde_json` pour lire la réponse de LanguageTool.

## 0.1.0-alpha.133 — 2026-10-19 · « Corrections de la revue finale des bandeaux »

- Nuancier : la pastille de chaque couleur montre désormais la couleur que prend l'onglet au choix (indice ANSI de la palette), et non plus une couleur d'accent décalée (« Rouge » affichait du vert).
- Glisser : il est annulé, sans dépôt ni retour à un mauvais onglet de départ, dès que les onglets changent pendant l'appui (nouvel onglet, fermeture, réordonnancement), car les indices ne désignent plus les mêmes onglets.
- Bandeau : un glisser de plus de 4 px suivi d'un clic sur le même bandeau n'ouvre plus le renommage ; le suivi du double clic est remis à zéro au franchissement du seuil.
- README : le nom d'un panneau remplace le titre de l'onglet sans nom ; le ✕ du bandeau demande confirmation quand un programme tourne.

## 0.1.0-alpha.132 — 2026-10-19 · « Documentation des bandeaux et du glisser-déposer »

- README : le texte sur les bandeaux de panneau, le glisser-déposer, les menus d'onglet et de bandeau et le nuancier est regroupé dans une section « Souris » ; la phrase du clic droit n'est plus dupliquée dans le paragraphe des raccourcis.
- `docs/e2e.md` : nouvelle section « Bandeaux et glisser-déposer » (visibilité et couleur du bandeau, ✕, clic et double clic, seuil de 4 px, quatre moitiés, survol d'onglet de 0,5 s, lâcher sur un onglet, Échap, réordonnancement, menus, nuancier) et les cinq points de revue.

## 0.1.0-alpha.131 — 2026-10-19 · « Glisser-déposer des panneaux et des onglets »

- On tire un panneau par son bandeau (au-delà de 4 px) : la moitié visée d'un autre panneau s'éclaire (découpe par les diagonales), et au lâcher le panneau s'y installe ; lâché sur un onglet de la barre, il passe à droite de tout cet onglet.
- Survoler un onglet 0,5 s pendant le glisser l'affiche (réveil de la boucle à l'échéance, une seule bascule par survol) ; on peut alors lâcher sur l'un de ses panneaux.
- On tire un onglet le long de la barre pour le réordonner : un repère vertical montre la place d'insertion ; un simple clic garde son effet (activation, double clic pour renommer).
- Échap, un lâcher hors cible, un autre bouton pressé, la perte du focus ou l'ouverture d'un menu annulent le glisser sans toucher à la disposition, et réaffichent l'onglet de départ si un survol en avait affiché un autre ; Échap n'est alors pas transmis au terminal.
- Pendant un glisser, la souris (mouvements, molette) n'est jamais rapportée à l'application du terminal ; le curseur prend la forme « saisie ».
- Un glisser ne démarre ni pendant un menu, une confirmation de fermeture, un renommage ou un glisser de barre ; il s'annule sans panique si le shell du panneau tiré se termine ou si l'onglet tiré disparaît.
- Le champ du glisser de barre de split devient `divider_drag` ; « Déplacer dans un nouvel onglet » passe par `Model::move_pane`.

## 0.1.0-alpha.130 — 2026-10-19 · « Machine de glisser-déposer »

- Nouveau module `drag` : seuil de 4 px, côté de dépôt par les deux diagonales du rectangle, index d'insertion d'onglet d'après le milieu des onglets, survol d'onglet de 500 ms (une seule bascule par survol).
- `Model::move_pane`, `Model::move_tab` et `Model::accepts_drag` : un dépôt ne lance, ne ferme ni ne vide aucun shell ; terme ou cible disparus, dépôt sur soi-même ou renommage en cours n'ont aucun effet fâcheux.

## 0.1.0-alpha.129 — 2026-10-19 · « Menu d'onglet invalidé par la fin d'un shell »

- Un menu d'onglet ou le nuancier ouvert se ferme dès qu'un terminal se termine ou est fermé : l'index d'onglet visé pouvait se décaler et « Fermer l'onglet », « Fermer les autres onglets » ou la couleur touchaient un autre onglet.

## 0.1.0-alpha.128 — 2026-10-19 · « Menus d'onglet et de bandeau »

- Clic droit sur un onglet : menu de l'onglet cliqué (renommer, changer la couleur, nouvel onglet, fermer, fermer les autres).
- Clic droit sur un bandeau de panneau : menu du panneau (divisions qui héritent de son dossier, agrandir, déplacer dans un nouvel onglet, renommer, fermer).
- « Changer la couleur » remplace le menu par le nuancier au même point ; choisir une pastille ou la couleur par défaut recolore l'onglet.
- « Fermer les autres onglets » demande confirmation si un programme tourne dans l'un des onglets fermés.
- Les menus restent refusés pendant une confirmation de fermeture ou un renommage.

## 0.1.0-alpha.127 — 2026-10-19 · « Menus contextuels paramétrés et nuancier »

- Le menu contextuel dépend désormais d'une cible (`MenuTarget` : panneau, onglet, bandeau, nuancier) et porte sa propre liste d'entrées, en remplacement de la constante commune.
- Nouvelles entrées : fermer l'onglet, fermer les autres onglets (grisée avec un seul onglet), changer la couleur, déplacer dans un nouvel onglet, renommer le panneau, couleurs du nuancier et couleur par défaut.
- Le nuancier dessine une pastille carrée de la couleur devant chaque libellé.
- Le menu de panneau est inchangé ; l'ouverture des autres menus et l'exécution des nouvelles entrées viendront ensuite.

## 0.1.0-alpha.126 — 2026-10-19 · « Bandeau cliquable : focus, fermeture, renommage du panneau »

- Un clic sur le titre d'un bandeau donne le focus au panneau ; le ✕ le ferme (avec confirmation si un programme tourne).
- Un double clic sur le titre renomme le panneau : le bandeau montre le texte tapé suivi de « ▌ » ; un nom vide rend le titre du shell.
- Un clic droit sur un bandeau est absorbé ; aucun clic sur un bandeau n'est jamais transmis au terminal (vim, htop).
- Un seul renommage à la fois : démarrer celui d'un panneau annule celui d'un onglet, et inversement.

## 0.1.0-alpha.125 — 2026-10-19 · « Bandeau de titre sur chaque panneau d'un onglet divisé »

- Module `pane_header` : géométrie pure (`split_header`, `header_at`, `headers_visible`) ; le bandeau (une rangée de la police de base) apparaît quand l'onglet montre au moins deux panneaux, sans zoom.
- `pane_rects` devient le rectangle du contenu : grille, sélection, clics et dessin restent justes ; un panneau plus bas que le bandeau garde une grille 1×1.
- Les bandeaux sont dessinés dans la passe de chrome, à la couleur de la division parente ; le ✕ n'apparaît que sur le bandeau survolé (et pas s'il est trop étroit), un changement de survol redessine la fenêtre.
- `pane_title` : nom du panneau, sinon titre du shell ; utilisé par les bandeaux et le titre d'onglet.

## 0.1.0-alpha.124 — 2026-10-19 · « Dessin du bandeau de panneau »

- `PaneHeaderSpec` et `pane_header_chrome` : fond de la couleur du panneau (assombri sans le focus), titre tronqué avec « … » avant le bouton, texte lisible sur le fond.
- `pane_header_close_rect` : bouton ✕ collé au bord droit, dessiné aux couleurs de l'onglet (survol compris) seulement si `show_close`.
- Image de référence `pane_header.png` et tests unitaires associés.

## 0.1.0-alpha.123 — 2026-10-19 · « Couleur d'onglet choisie et couleur de bandeau »

- `tab_accents` rend une couleur par onglet : celle choisie au nuancier (même sans `random`), sinon l'accent tiré en mode aléatoire, sinon la configuration ; `TabSpec.accent` la reçoit directement.
- `header_color` : couleur du bandeau d'un panneau = celle de sa division parente (ou des divisions de la configuration sans parent).
- `ACCENT_NAMES` : noms français des douze couleurs du nuancier.

## 0.1.0-alpha.122 — 2026-10-19 · « Déplacer panneaux et onglets dans le modèle »

- `Tab` : `insert_term`, `insert_term_at_root` et `parent_split_of` accueillent un terminal existant d'un côté donné ; nouveau champ `color` (couleur d'onglet choisie au nuancier).
- `Workspace` : `move_term_to_pane`, `move_term_to_tab`, `move_term_to_new_tab`, `move_tab` et `close_other_tabs` ; un déplacement ne touche à aucun shell, retire l'onglet d'origine vidé et focalise le terminal déplacé.
- `Workspace` : `set_tab_color`, `rename_pane` et `pane_name` ; le nom d'un panneau suit son terminal et disparaît à sa fermeture.
- Tests dans `workspace_arrange_tests.rs`.

## 0.1.0-alpha.121 — 2026-10-19 · « Insertion d'un panneau d'un côté donné »

- `rustty-layout` : nouveau type `Side` (haut, bas, gauche, droite) avec l'axe de division et l'ordre du nouveau panneau.
- `TabLayout::insert` place un nouveau panneau d'un côté d'un panneau cible, `insert_root` enveloppe tout l'arbre (ou crée la racine d'un onglet vide), `parent_split` donne la division qui contient directement un panneau.
- `split` s'appuie désormais sur `insert` (droite ou bas) : le doublon dans `node.rs` disparaît, l'insertion vit dans `insert.rs`.
- Tests unitaires et propriétés (`insert`, `close`, `insert_root` mêlés aux opérations existantes).

## 0.1.0-alpha.120 — 2026-10-19 · « Le nouveau panneau part du dossier courant »

- Diviser un panneau ou ouvrir un onglet (raccourci, menu contextuel ou bouton « + ») lance le nouveau shell dans le dossier courant du panneau actif, comme `--cwd=current` de kitty.
- `rustty-pty` : `Pty::cwd()` rend le dossier du programme au premier plan, à défaut celui du shell, via `/proc/<pid>/cwd` sous Linux et `proc_pidinfo` sous macOS ; `None` sous Windows ou quand le dossier n'existe plus (repli silencieux sur le dossier hérité).
- L'effet `SpawnTerm` nomme le panneau d'origine (`cwd_of`) ; `TermWindow::spawn` reçoit un `Launch { shell, cwd }`.
- Tests de `TermWindow` déplacés dans `term_window_tests.rs`.

## 0.1.0-alpha.119 — 2026-10-09 · « Compatibilité avec clippy récent »

- Tests et décodage RGB : `chunks_exact` à taille constante remplacé par `as_chunks::<N>()` (`graphics/image.rs`, `graphics/downscale.rs`, `term/image_budget_tests.rs`), exigé par le clippy de la CI.

## 0.1.0-alpha.118 — 2026-10-09 · « Photos remises d'aplomb »

- `rustty img` : l'orientation EXIF est appliquée après décodage (`ImageDecoder::orientation` puis `DynamicImage::apply_orientation`) ; les photos de téléphone prises en portrait ne s'affichent plus couchées. Un EXIF illisible laisse l'image telle quelle.
- `img::decode` : décodage au format deviné, testé avec un JPEG portant un segment EXIF construit à la volée.
- README : mention de l'orientation EXIF.

## 0.1.0-alpha.117 — 2026-10-09 · « Plus de bouton collé après alt-tab »

- Souris : à la perte du focus, le bouton tenu est relâché auprès du terminal qui a reçu l'appui (cellule bornée à son panneau) et le filtre de mouvement est remis à zéro ; après un alt-tab, vim ou tmux ne reçoivent plus de glisser fantôme.
- `mouse_input::take_held`, fonction pure partagée par le relâchement et la perte du focus.
- `docs/e2e.md` : parcours alt-tab avec un bouton tenu.

## 0.1.0-alpha.116 — 2026-10-09 · « L'atlas de glyphes s'agrandit au lieu de se vider »

- Rendu : un atlas de glyphes plein double de taille (512 → 1024 → 2048) au lieu d'être reconstruit à taille égale ; il n'est vidé qu'à 2048. Une page CJK pleine en petite police n'entraîne plus une reconstruction à chaque image ni des glyphes faux.
- La construction des glyphes d'une image fait jusqu'à 4 passes (deux agrandissements, un vidage à la taille maximale, la passe finale) pour que toutes les instances pointent dans l'atlas final.
- Découpage sans changement de comportement : le cache de glyphes (`build_glyphs`, `glyph_instance`, `load_glyph`, `rebuild_atlas`) passe de `renderer.rs` à `renderer/glyph_cache.rs`.

## 0.1.0-alpha.115 — 2026-10-09 · « Mémoire des images posées bornée »

- Protocole graphique : au placement, l'image est réduite à sa taille affichée en pixels (colonnes × largeur de cellule, rangées × hauteur, marge ×2 pour le zoom, jamais agrandie, `graphics::fit_display`) ; une petite image garde le même `ImageData` que le magasin.
- Budget de 320 Mio (`PLACED_BUDGET`) d'images posées par terminal, écran et historique : au-delà, les placements absents de l'écran sont retirés du plus ancien au plus récent, puis ceux de l'écran ; le placement le plus récent reste toujours affiché. Chaque image n'est comptée qu'une fois.
- `ImageData::source` rattache une copie réduite à son image d'origine : `a=d,d=i` retire aussi les placements réduits.
- Boucles `img` sur de grandes photos ou PNG 8192² répétés avec `c=1,r=1` ne font plus gonfler la mémoire sans limite.
- README : taille conservée et budget des images posées.

## 0.1.0-alpha.114 — 2026-10-09 · « Hauteur des images bornée »

- Protocole graphique : l'emprise d'un placement est bornée à la largeur du terminal et à 4 écrans de haut (`MAX_SCREENS_PER_IMAGE`), rapport d'aspect conservé ; `c=1,r=65535` ou une image très haute n'inondent plus l'historique.
- `graphics::extent` prend désormais le maximum `(colonnes, rangées)` au lieu de la seule largeur.

## 0.1.0-alpha.113 — 2026-10-09 · « Transferts graphiques interrompus abandonnés »

- Protocole graphique : un morceau dont la partie contrôle porte d'autres clés que `m=`, `q=` et `i=`, ou un `i=` différent, ouvre une nouvelle commande et abandonne la transmission interrompue (`m=1` sans `m=0`) au lieu d'y être avalé ; `a=p` et `a=d` ne sont donc jamais ajoutés à un transfert en attente.
- Après une erreur en cours de transmission, seuls les morceaux de suite (même `i=` ou aucun) sont écartés ; une commande complète est de nouveau exécutée.
- RIS (`ESC c`) remet l'accumulateur de morceaux à zéro et vide le magasin d'images, comme kitty.

## 0.1.0-alpha.112 — 2026-10-09 · « Onglets tronqués, modules découpés, parcours e2e »

- Barre d'onglets : `fit_title` renvoie `""` à 0 cellule et `…` à 1 cellule (plus de débordement) ; le dernier onglet est tronqué à la place restante (au moins 3 cellules de titre) au lieu d'être abandonné.
- Découpage sans changement de comportement : `chrome.rs` devient `chrome/` (`title_fit.rs`, `tests.rs`), tests de `model`, `grid` et `workspace` déplacés dans des fichiers `*_tests.rs`, fermeture et renommage extraits de `model.rs` vers `model/close.rs`.
- `docs/e2e.md` : parcours des correctifs des tâches 8 à 11 (menu, zoom, sélection, souris, configuration, OSC 52).
- README : `RUSTTY_LOG=rustty=debug`, option `[window] osc52_clipboard`.

## 0.1.0-alpha.111 — 2026-10-09 · « Lanceur et surface : finitions »

- `Exec=` du `.desktop` : deuxième couche d'échappement du type « string » (`\\`, `\n`, `\t`, `\r`) après la citation, une valeur ne s'étend plus sur plusieurs lignes.
- Surface perdue de façon durable : un seul redessin immédiat par série d'échecs, puis saut jusqu'à une image réussie (plus de boucle à 100 % de processeur).
- `--init-config` : repli sur une création exclusive quand le système de fichiers n'accepte pas les liens durs (jamais d'écrasement).
- Bandeau d'un `--config` introuvable : message neutre (« <chemin> introuvable »), exact au démarrage comme au rechargement à chaud.

## 0.1.0-alpha.110 — 2026-10-09 · « Démarrage, presse-papiers et lanceur plus robustes »

- `--config` vers un fichier inexistant n'est plus silencieux : bandeau « introuvable : valeurs par défaut ».
- `--init-config` écrit via un temporaire puis un lien dur : jamais de fichier à moitié écrit, jamais d'écrasement, temporaire toujours nettoyé.
- `--install-desktop` écrit chaque fichier via un temporaire puis un renommage atomique.
- `Exec=` du `.desktop` conforme à la spécification : `%` doublé, guillemets et échappements pour les caractères réservés.
- Surface perdue ou périmée : reconfigurée puis redessin immédiat demandé (plus d'image sautée jusqu'au prochain événement).
- Nouvelle option `[window] osc52_clipboard` (défaut `true`) pour refuser l'écriture dans le presse-papiers par OSC 52.
- `build.rs` : avertissement explicite quand l'icône Windows n'est pas embarquée (compilation croisée) ; `--install-desktop` dit « rien à installer hors de Linux » sur macOS.

## 0.1.0-alpha.109 — 2026-10-09 · « Souris et clavier, cas limites »

- Le relâchement d'un bouton est désormais rapporté au terminal qui a reçu l'appui, même si la souris a quitté le panneau (cellule bornée à la grille) : plus de bouton « resté enfoncé » côté application.
- Rapports de mouvement filtrés : un seul par cellule traversée au lieu d'un par pixel (`MotionFilter`).
- Le défilement de l'affichage d'un terminal efface sa sélection, qui ne désignait plus les mêmes lignes.
- Le glisser d'une barre de split est annulé (curseur remis) quand la barre disparaît (changement d'onglet, panneau fermé) ou que la fenêtre perd le focus.
- `ctrl+1`, `ctrl+9` et `ctrl+0` envoient le chiffre lui-même, comme xterm.
- `cell_at` et `cell_at_clamped` déplacés dans `cell_hit.rs` ; relâchement et mouvement dans `mouse_input.rs`.

## 0.1.0-alpha.108 — 2026-10-09 · « Zoom, molette et sélection plus justes »

- Zoom de police : une taille configurée hors de 4–72 pt ne va plus à contre-sens (80 pt ne rétrécit plus sur « agrandir »).
- Le zoom clavier ignore la dernière position de la souris quand elle est sortie de la fenêtre : il vise le panneau focalisé.
- Molette du pavé tactile : le défilement en pixels se mesure à la hauteur de cellule du panneau visé, plus à celle de la taille de base.
- Atlas de glyphes dimensionné selon la cellule (512 à 2048 px, puissance de deux) : fini les 16 Mio de VRAM par taille de police.
- La sélection est effacée quand la grille de son terminal change (reflow ou zoom).

## 0.1.0-alpha.107 — 2026-10-09 · « menu contextuel : corrections »

- Le texte du bandeau n'est plus imprimé par-dessus le menu : nouvelle passe `Pass::Menu` après le bandeau.
- Menu ouvert, le curseur et le survol de la barre d'onglets ne se figent plus : dans le menu, curseur par défaut et barre non survolée ; hors du menu, comportement normal.
- Les raccourcis affichés sont figés à l'ouverture (`ContextMenu::new`) au lieu d'être recalculés à chaque mouvement.
- Le menu ne dépasse plus une fenêtre étroite : libellés et raccourcis sont coupés avec `…`.
- Un clic droit hors du menu le ferme puis ouvre le nouveau menu au point cliqué.
- Le menu se ferme quand son panneau meurt (`--hold`).
- Le menu ne s'ouvre pas pendant une confirmation de fermeture ou un renommage.
- Test de correspondance entrées/actions exhaustif sur les huit entrées.

## 0.1.0-alpha.106 — 2026-10-09 · « rustty img : limites HTTP franches »

- Une réponse HTTP de plus de 64 Mio donne l'erreur « réponse trop volumineuse (plus de 64 Mio) » au lieu d'être tronquée en silence.
- Un statut HTTP d'erreur s'affiche en français (« code HTTP 404 ») et le téléchargement a un délai global de 30 s.
- L'encodage PNG en mémoire remonte une erreur au lieu de paniquer.

## 0.1.0-alpha.105 — 2026-10-09 · « rustty img : afficher une image »

- Nouvelle commande `rustty img <source>` : lit un fichier local ou une URL `http(s)://` (corps limité à 64 Mio), décode (PNG, JPEG, GIF, WebP, BMP), réduit à 2048 px de côté au plus (Lanczos3) et l'émet en séquences graphiques kitty (`a=T`, PNG, base64 par morceaux de 4096 caractères). Fonctionne aussi dans kitty. Rien n'est écrit en cas d'erreur (message en français, code de sortie 1).
- `TermWindow::resize` transmet désormais la taille d'une cellule au `Term` (par panneau, selon sa police), même quand la grille ne change pas, pour calculer les cellules couvertes par une image ; il renvoie vrai quand la grille change.
- Dépendances : `ureq` 3 (HTTP), `base64`, et décodeurs `image` jpeg/gif/webp/bmp.
- Usage et README mis à jour (« Afficher une image »), parcours manuel dans `docs/e2e.md`.

## 0.1.0-alpha.104 — 2026-10-09 · « Images trop grandes pour le GPU ignorées »

- `rustty-render` : une image dont un côté dépasse `max_texture_dimension_2d` du GPU (inférieur à 8192 sur les moteurs GL/GLES) n'est plus envoyée à wgpu, qui paniquait sur l'erreur de validation : elle n'est simplement pas dessinée, et un message le signale une seule fois par image. Une sortie de terminal hostile ne peut plus faire tomber le rendu.
- Nouvelle fonction pure `fits_device(largeur, hauteur, côté_max)` (image vide refusée), testée.

## 0.1.0-alpha.103 — 2026-10-09 · « Dessin des images dans les panneaux »

- `rustty-render` : les bandes d'image des lignes visibles sont dessinées juste après les fonds de cellule, sous le texte. `images::pane_images` (pur) traduit chaque bande en rectangle pixels et coordonnées de texture : une bande couvre au plus une cellule de haut, la dernière d'une image de hauteur fractionnaire est partielle ; une bande qui déborde à droite du panneau est rognée (texture comprise), une bande qui commence au-delà est ignorée, les lignes hors de la grille du panneau aussi.
- Nouveau pipeline `ImagePipeline` (`shaders/image.wgsl`) : un quad instancié par bande, texture de l'image entière en `Rgba8Unorm` (octets passés tels quels comme les couleurs de la palette), échantillonnage linéaire, alpha droit mélangé comme les glyphes couleur.
- Cache `ImageTextures` par identifiant d'image : chaque texture est envoyée une fois, puis oubliée dès qu'une passe porteuse de panneaux ne dessine plus l'image (la passe du bandeau, sans panneau, ne vide pas le cache). `Renderer::image_texture_count` (caché) pour les tests.
- Tests : géométrie des bandes (bandes fractionnaires, rognage à droite, bandes hors panneau, lignes sous la grille), image de référence `image_strip` (PNG 4×2 étiré sur 4×2 cellules) avec contrôle des quatre couleurs, libération des textures.
- Les tests hors écran partagent leurs aides (`tests/support`) ; les tests internes du renderer passent dans `renderer/tests.rs`.

## 0.1.0-alpha.102 — 2026-10-09 · « Curseur sauvegardé périmé sans effet sur le reflow »

- `rustty-vt` : un curseur DECSC périmé (laissé en bas par une application plein écran, puis `clear`) n'étend plus les rangées reprises par le reflow ; seuls le contenu, les images et le curseur vivant les bornent, l'invite n'est plus poussée dans l'historique quand la hauteur diminue en même temps. Un curseur sauvegardé hors de ces rangées est seulement borné, comme avant.
- `reflow` : seul le premier curseur (le vivant) retient les blancs de fin ; un curseur sauvegardé dans la queue blanche ou au-delà de la ligne se pose en fin de texte, sans multiplier les lignes vides.
- Les rangées d'écran faites d'espaces colorées sans attribut comptent comme vides, avec la même règle que le reflow (`reflow::is_blank`).
- Tests ajoutés : plusieurs curseurs sur une même ligne logique, curseur sur une ligne absente (`None`), DECSC périmé, rangées blanches colorées.

## 0.1.0-alpha.101 — 2026-10-09 · « Reflow des images, du curseur sauvegardé et de l'historique plein »

- `rustty-vt` : les bandes d'image survivent au reflow ; sur le chemin rapide la ligne garde toutes ses bandes (même au-delà de la nouvelle largeur, le rendu rogne), et les bandes de toutes les lignes source d'une ligne logique enroulée vont à sa première ligne produite, colonne conservée.
- `reflow` accepte plusieurs curseurs (`&[(ligne, colonne)]`) et rend leurs positions dans le même ordre ; sur l'écran principal, le curseur sauvegardé par `ESC 7` suit son caractère comme le curseur vivant (`ESC 8` y revient après un redimensionnement), retour à la ligne en attente compris.
- Historique plein : après le reflow, les lignes en trop sont retirées en tête jusqu'au début d'une ligne logique, plus aucune ligne d'historique ne commence par la suite d'une ligne enroulée.
- Une espace sans attribut compte comme blanc quelle que soit sa couleur : une queue à fond coloré ne fabrique plus de lignes vides au reflow (son fond est perdu) ; une seconde moitié de caractère large n'est jamais un blanc.
- Les rangées d'écran portant une image sous le curseur ne sont plus perdues au reflow.
- `reset.rs` repassé sous 300 lignes : le redimensionnement vit dans `term/resize.rs` (tests dans `term/resize_tests.rs`), les tests du reflow dans `reflow/tests.rs` et `reflow/perf.rs`.

## 0.1.0-alpha.100 — 2026-10-09 · « Affichage des images du protocole kitty »

- `rustty-vt` : `Term` exécute les commandes graphiques APC (`a=t`, `a=T`, `a=p`, `a=d`) ; l'image est posée à partir du curseur, une bande par rangée, avec défilement de l'écran et passage dans l'historique comme n'importe quelle ligne.
- Nouveau `ImageStore` (quota 256 Mio, oubli des plus anciennes) pour les images transmises avec `i=`, et `placement::extent` pour calculer l'emprise en cellules (taille naturelle, `c=` / `r=`, réduction à la largeur du terminal).
- Réponses `OK` / erreur (`ENOENT`, `EINVAL`…) selon `i=` et `q=` ; `d=a` / `d=i` retirent les bandes de la grille active ; `Term::set_cell_pixels` règle la taille de cellule (10×20 par défaut).

## 0.1.0-alpha.99 — 2026-10-09 · « Décodage d'images durci »

- `rustty-vt` : les dimensions d'un PNG sont lues dans l'en-tête et refusées (`EFBIG`) au-delà de 8192 px avant tout décodage de pixels ; le décodeur est de plus plafonné à 256 Mio d'allocation.
- Les images vides (largeur ou hauteur nulle, tous formats) sont rejetées (`EINVAL`).
- Documentation des invariants de `ImageData::new` (`debug_assert` sur la longueur RGBA) et de `Line::images` / `push_image` (`cols >= 1`).

## 0.1.0-alpha.98 — 2026-10-09 · « Images décodées et bandes rattachées aux lignes »

- `rustty-vt` : `graphics::decode` convertit PNG, RGB et RGBA bruts en RGBA (côté max 8192 px, longueur brute vérifiée), `ImageData` reçoit un identifiant unique au processus.
- `Placement` et `ImageStrip` (partagés par `Arc`, égalité par pointeur) décrivent une image posée et sa tranche par ligne ; `Line` porte `images()` / `push_image()`.
- Les bandes sont retirées par `reset`, `erase_range`, `insert_blank` et `delete` quand elles coupent la plage, et par `resize` si elles débordent ; écrire du texte par-dessus les conserve.
- Dépendance `image` (PNG seulement) ajoutée à `rustty-vt` ; rien n'est encore branché dans `Term`.

## 0.1.0-alpha.97 — 2026-10-09 · « Action graphique par défaut alignée sur kitty »

- `rustty-vt` : sans `a=`, une commande graphique est désormais `Transmit` (comme kitty) et non `TransmitAndPut`.
- Test ajouté : un premier morceau rejeté avec `m=1` voit ses suites écartées sans erreur parasite, et la transmission suivante aboutit.

## 0.1.0-alpha.96 — 2026-10-09 · « Images : analyse du protocole graphique »

- `rustty-vt` : nouveau module public `graphics` (commandes APC `G…` du protocole graphique kitty), sans effet tant que le hook `Term::apc` n'est pas branché.
- `parse` extrait les clés `a f i s v c r m q d t o` et la charge base64 ; clés inconnues ignorées, nombres invalides ramenés à `None`, `a`/`f` inconnus signalés par `invalid`.
- `Chunks` réassemble les morceaux (`m=1` … `m=0`), décode le base64 en une fois, refuse `t≠d` et `o=z`, et plafonne la charge à 64 Mio (`EFBIG`) ; les morceaux restants après une erreur sont écartés.
- `GraphicsError::code()` : `EINVAL`, `EFBIG`, `ENODATA`, `ENOENT`.

## 0.1.0-alpha.95 — 2026-10-09 · « Images : filtre APC »

- `rustty-vt` : nouveau module `apc` qui extrait les chaînes APC (`ESC _ … ESC \`) avant `vte`, qui les avalait silencieusement.
- Reconstitution d'une APC répartie sur plusieurs lectures ; un ESC isolé en fin de lecture est retenu puis rendu à `vte`, sans perte.
- Une APC dépassant 96 Mio est abandonnée jusqu'à son terminateur ; un ESC suivi d'autre chose que `\` dans une APC l'interrompt.
- Hook interne `Term::apc`, vide pour l'instant (rempli par les tâches suivantes du plan 8).

## 0.1.0-alpha.94 — 2026-10-09 · « Plan 8 : images et corrections différées »

- Plan `docs/superpowers/plans/2026-10-09-images.md` : protocole graphique kitty dans `rustty-vt` (filtre APC, bandes d'image rattachées aux lignes), dessin des images dans `rustty-render`, commande `rustty img <chemin|url>`.
- Le même plan reprend les mineurs différés des revues des plans 4 à 7 : menu contextuel, zoom, molette, souris, reflow, démarrage, lanceur, presse-papiers OSC 52, titres d'onglets.

## 0.1.0-alpha.93 — 2026-10-09 · « Menu : clics dans le menu »

- Un clic sur un séparateur, sur une entrée grisée ou dans la marge du menu le laisse ouvert au lieu de le fermer ; seul un clic hors du menu le ferme.

## 0.1.0-alpha.92 — 2026-10-09 · « Menu contextuel »

- `rustty` : menu au clic droit dans les panneaux — copier (grisé sans sélection), coller, diviser verticalement ou horizontalement, agrandir/réduire, renommer l'onglet, nouvel onglet, fermer le panneau cliqué (confirmation comprise), raccourcis affichés ; `shift`+clic droit dans les applications qui captent la souris ; fermeture par Échap, clic ailleurs, perte du focus ou redimensionnement ; dessiné au-dessus de tout.
- README et `docs/e2e.md`.

## 0.1.0-alpha.91 — 2026-10-09 · « Menu contextuel, modèle »

- `rustty` : modèle pur du menu contextuel — entrées (copier, coller, diviser, agrandir/réduire, renommer l'onglet, nouvel onglet, fermer le panneau) reliées aux actions de la configuration, raccourci le plus court affiché, placement borné à la fenêtre, test de clic (séparateurs et entrées grisées inactifs) et dessin.

## 0.1.0-alpha.90 — 2026-10-09 · « Plan 7 : menu contextuel »

- Plan d'implémentation du menu au clic droit dans les panneaux (copier, coller, diviser, agrandir, renommer l'onglet, nouvel onglet, fermer le panneau). Les images (`img`) passent au plan 8.

## 0.1.0-alpha.89 — 2026-10-09 · « Corrections de revue »

- Reflow quinze fois plus rapide (10 000 lignes d'historique : 5,6 ms au lieu de 82 ms) : les lignes qui tiennent déjà sont seulement mises à la largeur, plus de saccade en glissant une barre.
- Plus aucune ligne perdue quand le curseur est en haut d'un panneau qu'on rétrécit.
- Redimensionner pendant vim ou less réorganise aussi l'écran principal et l'historique au lieu de les tronquer.
- Le bandeau (confirmation de fermeture, erreur de configuration) reste au-dessus d'un panneau zoomé.

## 0.1.0-alpha.88 — 2026-10-09 · « Documentation des panneaux »

- README : section « Installer » (`cargo install --path crates/rustty`, `cargo install --git …`, `--install-desktop`, `--init-config`), raccourcis à jour, zoom par panneau, glisser des barres, reflow ; `docs/e2e.md` complété.
- `rustty` : la molette et le focus quittent `input.rs` pour `wheel_input.rs`.

## 0.1.0-alpha.87 — 2026-10-09 · « Glisser les barres »

- `rustty` : les barres de split se glissent à la souris (saisie élargie à 4 px, même sans bordure), le curseur devient ↔ ou ↕ au survol, le contenu des panneaux se réorganise (reflow).

## 0.1.0-alpha.86 — 2026-10-09 · « Zoom par panneau »

- `rustty` : zoom de police par panneau — `ctrl+molette`, `ctrl+plus`, `ctrl+minus`, `ctrl+0` ne changent que le panneau sous la souris (sinon le panneau actif) ; les autres panneaux, la barre d'onglets et les bandeaux gardent la taille de la config. Un renderer par taille en usage, créé à la demande et libéré quand plus aucun panneau ne s'en sert.

## 0.1.0-alpha.85 — 2026-10-09 · « Rendu par-dessus »

- `rustty-render` : `Renderer::render_onto` dessine par-dessus une image existante (sans effacer), pour composer une même image avec plusieurs tailles de police.

## 0.1.0-alpha.84 — 2026-10-09 · « Reflow »

- `rustty-vt` : reflow au changement de largeur — l'écran principal et l'historique sont redécoupés selon les retours à la ligne automatiques (une ligne longue se replie quand le panneau rétrécit et se déplie quand il s'élargit), curseur reporté sur le même caractère, caractères larges jamais coupés, blancs de fin retirés ; l'écran alternatif n'est pas touché.

## 0.1.0-alpha.83 — 2026-10-09 · « Glisser une barre de split »

- `rustty-layout` : `TabLayout::drag_divider` place la barre d'une division sous la souris (ratio borné à 0,1–0,9, refusé quand un panneau est zoomé) et `split_axis` donne son orientation.

## 0.1.0-alpha.82 — 2026-10-09 · « ctrl+tab et --init-config »

- `ctrl+tab` / `ctrl+shift+tab` changent d'onglet (déliables par `"none"`).
- `rustty --init-config` écrit la configuration d'exemple complète et commentée (raccourcis compris) au chemin par défaut ou à celui de `--config`, sans jamais écraser un fichier existant.

## 0.1.0-alpha.81 — 2026-10-09 · « Plan 6 : panneaux »

- Plan d'implémentation de la deuxième salve de demandes : `rustty --init-config` pour éditer les raccourcis, `ctrl+tab` / `ctrl+shift+tab`, glisser les barres de split à la souris, reflow des lignes au redimensionnement, zoom de police propre au panneau survolé (barre d'onglets inchangée), installation documentée par `cargo install`. Les images (`img`) passent au plan 7.

## 0.1.0-alpha.80 — 2026-10-09 · « Corrections de revue »

- Renommage : l'onglet s'élargit à chaque frappe (le nom n'est plus tronqué) ; l'édition s'arrête sur toute autre action, tout clic dans la barre ou dans un panneau (fini le `git push` tapé dans le nom de l'onglet, ou le mauvais onglet renommé après en avoir ouvert un).
- Couleurs d'onglet : un fond choisi sans couleur de texte reçoit un texte lisible ; les couleurs de texte claire et sombre suivent la luminance, y compris sur un thème clair.
- Zoom : un seul cran par événement de molette (moins de rechargements de polices) ; `ctrl+shift+0` revient aussi à la taille configurée (`0` demande shift en AZERTY).

## 0.1.0-alpha.79 — 2026-10-09 · « Icône partout »

- Icône `res/rustty.svg` partout : PNG 16–512, `.ico` et `.icns` générés par `scripts/icons.sh` dans `assets/icons/` ; icône de fenêtre, identifiant d'application `rustty` (Wayland `app_id`, X11 `WM_CLASS`), icône embarquée dans l'exécutable Windows (`build.rs` + `winresource`), `rustty --install-desktop` installe le lanceur et les icônes hicolor sous `~/.local/share`.
- Journal : par défaut les dépendances ne parlent qu'en cas d'erreur (plus d'avertissement d'`arboard` au lancement sous GNOME).
- README et `docs/e2e.md` : nouvelles options, renommage, zoom, icône.

## 0.1.0-alpha.78 — 2026-10-09 · « Barres, couleurs et zoom »

- `rustty` : barres de split dessinées dans l'interstice (épaisseur et couleur de `[splits]`, ou couleur tirée au sort par division ; sans barre, panneaux bord à bord), couleurs aléatoires des onglets avec texte lisible, zoom de police par `ctrl+molette`, `ctrl+plus`, `ctrl+minus`, `ctrl+0` (4 à 72 points, retour à la taille configurée), rendu extrait dans `render.rs`.

## 0.1.0-alpha.77 — 2026-10-09 · « Renommage des onglets »

- `rustty` : renommage des onglets au double clic ou par `ctrl+shift+alt+t` — édition dans la barre (Entrée valide, Échap annule, retour arrière), caractères de contrôle ignorés, 64 caractères au plus, nom vide = titre du shell ; le nom remplace `{title}` dans le gabarit.

## 0.1.0-alpha.76 — 2026-10-09 · « Accents et titres d'onglet »

- `rustty` : tirage reproductible de couleurs d'accent parmi les 12 couleurs vives de la palette (jamais deux fois de suite la même) ; chaque onglet et chaque division reçoivent la leur à la création ; un onglet peut porter un nom personnalisé.

## 0.1.0-alpha.75 — 2026-10-09 · « Style de la barre d'onglets »

- `rustty-render` : la barre d'onglets suit `[tabs]` — marges horizontale et verticale, espacement entre onglets, couleurs configurées — et accepte une couleur d'accent par onglet (assombrie quand l'onglet est inactif) avec un texte automatiquement contrasté (`Rgba::luminance`, `readable_on`). Rendu par défaut inchangé.

## 0.1.0-alpha.74 — 2026-10-09 · « Barres de split »

- `rustty-layout` : chaque division porte un identifiant stable (`SplitId`, celui de la fenêtre qu'elle a créée) et `TabLayout::dividers` rend le rectangle de chaque barre entre panneaux.

## 0.1.0-alpha.73 — 2026-10-09 · « Options de personnalisation »

- `rustty-config` : section `[splits]` (barre avec ou sans, épaisseur, couleur, couleur aléatoire par division), marges horizontale et verticale et espacement des onglets, section `[tabs.colors]` (couleurs d'onglet et tirage aléatoire), actions `rename_tab`, `increase_font_size`, `decrease_font_size`, `reset_font_size` avec leurs raccourcis par défaut, noms de touches `plus`, `minus`, `equal`, bornes validées.

## 0.1.0-alpha.72 — 2026-10-09 · « Plan 5 : personnalisation »

- Plan d'implémentation des demandes du 2026-10-09 : barre de split (avec ou sans, largeur, couleur fixe ou aléatoire par split), marges et espacement des onglets, renommage des onglets (double clic, `ctrl+shift+alt+t`), couleurs d'onglet fixes ou aléatoires avec texte contrasté, zoom de police (ctrl+molette, ctrl++, ctrl+-, ctrl+0), icône `res/rustty.svg` partout (fenêtre, barre des tâches, exécutable Windows, menus Linux), journal sans avertissements de dépendances. L'affichage d'images (`img`) fera l'objet du plan 6.

## 0.1.0-alpha.71 — 2026-10-09 · « Corrections de revue »

- `rustty-pty` : la libération d'un `Pty` ne bloque plus l'appelant — le shell est tué et moissonné dans un thread détaché (SIGHUP, grâce, SIGKILL) ; le thread lecteur capture une panique du traitement et la signale par `PtyEvent::Failed` au lieu de disparaître.
- `rustty` : un panneau dont le lecteur a paniqué est fermé avec un bandeau d'erreur, l'application continue ; la molette au pixel (pavé tactile) accumule les fractions de ligne au lieu de les perdre.

## 0.1.0-alpha.70 — 2026-10-09 · « Harnais pty et écrivain cédé »

- `rustty-pty` : le harnais de tests répond aux demandes de ConPTY par l'écrivain disponible (y compris celui cédé par `take_writer`), ce qui faisait échouer un test sur Windows.

## 0.1.0-alpha.69 — 2026-10-09 · « Le terminal s'ouvre »

- `rustty` : fenêtre winit + surface wgpu, un shell par panneau, clavier (raccourcis puis encodage), souris (barre d'onglets avec ✕ au survol, sélection avec copie, collage, molette, rapports aux applications), onglets et splits, opacité, bandeaux, rechargement de la configuration à chaud, fin de shell avec `--hold`, icône et titre avec la version.
- CI : bibliothèques Wayland et xkbcommon sur Linux pour compiler winit.
- Docs : `docs/e2e.md` (parcours manuel) et README (lancement, raccourcis).

## 0.1.0-alpha.68 — 2026-10-09 · « Surface et frame »

- `rustty` : surface wgpu (format non-sRGB ou vue linéaire, composition alpha prémultipliée pour l'opacité, acquisition robuste), et construction pure de la `Frame` (panneaux, onglets, sélection, fond avec opacité).

## 0.1.0-alpha.67 — 2026-10-09 · « Rechargement de la config »

- `rustty` : surveillance du fichier de configuration (`notify`, répertoire parent) et rechargement sûr — fichier absent = défauts, fichier invalide = ancienne config conservée avec le message d'erreur.

## 0.1.0-alpha.66 — 2026-10-09 · « TermWindow »

- `rustty` : réveils de l'interface (`UserEvent`, `Wake`) et `TermWindow` — `Term` sous verrou, thread lecteur qui alimente l'émulation, renvoie ses réponses au PTY et réveille la boucle, thread écrivain, resize, défilement, sondage de fin de shell.

## 0.1.0-alpha.65 — 2026-10-09 · « Modèle d'interface »

- `rustty` : modèle pur des décisions d'interface — actions de la configuration, clics sur la barre d'onglets, confirmation de fermeture quand des programmes tournent, fermeture de la fenêtre, fin de shell avec ou sans `--hold`, opacité bornée — rendues sous forme d'effets testés.

## 0.1.0-alpha.64 — 2026-10-09 · « Titres et bandeau »

- `rustty` : gabarit des titres d'onglet, titre de fenêtre avec la version, bandeau d'une ligne (erreur, information, confirmation) rendu en chrome.

## 0.1.0-alpha.63 — 2026-10-09 · « Onglets et panneaux »

- `rustty` : `Tab` (arbre de panneaux ↔ terminaux) et `Workspace` (onglets, actif, nouveau/fermer/suivant/précédent/numéro, split, focus directionnel, redimensionnement, rotation, zoom), purs et testés.

## 0.1.0-alpha.62 — 2026-10-09 · « Géométrie de fenêtre »

- `rustty` : barre d'onglets (haut, bas, cachée, seuil `min_tabs`), zone de contenu, rectangles des panneaux avec interstice, cellule et panneau sous la souris.

## 0.1.0-alpha.61 — 2026-10-09 · « Sélection »

- `rustty` : sélection en cellules (ancre, tête, ordre de lecture) et extraction du texte depuis un instantané (caractères larges, lignes repliées, fins de ligne nettoyées).

## 0.1.0-alpha.60 — 2026-10-09 · « Rapports souris »

- `rustty` : encodage des événements souris pour les applications (modes X10, normal, bouton, tous mouvements ; legacy et SGR ; modificateurs ; molette).

## 0.1.0-alpha.59 — 2026-10-09 · « Encodage clavier »

- `rustty` : encodage xterm des touches (contrôle, alt, touches nommées, F1–F12, paramètre de modificateurs, mode curseur application) et collage assaini avec encadrement (mode 2004).

## 0.1.0-alpha.58 — 2026-10-09 · « Touches → raccourcis »

- `rustty` : traduction des touches winit en combinaisons de la configuration (minuscules, touches nommées, F1–F12, modificateurs).

## 0.1.0-alpha.57 — 2026-10-09 · « Écrivain PTY »

- `rustty-pty` : `PtyWriter` + `spawn_writer` (thread écrivain alimenté par un canal, l'interface ne bloque jamais), `Pty::take_writer`, `Pty::has_running_children` (groupe de premier plan sur Unix).

## 0.1.0-alpha.56 — 2026-10-09 · « Crate rustty »

- Nouvelle crate binaire `rustty` : ligne de commande (`--config`, `--hold`, `--version`, `--help`), journalisation `tracing` pilotée par `RUSTTY_LOG`, chargement de la configuration avec repli sur les défauts.

## 0.1.0-alpha.55 — 2026-10-08 · « Plan 4 : le binaire »

- Plan d'implémentation du binaire `rustty` (14 tâches) : ligne de commande, thread écrivain PTY, clavier (raccourcis, encodage xterm, collage), souris (rapports, sélection), géométrie, onglets et espace de travail, titres et bandeau, modèle d'interface à effets, `TermWindow`, rechargement de la configuration, surface wgpu et frame, boucle winit.

## 0.1.0-alpha.54 — 2026-10-08 · « Lignes sous ConPTY »

- `rustty-pty` : le test des 2 000 lignes extrait les numéros indépendamment des séquences de contrôle que ConPTY intercale sur la même ligne ; vérifie toujours l'ordre strict, sans perte ni doublon.

## 0.1.0-alpha.53 — 2026-10-08 · « ConPTY répondu »

- `rustty-pty` : le harnais de tests répond aux demandes de position du curseur (`ESC[6n`) comme un vrai terminal ; ConPTY n'émet rien tant qu'il n'a pas cette réponse, ce qui bloquait tous les tests Windows. Sur macOS, la sortie pompée en continu a levé le blocage.

## 0.1.0-alpha.52 — 2026-10-08 · « Tests pty bornés »

- `rustty-pty` : les tests d'intégration pompent la sortie dans un thread et bornent chaque attente (`try_wait` sondé) ; un blocage devient un échec qui montre la sortie lue, au lieu de suspendre la CI (macOS et Windows restaient coincés sur une lecture bloquante).

## 0.1.0-alpha.51 — 2026-10-08 · « CI bornée »

- CI : délai de 30 minutes par job et tests exécutés un à la fois, pour qu'un test bloqué (GPU ou pty) échoue en nommant le coupable au lieu d'occuper le runner six heures.

## 0.1.0-alpha.50 — 2026-10-08 · « Corrections de revue »

- `rustty-render` : le repli par couverture teste les polices du système sans copier leurs octets, à chasse fixe d'abord, et mémorise les échecs par bloc Unicode (plus de gel par icône inconnue).
- `rustty-render` : après une reconstruction d'atlas en cours d'image, les instances sont recréées en une seconde passe (plus de glyphes corrompus pendant une image).
- `rustty-pty` : un shell tué par un signal est rapporté `Signaled` (et non `Exited(1)`).
- `rustty-pty` : contrat de fin de flux documenté pour Windows (ConPTY ne ferme le tube qu'à la libération du `Pty` : sonder `try_wait`).
- Écart assumé avec la spec pour l'alpha : atlas RGBA8 unique, cache par `(char, variante)`, reconstruction totale au débordement (R8, clé par glyphe et éviction LRU viendront plus tard).

## 0.1.0-alpha.49 — 2026-10-08 · « Barre d'onglets »

- `rustty-render` : disposition de la barre d'onglets, boutons de fermeture ✕ sur pastille arrondie avec couleurs de survol, bouton « + », test de clic ; image de référence.
- README : statut des cinq crates et régénération des images de référence.

## 0.1.0-alpha.48 — 2026-10-08 · « Renderer »

- `rustty-render` : `Renderer` assemble fonds, glyphes (cache + atlas reconstruit au débordement), décorations et chrome en une passe ; opacité du fond par l'alpha ; images de référence comparées hors écran sur les trois OS.

## 0.1.0-alpha.47 — 2026-10-08 · « Instances de grille »

- `rustty-render` : `Frame`/`PaneFrame`/`Chrome` décrivent une image à dessiner ; `pane_instances` transforme un `Snapshot` en fonds fusionnés, demandes de glyphes, soulignements, barrés et curseur (bloc plein ou creux, barre, souligné), avec rognage à la zone visible.

## 0.1.0-alpha.46 — 2026-10-08 · « Pipeline de glyphes »

- `rustty-render` : texture d'atlas RGBA8 avec envoi par région, quads texturés monochromes (couleur d'instance) ou couleur (emoji), échantillonnage au pixel près.

## 0.1.0-alpha.45 — 2026-10-08 · « Pipeline de quads »

- `rustty-render` : rectangles colorés instanciés en coordonnées pixels avec mélange alpha, vérifiés par relecture.

## 0.1.0-alpha.44 — 2026-10-08 · « Contexte GPU hors écran »

- `rustty-render` : `GpuContext::headless` (matériel ou rendu logiciel), cible hors écran `Offscreen` avec relecture des pixels, passe d'effacement. CI Linux équipée de lavapipe pour exécuter les tests GPU.

## 0.1.0-alpha.43 — 2026-10-08 · « Atlas de glyphes »

- `rustty-render` : `AtlasPacker` place les bitmaps par étagères avec une marge d'un pixel ; coordonnées de texture normalisées.

## 0.1.0-alpha.42 — 2026-10-08 · « Glyphes procéduraux »

- `rustty-render` : lignes de boîte, blocs, trames et symboles powerline dessinés par le renderer, nets quelle que soit la police.

## 0.1.0-alpha.41 — 2026-10-08 · « Rastérisation »

- `rustty-render` : `Rasterizer` (swash) produit des bitmaps RGBA8 pour contours, contours couleur et emojis bitmap ; `FontSet::glyph` cherche le glyphe dans les variantes, puis dans les polices du système qui couvrent le caractère, puis dans la police embarquée.

## 0.1.0-alpha.40 — 2026-10-08 · « Polices »

- `rustty-render` : `FontSet` charge la famille configurée ou un repli à chasse fixe (quatre variantes), police DejaVu Sans Mono embarquée en dernier recours et pour les tests, métriques de cellule (largeur, hauteur, ligne de base, soulignement, barré).

## 0.1.0-alpha.39 — 2026-10-08 · « Crate render et palette »

- `rustty-render` : `Rgba` et `Palette` (16 couleurs ANSI, cube 6×6×6, gris, vraies couleurs ; gras vif, inversion, atténuation, texte caché).

## 0.1.0-alpha.38 — 2026-10-08 · « Thread lecteur »

- `rustty-pty` : `spawn_reader` lit le pseudo-terminal par blocs de 64 Kio et pousse `PtyEvent::Data` puis `Eof` dans un canal ou un rappel ; 2 000 lignes livrées dans l'ordre sans perte.

## 0.1.0-alpha.37 — 2026-10-08 · « Pseudo-terminal »

- `rustty-pty` : `Pty::spawn` lance le shell dans un pseudo-terminal ; lecture clonable, écriture, redimensionnement, code de sortie, `kill`, et le processus est tué à la destruction. Tests avec un vrai shell sur Unix et Windows.

## 0.1.0-alpha.36 — 2026-10-08 · « Crate pty »

- `rustty-pty` : `Shell` (défaut `$SHELL`, `/bin/sh` ou `powershell.exe`), environnement `TERM`/`COLORTERM`, `PtySize` bornée à une cellule, `PtyError`.

## 0.1.0-alpha.35 — 2026-10-08 · « Plan pty et render »

- Plan d'implémentation des crates `rustty-pty` (shell dans un pseudo-terminal, thread lecteur) et `rustty-render` (palette, polices avec repli et police embarquée, glyphes procéduraux, atlas, pipelines wgpu, renderer testé hors écran contre des images de référence, barre d'onglets), quatorze tâches.

## 0.1.0-alpha.34 — 2026-10-08 · « Corrections de revue »

- `rustty-config` : palette strictement de 16 couleurs ; deux graphies d'un même raccourci dans `[keys]` sont une erreur ; variation d'opacité bornée à ±1 et acceptée en nombre ou en chaîne (`+0.05` ou `"+0.05"`) ; les messages d'erreur d'action conservent le détail (variante inconnue, valeur hors plage).
- `rustty-layout` : un `resize` avec un delta non fini est ignoré au lieu de corrompre le ratio.

## 0.1.0-alpha.33 — 2026-10-08 · « Portabilité Windows »

- Fins de ligne forcées en LF par `.gitattributes` (le fichier d'exemple est comparé octet à octet) ; le test du chemin de configuration par défaut accepte la disposition Windows (`rustty\config\rustty.toml`).

## 0.1.0-alpha.32 — 2026-10-08 · « Fichier d'exemple »

- `rustty-config` : `DEFAULT_TOML`, fichier d'exemple commenté publié dans `docs/rustty.example.toml`, garanti égal aux défauts par les tests.
- README : statut des trois crates et section Configuration.

## 0.1.0-alpha.31 — 2026-10-08 · « Chargement de la configuration »

- `rustty-config` : `Config::load` (fichier absent = défauts, illisible = erreur avec le chemin), chemin par défaut `~/.config/rustty/rustty.toml` et équivalents macOS et Windows.

## 0.1.0-alpha.30 — 2026-10-08 · « Actions et raccourcis »

- `rustty-config` : actions (onglets, divisions, focus, redimensionnement, zoom, rotation, opacité, presse-papiers, défilement, rechargement), table de raccourcis par défaut surchargeable dans `[keys]`, `"none"` pour délier, erreurs nommant le raccourci fautif.

## 0.1.0-alpha.29 — 2026-10-08 · « Combinaisons de touches »

- `rustty-config` : `KeyCombo` analysé depuis `ctrl+shift+t`, alias des modificateurs et des touches nommées, forme canonique, erreurs nommant le raccourci fautif.

## 0.1.0-alpha.28 — 2026-10-08 · « Sections de configuration »

- `rustty-config` : sections `font`, `window`, `tabs` (avec style du bouton de fermeture) et `colors` (palette Catppuccin Mocha par défaut), clés inconnues refusées, erreurs positionnées ligne et colonne, validation des bornes.

## 0.1.0-alpha.27 — 2026-10-08 · « Crate config »

- `rustty-config` : type `Rgb` analysé depuis `#rrggbb`, avec erreurs nommant la valeur fautive.

## 0.1.0-alpha.26 — 2026-10-08 · « Zoom et invariants »

- `rustty-layout` : zoom d'une fenêtre sur tout l'onglet ; tests par propriétés garantissant couverture sans chevauchement, une entrée par fenêtre et focus toujours valide, quelle que soit la suite d'opérations.

## 0.1.0-alpha.25 — 2026-10-08 · « Voisinage »

- `rustty-layout` : `neighbor` choisit la fenêtre adjacente partageant le plus long bord, pour les déplacements de focus au clavier.

## 0.1.0-alpha.24 — 2026-10-08 · « Redimensionnement et rotation »

- `rustty-layout` : `resize` sur la division la plus proche de l'axe demandé, ratio borné à 10–90 % ; `rotate` inverse l'orientation d'une division.

## 0.1.0-alpha.23 — 2026-10-08 · « Fermeture de fenêtre »

- `rustty-layout` : `TabLayout::close` promeut le panneau frère et transfère le focus ; fermer la dernière fenêtre vide l'onglet.

## 0.1.0-alpha.22 — 2026-10-08 · « Divisions »

- `rustty-layout` : `TabLayout::split` horizontal et vertical, rectangles avec ratio et espace entre panneaux, bornes dégénérées sans panique.

## 0.1.0-alpha.21 — 2026-10-08 · « Crate layout »

- `rustty-layout` : géométrie (`Rect`, `Axis`, `Direction`, `WindowId`) et `TabLayout` à une fenêtre avec focus.

## 0.1.0-alpha.20 — 2026-10-08 · « Plan layout et config »

- Plan d'implémentation des crates `rustty-layout` (arbre de divisions, voisinage, zoom, invariants par propriétés) et `rustty-config` (sections TOML, couleurs, raccourcis, actions, chargement, fichier d'exemple), douze tâches.

## 0.1.0-alpha.19 — 2026-10-08 · « Icône carrée »

- `assets/icon.svg` : viewBox carré 840 × 840, dessin d'origine centré verticalement, prêt pour la génération des icônes ICO, ICNS et PNG.

## 0.1.0-alpha.18 — 2026-10-08 · « Mascotte et icône »

- Identité visuelle : mascotte crabe en tête du README (`assets/logo.png`, version 512 px ; original 1254 px dans `assets/logo-1254.png`) et icône vectorielle de l'application (`assets/icon.svg`), utilisée par le futur binaire.
- `res/` devient la zone de dépôt des visuels bruts, hors git.

## 0.1.0-alpha.17 — 2026-10-08 · « Corrections de revue »

- `rustty-vt` : le resize des rangées garde la ligne du curseur visible en échangeant des lignes avec l'historique ; la vue reste stable quand de la sortie arrive pendant la relecture de l'historique ; nouvel événement `TermEvent::ModeChanged` pour les modes qui concernent l'hôte ; une couleur SGR étendue tronquée ne pose plus d'attributs parasites ; les titres OSC gardent leurs points-virgules ; RIS rafraîchit le titre et ED 3 remet le décalage d'affichage à zéro.

## 0.1.0-alpha.16 — 2026-10-08 · « Instantané et défilement de l'affichage »

- `rustty-vt` : `Snapshot` pour le renderer, défilement de l'affichage dans l'historique, scénarios de bout en bout figés par insta, test de robustesse sur du bruit.
- README : statut et commandes de développement.

## 0.1.0-alpha.15 — 2026-10-08 · « Redimensionnement »

- `rustty-vt` : `Term::resize` borne curseurs et région, redimensionne grilles et historique, sans rewrap.

## 0.1.0-alpha.14 — 2026-10-08 · « Caractères larges »

- `rustty-vt` : caractères CJK et emojis sur deux cellules, retour à la ligne en fin de ligne, nettoyage des moitiés orphelines, combinants attachés à la première moitié.

## 0.1.0-alpha.13 — 2026-10-08 · « Séquences ESC et réinitialisation »

- `rustty-vt` : IND, RI, NEL, HTS/TBC, désignation G0/G1 du jeu graphique DEC, RIS.

## 0.1.0-alpha.12 — 2026-10-08 · « Titre, presse-papiers et requêtes »

- `rustty-vt` : titre de fenêtre (OSC 0/2), écriture du presse-papiers (OSC 52, lecture refusée), réponses DA1, DA2, DSR 5 et 6.

## 0.1.0-alpha.11 — 2026-10-08 · « Modes et écran alternatif »

- `rustty-vt` : modes DEC (touches application, origine, autowrap, curseur, souris, SGR souris, focus, collage encadré), écrans alternatifs 47/1047/1049, modes ANSI insertion et LNM, forme du curseur DECSCUSR.

## 0.1.0-alpha.10 — 2026-10-08 · « Attributs SGR »

- `rustty-vt` : gras, atténué, italique, souligné (avec sous-paramètres), clignotant, inversé, caché, barré, couleurs 16, 256 et vraies couleurs dans les deux syntaxes.

## 0.1.0-alpha.9 — 2026-10-08 · « Effacement et édition »

- `rustty-vt` : ED (dont effacement de l'historique), EL, ECH, ICH, DCH, IL, DL, SU, SD, avec respect de la région de défilement.

## 0.1.0-alpha.8 — 2026-10-08 · « Déplacements du curseur »

- `rustty-vt` : lecture des paramètres CSI ; CUU/CUD/CUF/CUB/CNL/CPL/CHA/VPA/CUP/HVP, DECSTBM, mode origine, DECSC/DECRC et CSI s/u.

## 0.1.0-alpha.7 — 2026-10-08 · « Cœur du terminal »

- `rustty-vt` : façade `Term` pilotée par `vte` avec dispatch séparé de la logique ; impression de texte, retour à la ligne différé, mode insertion, combinants, contrôles C0, défilement vers l'historique.

## 0.1.0-alpha.6 — 2026-10-08 · « Objets-valeur du terminal »

- `rustty-vt` : `Cursor`, `CursorShape`, `SavedCursor`, `Modes`, `Charset`/`Charsets` (table graphique DEC), `TabStops`, `ScrollRegion`, `Outbox`, chacun testé isolément.

## 0.1.0-alpha.5 — 2026-10-08 · « Scrollback »

- `rustty-vt` : `Scrollback` borné, indexé depuis la ligne la plus récente.

## 0.1.0-alpha.4 — 2026-10-08 · « Grille »

- `rustty-vt` : `Grid` avec défilement par région dans les deux sens, effacement et redimensionnement.

## 0.1.0-alpha.3 — 2026-10-08 · « Ligne de grille »

- `rustty-vt` : `Line` avec insertion, suppression, effacement, redimensionnement et table annexe des caractères combinants.

## 0.1.0-alpha.2 — 2026-10-08 · « Cellule et style »

- `rustty-vt` : types `Color`, `Attrs`, `Style`, `Cell` ; cellule effacée conservant les couleurs.

## 0.1.0-alpha.1 — 2026-10-08 · « Workspace et CI »

- Workspace Cargo (edition 2024, version unique), crate `rustty-vt` vide exposant `VERSION`.
- CI GitHub Actions : fmt, clippy en mode strict, tests sur Linux, macOS et Windows.

## 0.0.3 — 2026-10-08 · « Plan modulaire »

- Plan des fondations restructuré en seize tâches : objets-valeur isolés (`Cursor`, `Modes`, `Charsets`, `TabStops`, `ScrollRegion`, `Outbox`), façade `Term` composée, dispatch `vte::Perform` séparé de la logique, un module par famille d'opérations.

## 0.0.2 — 2026-10-08 · « Plan des fondations »

- Plan d'implémentation détaillé du workspace, de la CI et de la crate `rustty-vt` en quinze tâches, tests avant code.

## 0.0.1 — 2026-10-08 · « Naissance du projet »

- Spécification de conception de la v0.1 : intention, architecture en six crates,
  flux de données, configuration TOML, stratégie de tests, jalons.
- README, licence GPL-3.0, journal des modifications.
