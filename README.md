<p align="center">
  <img src="assets/logo.png" width="320" alt="Mascotte rustty : un crabe orange souriant dans une fenêtre de terminal">
</p>

# rustty

Émulateur de terminal accéléré par GPU, écrit en Rust, inspiré de
[kitty](https://sw.kovidgoyal.net/kitty/).

<p align="center">
  <img src="crates/rustty-render/tests/golden/window.png" width="640" alt="Fenêtre rustty composée hors écran par le renderer : barre de titre maison avec icônes Material et pastilles, deux onglets dont un bleu, deux panneaux sous leurs bandeaux colorés">
  <br><sub>Fenêtre composée hors écran par le renderer, comparée à son image de référence en CI sur Linux, macOS et Windows.</sub>
</p>

> Statut : alpha utilisable. Le binaire `rustty` ouvre une fenêtre GPU, lance
> le shell, gère onglets (bouton ✕ au survol), splits, sélection, presse-papiers,
> scrollback, opacité, barres de split et couleurs d'onglets configurables,
> renommage des onglets, zoom de police et rechargement de la configuration à
> chaud. Les panneaux d'un onglet divisé portent un bandeau et se déplacent à
> la souris ; les onglets se réordonnent en les glissant. La fenêtre dessine
> sa propre barre de titre : icônes Material, double clic pour renommer la
> fenêtre, nuancier pour colorer la barre, réglages et dossier à portée de
> clic. Plus de 840 tests couvrent la logique et le rendu ; le parcours
> manuel est dans `docs/e2e.md`.

## Développement

```bash
cargo test --workspace                       # tous les tests
cargo clippy --workspace --all-targets -- -D warnings
cargo insta review                           # accepter les snapshots de grille modifiés
```

Les benchmarks (`cargo run --release -p rustty-vt --example audit`, idem
`-p rustty-render`) et leurs résultats chantier par chantier sont dans
`docs/perf.md`.

Les tests de rendu comparent des images de référence (`crates/rustty-render/tests/golden/`)
produites avec la police embarquée DejaVu Sans Mono. Pour les régénérer après un
changement voulu du rendu : `UPDATE_GOLDEN=1 cargo test -p rustty-render --test offscreen`,
puis vérifier les PNG à l'œil avant de les committer. `window.png` est la
fenêtre complète (barre de titre, onglets, bandeaux, texte) ; `python3 -I
scripts/showcase.py SORTIE.webp` en compose la carte vitrine 1200×630 avec le
logo (`python3 -I scripts/showcase_test.py` la teste), et
`scripts/material-icons.sh` régénère la police d'icônes de la barre de titre.

## Installer

```bash
cargo install --path crates/rustty                          # depuis un clone du dépôt
cargo install --git https://github.com/yrbane/rustty rustty # sans cloner
rustty --install-desktop                                    # lanceur et icône : menus Linux, rustty.app sous macOS
rustty --init-config                                        # fichier de configuration à éditer
```

Le binaire va dans `~/.cargo/bin` (à mettre dans le `PATH`). `--init-config`
écrit `~/.config/rustty/rustty.toml`, complet et commenté : les raccourcis se
redéfinissent dans sa section `[keys]` (`"none"` en délie un), et la
configuration se recharge à chaud.

## Lancer

```bash
cargo run -p rustty                      # fenêtre avec le shell par défaut
cargo run -p rustty -- --config ~/r.toml # autre fichier de configuration
cargo run -p rustty -- --hold            # garder le panneau quand le shell sort
RUSTTY_LOG=rustty=debug cargo run -p rustty  # journal détaillé
cargo run -p rustty -- --install-desktop # lanceur + icône (menus Linux, ~/Applications/rustty.app sous macOS)
```

Sous Linux, `--install-desktop` écrit `rustty.desktop` et les icônes sous
`~/.local/share` : GNOME, KDE et les autres associent alors la fenêtre
(identifiant `rustty`) à son icône. Sous macOS, elle crée
`~/Applications/rustty.app` : rustty apparaît dans le Launchpad, Spotlight et
le Dock comme les autres applications. Le bundle contient une copie de
l'exécutable, la commande est donc à relancer après une mise à jour. Lancé
depuis le bundle, rustty ouvre un shell de connexion (`-l`, pour retrouver le
`PATH` du profil) et fixe `LANG` d'après les réglages du système quand
l'environnement n'en donne pas. Sous Windows, l'icône est embarquée dans
l'exécutable. Les icônes se régénèrent depuis `assets/icon.svg` avec
`scripts/icons.sh`.

### Raccourcis

Raccourcis par défaut (modifiables dans `[keys]`) : `ctrl+shift+t` nouvel onglet,
`ctrl+shift+q` fermer l'onglet, `ctrl+shift+e` / `ctrl+shift+o` split vertical /
horizontal, `shift+flèches` focus, `ctrl+flèches` redimensionner, `ctrl+shift+c` /
`ctrl+shift+v` copier / coller, `shift+page_up` / `shift+page_down` historique, `ctrl+shift+left` / `ctrl+shift+right` ou `ctrl+shift+tab` / `ctrl+tab` onglet précédent / suivant, `alt+1`…`alt+5` onglet n, `ctrl+shift+z` zoom, `ctrl+shift+r` rotation, `ctrl+shift+f5` recharger la config, `ctrl+shift+alt+t` (ou double clic sur l'onglet) renommer l'onglet, `ctrl+plus` / `ctrl+minus` / `ctrl+0` et `ctrl+molette` taille de police du panneau survolé (les autres panneaux et la barre d'onglets ne changent pas). Les barres de split se glissent à la souris ; au redimensionnement, les lignes se réorganisent (reflow).

### Souris : bandeaux, glisser-déposer et menus

- **Barre de titre.** Avec la barre maison (`[titlebar] enabled = true`, le
  défaut), on tire la fenêtre par la barre (au-delà de 4 px ; en dessous,
  c'est un clic sans effet) ; les pastilles de droite réduisent, agrandissent
  ou restaurent, et ferment la fenêtre avec la même confirmation que la croix
  du système quand un programme tourne encore. À gauche, cinq icônes
  Material : réglages ouvre le fichier de configuration dans l'éditeur (créé
  depuis le modèle s'il manque), dossier ouvre le dossier courant du panneau
  actif dans l'explorateur, couleur ouvre un nuancier sous le bouton : une
  pastille colore le fond de la barre pour la session, « Couleur du fichier »
  retire cette couleur, « Par défaut » l'écrit dans `[titlebar] background`
  de la configuration sans toucher au reste du fichier (commentaires, ordre
  et formatage conservés) ; A− et A+ réduisent et agrandissent la police du
  panneau actif, d'un point par clic, comme `ctrl+moins` et `ctrl+plus`
  (`ctrl+0` rend la taille configurée). Double-cliquer le titre (ou `ctrl+shift+alt+w`)
  renomme la fenêtre en place : Entrée valide, Échap annule, un nom vide
  rend le titre du shell. Les huit bords et coins
  redimensionnent la fenêtre (marge `resize_border`, curseur adapté), sauf
  quand elle est agrandie. Cliquer la barre ferme un menu ouvert et termine un
  renommage. Le clic droit n'y fait rien.
- **Bandeau de panneau.** Dès qu'un onglet affiche au moins deux panneaux (sans
  zoom), chaque panneau porte en haut un bandeau d'une rangée : son titre (le
  nom donné au panneau, sinon le titre annoncé par le shell, tronqué avec `…`)
  à gauche, et à droite un bouton ✕ qui apparaît au survol (masqué sur un
  bandeau de moins de 6 cellules) et ferme le panneau. Il prend la couleur de
  la division qui contient le panneau (réglages `[splits]`). Le nom d'un panneau
  remplace aussi le titre de l'onglet quand ce panneau a le focus et que
  l'onglet n'a pas de nom à lui. Un onglet à un
  seul panneau, ou un panneau agrandi, n'a pas de bandeau. Un clic sur le
  bandeau focalise le panneau, un double clic le renomme ; le bandeau n'est
  jamais transmis aux applications qui captent la souris. Le ✕ du bandeau
  demande confirmation quand un programme tourne dans le panneau, comme la
  fermeture d'un panneau.
- **Modale de confirmation.** Fermer un panneau, un onglet, les autres
  onglets ou la fenêtre pendant qu'un programme y tourne encore (avec
  `confirm_close_with_running_children = true`, le défaut) ouvre une boîte
  centrée : le message dit ce qui va fermer, « Entrée pour confirmer, Échap
  pour annuler », et deux boutons « Annuler » / « Fermer » (« Quitter » pour
  la fenêtre). Derrière, toute la fenêtre est floutée et assombrie par le GPU
  (deux passes au quart de la taille, puis un voile), et plus rien ne reçoit
  la souris ni le clavier : clic hors des boutons, molette, onglets, barre de
  titre et bords sont sans effet tant que la boîte est là. Le flou ne coûte
  rien quand aucune modale n'est ouverte.
- **Déplacer un panneau.** On le tire par son bandeau (au-delà de 4 px ; en
  dessous, c'est un clic) : la moitié visée d'un autre panneau (haut, bas,
  gauche ou droite, délimitées par les diagonales) s'éclaire et le panneau s'y
  installe au lâcher. Survoler un onglet 0,5 s l'affiche, on peut alors lâcher
  sur l'un de ses panneaux ; lâcher directement sur un onglet (même le sien)
  place le panneau à droite de tout l'onglet. Le shell n'est jamais tué ni
  relancé. `Échap`, un lâcher hors cible ou sur le panneau lui-même annulent
  et réaffichent l'onglet de départ. Un panneau seul dans son onglet n'a pas
  de bandeau et ne se tire donc pas.
- **Réordonner les onglets.** On tire un onglet le long de la barre ; un repère
  vertical montre où il s'insérera, et l'onglet actif reste le même. Un simple
  clic garde son effet (activation, double clic pour renommer).
- **Menus au clic droit.** Dans un panneau : copier, coller, diviser, agrandir,
  renommer l'onglet, nouvel onglet, fermer le panneau (`shift`+clic droit dans
  une application qui capte la souris). Sur un onglet : renommer, changer la
  couleur, nouvel onglet, fermer, fermer les autres. Sur un bandeau : diviser
  horizontalement ou verticalement, agrandir, déplacer dans un nouvel onglet,
  renommer, fermer le panneau. « Changer la couleur » ouvre un nuancier de
  12 couleurs vives plus « Couleur par défaut » ; le choix s'affiche même avec
  `[tabs.colors] random = false`.
- **Infobulle de correction.** Quand la souris s'arrête sur un mot **souligné**
  par un programme (le mod [ortho](https://github.com/yrbane/claude-ortho) de
  Claude Code souligne les fautes de la zone de saisie), rustty demande à un
  serveur [LanguageTool](https://languagetool.org) local ce qu'il en pense et
  affiche au-dessus du mot une petite boîte : le message et jusqu'à six
  suggestions. Un **clic sur une suggestion** l'envoie au programme sous forme
  d'un jeton que le mod ortho remplace dans le brouillon ; la boîte disparaît
  dès que la souris quitte le mot, à la première touche ou si le mot n'est plus
  là. Rien ne part si LanguageTool ne tourne pas (nouvel essai après 30 s) ;
  s'il écoute **sans répondre** (serveur gelé, par exemple lancé par une
  session Claude Code suspendue avec Ctrl+Z), la boîte le dit à la place des
  suggestions.
  Le mod s'installe à l'invite de Claude Code :
  `/plugin install ortho --marketplace yrbane/claude-ortho`.
  Réglages `[spellcheck]` ; contrat avec le mod dans
  [`docs/superpowers/specs/2026-10-30-spell-popup-design.md`](docs/superpowers/specs/2026-10-30-spell-popup-design.md).
- **Liens.** Les hyperliens déclarés par les programmes (`OSC 8`, comme
  `ls --hyperlink=always` ou `gcc` récent) sont du texte ordinaire jusqu'au
  survol : le lien entier se souligne (même coupé par un retour automatique),
  le curseur devient une main si le geste est tenu, et au bout de 400 ms une
  infobulle montre la cible (tronquée au milieu au-delà de 60 cellules) avec
  le geste attendu. `ctrl+clic` ouvre le lien dans le navigateur par défaut
  (l'ouvreur du bureau : `xdg-open`, `open`, `rundll32`) ; `[links] click =
  "plain"` fait du clic simple le geste, un glisser reste une sélection.
  Quand le programme suit la souris (`vim`, `tmux`), il faut `shift` en plus,
  comme pour la sélection. Seuls les schémas de `[links] schemes` (`http`,
  `https`, `file`, `mailto`, `ftp`, `ssh`, `git` par défaut) sont reconnus ;
  les autres restent du texte. Un double clic n'ouvre qu'une fois.

## Afficher une image

```bash
rustty img photo.png                     # fichier local
rustty img https://exemple.org/photo.jpg # URL http(s), 64 Mio au plus
alias img='rustty img'                   # à mettre dans ~/.bashrc ou ~/.zshrc
```

L'image s'affiche dans le panneau courant, via le protocole graphique de kitty ;
elle défile avec le texte, suit le zoom de police et disparaît avec `clear`.
Formats : PNG, JPEG, GIF (première image), WebP, BMP ; l'orientation EXIF des
photos est appliquée. Les images de plus de
2048 px de côté sont réduites avant l'envoi. `rustty img` marche aussi dans kitty.

Côté terminal, chaque image posée est conservée à sa taille affichée (marge ×2
pour le zoom) et les images posées (écran et historique) ne dépassent pas 320 Mio
par terminal : au-delà, les plus anciennes de l'historique disparaissent d'abord.

## Objectifs de la v0.1

- Fenêtre rendue par le GPU via `wgpu`, sur Linux (Wayland et X11), macOS et Windows.
- Émulation VT solide avec scrollback, couleurs vraies, polices et emojis.
- Onglets avec bouton de fermeture cliquable et réactif au survol, réordonnables
  à la souris, avec menu au clic droit et couleur au choix.
- Divisions horizontales et verticales de l'écran, redimensionnables au clavier
  et à la souris ; bandeaux de panneau et glisser-déposer des panneaux.
- Un nouvel onglet ou un nouveau panneau démarre dans le dossier du panneau actif
  (celui du programme au premier plan, sinon du shell ; Linux et macOS — sous
  Windows, le dossier personnel).
- Opacité du fond, configuration en TOML rechargée à chaud, raccourcis configurables.

## Configuration

Barre de titre maison, section `[titlebar]` : `enabled` (`true` par défaut ;
rustty retire les décorations du système et dessine sa propre barre en haut
de la fenêtre, au-dessus des onglets ; `false` rend la barre du système,
basculé à chaud au rechargement), `height` (28 px logiques), `background`,
`gloss` (reflet, 0 à 1), `separator_color`, `title_color`, `padding`,
`spacing`, `resize_border` (marge de redimensionnement, 6 px, 0 pour aucune),
`icon_size` (corps des icônes Material, 14 px logiques, 8 à 32 ; une icône ne
dépasse jamais les quatre cinquièmes de son bouton), `editor` (éditeur du
bouton réglages, `"code"` par défaut, guillemets doubles autour d'un chemin
avec espaces ; vide : `$VISUAL`, puis `$EDITOR`, en sautant les éditeurs de
terminal comme `vim` ou `nano` qui ne s'ouvriraient pas détachés, puis
l'ouvreur du bureau), `file_manager` (explorateur du bouton dossier, même
découpage ; vide : l'ouvreur du bureau), style commun des boutons `[titlebar.button]` (`size`,
fond, bordure, rayon, couleur d'icône et leurs variantes au survol) et
surcharges par bouton `[titlebar.buttons.<nom>]` avec `visible` : à gauche
`settings`, `color`, `folder`, `font_smaller`, `font_bigger` (icônes plates,
assombries comme le titre sur un fond clair), à droite `minimize`, `maximize`, `close` (pastilles rondes par
défaut). Les couleurs acceptent un alpha (`"#rrggbbaa"`). Actions clavier
`minimize_window`, `toggle_maximize`, `open_config`, `open_cwd` et
`pick_titlebar_color` (sans raccourci par défaut), `rename_window`
(`ctrl+shift+alt+w`). Le titre de la fenêtre est, dans l'ordre, le nom donné
à la fenêtre, le nom donné à l'onglet actif par « Renommer l'onglet », le titre
du shell ; la couleur de session choisie au nuancier suit la palette
`[colors]` au rechargement et « Par défaut » l'écrit dans le fichier.

Nouveautés de personnalisation : `[splits]` (barre entre panneaux avec ou
sans, épaisseur, couleur fixe ou tirée au sort pour chaque division),
`[tabs]` `padding_horizontal`, `padding_vertical`, `spacing`, et `[tabs.colors]`
(couleurs des onglets, ou `random = true` pour une couleur vive tirée au sort
par onglet, texte automatiquement lisible), `[window] osc52_clipboard`
(`true` par défaut ; `false` empêche les programmes d'écrire dans le
presse-papiers par la séquence OSC 52), `[window] decorations_theme` (`"dark"`
par défaut, `"light"` ou `"system"` : couleur de la barre de titre et des
bordures que rustty dessine lui-même quand le compositeur n'en fournit pas,
comme sous GNOME Wayland ; ne touche qu'à cette fenêtre, jamais au réglage du
bureau ; ne sert que si `[titlebar] enabled = false`), et `[spellcheck]` (`enabled`, `url` du
serveur LanguageTool, `http://127.0.0.1:8099` par défaut) pour l'infobulle de
correction au survol d'un mot souligné, et `[links]` (`click` : `"ctrl"` pour
ctrl+clic, `"plain"` pour le clic simple ; `schemes`, les schémas d'URL
soulignés et ouverts, `http`, `https`, `file`, `mailto`, `ftp`, `ssh` et
`git` par défaut) pour les hyperliens. `[colors] minimum_contrast` (`3.0` par
défaut) garantit un rapport de contraste WCAG entre tout texte et son fond :
un texte atténué (SGR 2) ou gris trop proche du fond est éclairci sur un thème
sombre, assombri sur un thème clair, juste assez et en gardant sa teinte ; la
transparence de la fenêtre est prise en compte (le pire fond visible derrière
est supposé, page blanche ou noir). `1.0` désactive, `21.0` force le noir ou
le blanc. Le texte caché et les glyphes de dessin (filets, blocs, braille,
icônes des polices Nerd) ne sont jamais retouchés.

Fichier TOML, `~/.config/rustty/rustty.toml` sur Linux (équivalents macOS et
Windows). Toutes les clés sont optionnelles ; le fichier d'exemple
[`docs/rustty.example.toml`](docs/rustty.example.toml) liste chaque clé avec
sa valeur par défaut et les raccourcis fournis.

## Pile technique

`winit` · `wgpu` · `portable-pty` · `vte` · `fontdb` · `swash`

## Licence

Rustty est distribué au choix sous licence [MIT](LICENSE-MIT) ou
[Apache 2.0](LICENSE-APACHE), à votre convenance.

Sauf mention contraire explicite, toute contribution soumise pour inclusion
dans rustty, au sens de la licence Apache 2.0, est placée sous cette double
licence, sans condition supplémentaire.

Polices embarquées, licences inchangées : DejaVu Sans Mono (licence DejaVu) et
Material Symbols Rounded (Apache 2.0), réduite aux icônes de la barre de titre
par `scripts/material-icons.sh` ; licences dans
`crates/rustty-render/assets/`.

Les dépendances restent sous leurs propres licences, permissives pour
l'essentiel (MIT, Apache 2.0, BSD, ISC, Zlib…) ; `option-ext`, transitive via
`directories`, est sous MPL-2.0 et n'est pas modifiée.
