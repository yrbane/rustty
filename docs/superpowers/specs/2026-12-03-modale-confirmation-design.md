# Modale de confirmation floutée — design

Date : 2026-12-03. Demande : « Les demandes de confirmation (par exemple pour
la fermeture d'un panneau ou d'un onglet…) doivent être faites dans une modale
derrière laquelle tout est flouté ! » Choix de l'utilisateur : modale dessinée
par rustty (pas de boîte de dialogue de l'OS), fond flouté.

## Intention

Aujourd'hui une fermeture qui demande confirmation (panneau, onglet, autres
onglets, fenêtre, quand `confirm_close_with_running_children` vaut `true` et
qu'un programme tourne encore) affiche un bandeau jaune d'une ligne en bas de
la fenêtre : Entrée confirme, Échap annule. Le bandeau est discret au point de
passer inaperçu, et la fenêtre reste utilisable derrière lui.

Désormais la confirmation est une **modale** : une boîte centrée, le reste de
la fenêtre flouté et assombri derrière elle, deux boutons cliquables, les
mêmes touches qu'avant. Rien d'autre ne réagit tant qu'elle est ouverte.

## Objectifs

- Une seule modale, pour les quatre demandes existantes (`CloseRequest::Tab`,
  `OtherTabs`, `Term`, `Window`). Le message dit ce qui va fermer.
- Fond flouté et assombri sous la boîte, calculé par le GPU à partir de
  l'image déjà rendue (panneaux, onglets, barre de titre, images).
- Clavier inchangé : Entrée confirme, Échap annule. Souris : clic sur
  « Fermer » (ou « Quitter » pour la fenêtre) confirme, clic sur « Annuler »
  annule, clic ailleurs ne fait rien. Le bouton survolé s'éclaircit.
- Identique sur Linux, macOS et Windows ; aucun coût GPU quand aucune modale
  n'est ouverte.
- Les tests de rendu hors écran couvrent la boîte (image de référence) et le
  flou (assertions sur pixels, tolérantes au GPU).

## Non-objectifs

- Pas de boîte de dialogue du système (portail xdg, NSAlert, MessageBox).
- Pas d'autres usages de la modale pour l'instant (renommage, erreurs de
  configuration gardent leur place) ; la boîte est écrite pour être réutilisée
  (message + deux boutons), sans en faire un cadre générique.
- Pas d'animation d'ouverture, pas de flou derrière le menu contextuel ni les
  infobulles.
- Pas de réglage de configuration : rayon et voile sont des constantes.

## Anti-objectifs

- Une modale qui laisse passer des frappes au shell ou des clics aux onglets.
- Un flou qui coûte à chaque image même sans modale, ou qui recrée des
  textures à chaque image pendant la modale.
- Une boîte qui déborde d'une petite fenêtre ou dont le texte se superpose.

## Comportement

### Déclenchement et fin

Inchangés : `Model::request_close` arme `pending_close` ; `confirm_pending`
exécute la fermeture, `cancel_pending` l'abandonne. Le bandeau de
confirmation disparaît (`Model::banner()` ne renvoie plus que les notices ;
`BannerKind::Confirm` est retiré). Le menu contextuel, le renommage et le
glisser de panneaux restent refusés pendant une confirmation (déjà le cas).

### Texte de la boîte

`Model::confirm_prompt() -> Option<ConfirmPrompt>` avec
`ConfirmPrompt { message: String, hint: &'static str, confirm_label: &'static str }` :

| Demande | message | confirm_label |
|---|---|---|
| `Term` | « Fermer ce panneau ? Un programme y tourne encore. » | « Fermer » |
| `Tab` | « Fermer cet onglet ? Des programmes y tournent encore. » | « Fermer » |
| `OtherTabs` | « Fermer les autres onglets ? Des programmes y tournent encore. » | « Fermer » |
| `Window` | « Quitter rustty ? Des programmes tournent encore. » | « Quitter » |

`hint` vaut toujours « Entrée pour confirmer, Échap pour annuler ». Le bouton
d'annulation s'appelle « Annuler ».

### Disposition (module pur `crates/rustty/src/confirm_dialog.rs`)

Toutes les dimensions en pixels physiques, dérivées de `CellMetrics` :

- `PADDING = 2 × metrics.width` horizontalement, `metrics.height` verticalement.
- Largeur de la boîte : `max(message, hint, boutons) + 2 × PADDING`, bornée à
  `[36 cellules, 72 cellules]` puis à `viewport.width − 2 cellules` ; le
  message est tronqué avec « … » s'il ne tient pas (comme le bandeau).
- Hauteur : `PADDING + rangée message + rangée hint + metrics.height/2 +
  rangée boutons + PADDING`, chaque rangée faisant `metrics.height + 2 × 4 px`.
- Boutons : largeur `libellé + 2 cellules`, hauteur une rangée, alignés à
  droite dans la boîte, « Annuler » à gauche de « Fermer », séparés d'une
  cellule.
- La boîte est centrée dans le viewport (arrondi vers le haut-gauche).

```
┌──────────────────────────────────────────────┐
│                                              │
│  Fermer cet onglet ? Des programmes y        │
│  Entrée pour confirmer, Échap pour annuler   │
│                                              │
│                      [ Annuler ] [ Fermer ]  │
└──────────────────────────────────────────────┘
```

`DialogLayout { rect, message: PixelRect, hint: PixelRect, cancel: PixelRect, confirm: PixelRect }`,
`layout(prompt_widths, viewport, metrics) -> DialogLayout`,
`hit(&DialogLayout, x, y) -> Option<DialogButton>` (`DialogButton::{Confirm, Cancel}`).

### Aspect

- Panneau : `ChromeShape` rayon 8 px (× échelle), fond `palette.background`
  opaque, bordure 1 px `palette.ansi[8]`.
- Message : `palette.foreground`. Hint : `ansi[8].lighten(0.25)` (le chrome
  ne passe pas par le contraste minimal des cellules).
- Bouton Annuler : fond `ansi[8]`, texte `foreground` ; bouton Fermer/Quitter :
  fond `ansi[1]`, texte lisible par `readable_on`. Survol : `lighten(0.15)`.
  Rayon 6 px, pas de bordure.
- Voile : le fond flouté est mélangé à 45 % de noir (`VEIL = 0.45`).

### Flou (crate `rustty-render`, `pipeline/blur.rs`, `shaders/blur.wgsl`)

`pub struct Blur` possédé par la fenêtre (pas par les `Renderer`, qui sont un
par taille de police) :

- `Blur::new(ctx, format)` : pipeline, sampler linéaire bord-à-bord, trois
  uniformes constants (horizontal, vertical, composition).
- `Blur::ensure_size(ctx, w, h)` : (re)crée, seulement si la taille change,
  la texture de scène (`w × h`, `RENDER_ATTACHMENT | TEXTURE_BINDING`, format
  de la vue de surface) et deux textures ping-pong au quart (`⌈w/4⌉ × ⌈h/4⌉`).
- `Blur::scene_view() -> &TextureView` : la cible que les passes habituelles
  dessinent à la place de la surface.
- `Blur::composite(ctx, target: &TextureView, veil: f32)` : quatre passes à
  triangle plein écran : scène → A (réduction ×4 où chaque pixel de scène
  compte : quatre lectures bilinéaires à ±1 px du centre du bloc), A → B
  (flou horizontal, 9 taps gaussiens, pas de 1 texel), B → A (flou
  vertical), A → `target` (agrandissement bilinéaire, `rgb × (1 − veil)`,
  alpha élevé vers 1 de `veil`). `Blur::release()` rend les textures à la
  fermeture de la modale.
- Aucun objet GPU créé à la composition ; les textures ne changent qu'au
  redimensionnement.

### Passes (binaire, `render.rs::present`)

Sans modale : inchangé. Avec `pending_close` :

1. `blur.ensure_size` ; les passes `Base`, `Size(..)`, `Overlay` dessinent
   dans `blur.scene_view()`.
2. `blur.composite(ctx, &surface_view, VEIL)`.
3. Nouvelle passe `Pass::Modal` (après `Menu`, qui est vide pendant une
   confirmation) : chrome de la boîte par `render_onto` sur la surface.

`pass_order` ajoute `Modal` en dernier ; `present` choisit la cible par passe.

### Entrées

- Clavier : inchangé (`input.rs` route déjà Entrée/Échap quand
  `pending_close` est armé ; tout le reste est avalé).
- Souris : pendant une confirmation, un appui gauche sur `confirm` →
  `confirm_pending()`, sur `cancel` → `cancel_pending()`, ailleurs → rien ;
  les autres boutons de souris et la molette → rien. Le mouvement met à jour
  `dialog_hover: Option<DialogButton>` (redessin au changement). La barre de
  titre reste déplaçable ? Non : la modale prend tout, y compris la barre
  (fermer la fenêtre par la croix pendant une confirmation de fenêtre
  redemanderait la même chose).

## Contraintes

- Règles du dépôt : TDD, `cargo fmt`, `clippy` sans avertissement, tests du
  workspace ; code en anglais, commentaires et commit en français ; version
  alpha + CHANGELOG dans le même commit ; `git add` ciblé.
- Les images de référence existantes ne bougent pas (le bandeau n'y figure
  pas). Nouvelle référence `confirm_dialog.png` pour la boîte seule.
- Le flou est testé par pixels : un carré blanc de 24 px sur fond noir,
  composé avec `veil = 0`, garde un centre > 160 (sigma ≈ 2 texels au quart
  entame un si petit carré) et un bord extérieur adouci (> 8 et < 240) ;
  avec `veil = 0.5`, le centre tombe dans 80..=150 ; une ligne d'un pixel
  laisse la même trace quelle que soit sa rangée dans le bloc 4×4.

## Décisions prises après relecture

Un relecteur a lu ce document sans voir la conversation ; voici ce qui a été
tranché pour lui (mes choix, pas ceux de l'utilisateur) :

- **Opacité < 1.** Le flou travaille dans la convention d'alpha des passes
  habituelles (la scène est rendue par les mêmes pipelines que la surface,
  `blend: None` sur les passes de flou) ; la composition fait
  `rgb × (1 − veil)` et `a = a + veil × (1 − a)`, ce qui garde l'invariant
  prémultiplié `rgb ≤ a`.
- **Format de la texture de scène.** Celui de la vue de surface
  (`Surface::view_format()`), pas celui de la surface ; hors écran,
  `OFFSCREEN_FORMAT`. `Blur::new` reçoit ce format.
- **Fenêtre minuscule.** Le plancher est `max(36 cellules, rangée de
  boutons)` ; si `viewport − 2 cellules` est plus petit, la boîte prend cette
  largeur et les boutons peuvent toucher la bordure. Pas de retour à la
  ligne : message et hint sont tronqués avec « … ».
- **Notices.** Une notice (`Banner::Error`/`Info`) reste dans la passe
  `Overlay`, donc floutée sous la modale ; elle réapparaît à la fermeture.
- **Curseur.** Flèche ordinaire pendant toute la modale ; le survol de lien
  et le survol des onglets sont quittés à l'ouverture.
- **`dialog_hover`** repasse à `None` quand la modale se ferme.
- **Renderer de la passe `Modal`.** Celui de la taille de base
  (`Renderers::base_key`), comme `Menu`.
- **Tests du modèle.** `model_tests.rs:248` et `:466` passent de
  `BannerKind::Confirm` à `confirm_prompt().is_some()`.
- **Textures minuscules.** `⌈w/4⌉` et `⌈h/4⌉` bornés à 1 au minimum.
- **Tolérances.** Les assertions de flou acceptent ±8 sur 255 ; la référence
  `confirm_dialog.png` passe par `assert_matches_golden` comme les autres.

## Laissé au constructeur

- Les coefficients gaussiens exacts (9 taps, sigma ≈ 2 texels de la texture
  réduite) et le nom des uniformes.
- La découpe des tests du module pur.
- L'ordre des commits, pourvu que chaque étape reste verte.
