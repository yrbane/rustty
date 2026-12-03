# Modale de confirmation floutée — plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** remplacer le bandeau de confirmation de fermeture par une modale centrée, fond flouté et assombri, boutons cliquables, Entrée/Échap conservés.

**Architecture:** le flou est un étage GPU de `rustty-render` (`Blur` : texture de scène, deux textures au quart, trois passes à triangle plein écran) que la fenêtre possède ; la boîte est un chrome pur de `rustty-render` (`chrome/dialog.rs`) comme la barre de titre ; le binaire route les passes vers la scène quand `pending_close` est armé, compose, puis dessine la boîte ; les entrées souris sont interceptées en tête de `on_press`, `on_cursor_moved`, `on_wheel`.

**Tech Stack:** Rust, wgpu/WGSL, winit ; tests hors écran (lavapipe en CI).

**Spec:** `docs/superpowers/specs/2026-12-03-modale-confirmation-design.md`

## Global Constraints

- TDD, `cargo fmt --all`, `cargo clippy --workspace --all-targets --examples` sans avertissement, `cargo test --workspace`.
- Code en anglais, commentaires et commits en français ; aucune mention d'assistant.
- Version `0.1.0-alpha.197` + entrée CHANGELOG dans le commit final ; `git add` ciblé.
- Aucun objet GPU créé par image pendant la modale (hors redimensionnement).

## Review Focus

- Fenêtre plus étroite que 36 cellules : la boîte se borne au viewport − 2 cellules et tronque le message avec « … ».
- Opacité < 1 : le flou garde l'alpha de la scène, le voile relève l'alpha vers 1.
- Redimensionnement pendant la modale : `ensure_size` recrée les textures, la boîte se recentre.
- Clic ailleurs que sur un bouton, molette, bouton droit : rien ne passe au shell ni aux onglets.
- Croix de la barre de titre pendant une confirmation : avalée (pas de seconde demande).

---

### Task 1 : `Blur` (rustty-render)

**Files:** Create `crates/rustty-render/src/pipeline/blur.rs`, `crates/rustty-render/src/shaders/blur.wgsl` ; Modify `pipeline/mod.rs`, `lib.rs` ; Test `crates/rustty-render/tests/offscreen.rs`.

**Produces:** `pub struct Blur` ; `Blur::new(ctx: &GpuContext, format: wgpu::TextureFormat) -> Self` ; `fn ensure_size(&mut self, ctx, width: u32, height: u32) -> bool` (vrai si recréé) ; `fn scene_view(&self) -> &wgpu::TextureView` ; `fn composite(&self, ctx, target: &wgpu::TextureView, veil: f32)` ; `pub const VEIL: f32 = 0.45`.

- [ ] Test `blur_softens_edges_and_the_veil_darkens` : scène 64×64 noire avec un carré blanc 24×24 centré (rendu par `renderer.render` d'un `Frame` dont le chrome porte un `ChromeQuad`), `composite(veil 0)` : centre (32,32) > 200 sur R ; pixel (18,32) (2 px hors du carré) entre 8 et 240 ; `composite(veil 0.5)` : centre entre 90 et 150. Le second `ensure_size` à la même taille rend `false`.
- [ ] Échec attendu : `Blur` inexistant. Implémenter : pipeline sans vertex buffer (triangle plein écran par `vertex_index`), `texture_layout` + `sampler` linéaire de `common.rs`, uniforme `{ texel: vec2, direction: vec2, veil: f32, _pad: vec3 }` ×3 (H, V, composition) écrits dans `ensure_size` ; textures scène `w×h` et A/B `⌈w/4⌉×⌈h/4⌉` (`RENDER_ATTACHMENT | TEXTURE_BINDING`, `format`) ; cible sans mélange (`blend: None`). 9 taps, poids `[0.2042, 0.1802, 0.1238, 0.0663, 0.0276]`. Composition : `rgb × (1 − veil)`, `a = a + veil × (1 − a)`.
- [ ] Test vert, `cargo test -p rustty-render --test offscreen`.
- [ ] Commit « modale : étage de flou GPU ».

### Task 2 : chrome de la boîte (rustty-render)

**Files:** Create `crates/rustty-render/src/chrome/dialog.rs`, `dialog_tests.rs` ; Modify `chrome/mod.rs`, `lib.rs` ; golden `tests/golden/confirm_dialog.png`.

**Produces:** `pub enum DialogButton { Confirm, Cancel }` ; `pub struct DialogSpec<'a> { message: &'a str, hint: &'a str, confirm_label: &'a str, cancel_label: &'a str, hover: Option<DialogButton> }` ; `pub struct DialogLayout { rect, message, hint, cancel, confirm: PixelRect }` avec `fn hit(&self, x: u32, y: u32) -> Option<DialogButton>` ; `pub fn layout_dialog(spec: &DialogSpec, viewport: (u32, u32), metrics: CellMetrics) -> DialogLayout` ; `pub fn dialog_chrome(spec: &DialogSpec, layout: &DialogLayout, palette: &Palette, metrics: CellMetrics) -> Chrome`.

- [ ] Tests unitaires : boîte centrée (rect.x == (vw − w)/2) ; largeur bornée à 36 cellules minimum, 72 maximum, et viewport − 2 cellules sur une fenêtre de 30 cellules ; boutons alignés à droite, Annuler à gauche de Fermer, séparés d'une cellule ; `hit` distingue les deux boutons, l'intérieur et l'extérieur ; chrome : première forme = panneau (radius 8, bordure 1 px `ansi[8]`, fond `background`), bouton confirm `ansi[1]` éclairci de 0,15 au survol, texte du message `foreground`, message tronqué « … » quand trop long.
- [ ] Golden `confirm_dialog_matches_golden` : viewport 60×12 cellules, fond `background`, spec « Fermer cet onglet ? Des programmes y tournent encore. » / hint / « Fermer » / « Annuler », hover `Confirm`.
- [ ] Implémenter ; tests verts ; commit « modale : chrome de la boîte ».

### Task 3 : modèle (rustty)

**Files:** Modify `crates/rustty/src/model.rs`, `model/close.rs`, `banner.rs`, `model_tests.rs`.

**Produces:** `pub struct ConfirmPrompt { pub message: String, pub hint: &'static str, pub confirm_label: &'static str }` ; `Model::confirm_prompt(&self) -> Option<ConfirmPrompt>` ; `Model::banner()` ne renvoie plus que `notice` ; `BannerKind::Confirm` et `Banner::confirm` supprimés.

- [ ] Tests : `confirm_prompt_names_what_closes` (quatre variantes du tableau de la spec, `None` sans demande) ; `a_pending_close_no_longer_shows_a_banner` ; adapter `model_tests.rs:248` et `:466` (la notice redevient visible pendant une confirmation ? Non : `banner()` renvoie la notice, la modale la recouvre) ; `banner.rs` test de couleur sans `Confirm`.
- [ ] Implémenter ; commit « modale : le modèle décrit la demande ».

### Task 4 : passes et flou dans la fenêtre (rustty)

**Files:** Modify `crates/rustty/src/render_frame.rs` (`Pass::Modal`, `pass_order`), `render.rs` (`present`, `modal_chrome`), `window_state.rs` (`blur: Blur`, création avec `surface.view_format()`), Create `crates/rustty/src/confirm_dialog.rs` (glue : `DialogSpec` depuis `ConfirmPrompt`, `dialog_hover: Option<DialogButton>` dans `OsWindow`, `fn dialog_layout(&self) -> Option<DialogLayout>`).

- [ ] Tests : `pass_order` finit par `Modal` après `Menu` ; `render_frame::pass_target(pass, modal: bool) -> Target { Scene | Surface }` : sans modale tout va à `Surface` ; avec modale `Base/Size/Overlay` → `Scene`, `Menu/Modal` → `Surface`.
- [ ] Implémenter : `present` calcule `modal = self.model.pending_close.is_some()`, `blur.ensure_size`, choisit la vue par `pass_target`, appelle `blur.composite(&surface_view, VEIL)` avant la première passe `Surface` ; `Pass::Modal` dessine `dialog_chrome` par `render_onto`.
- [ ] Commit « modale : passes floutées et boîte dessinée ».

### Task 5 : souris (rustty)

**Files:** Modify `crates/rustty/src/input.rs` (`on_press`, `on_cursor_moved`), `wheel_input.rs` (`on_wheel`), `confirm_dialog.rs` (`fn dialog_press(&mut self, button, x, y) -> Option<Vec<Effect>>`, `fn dialog_hover_moved(&mut self, x, y) -> Option<Vec<Effect>>`), tests dans `confirm_dialog_tests.rs` sur la logique pure (`press_outcome(hit: Option<DialogButton>, button: MouseButton) -> DialogPress { Confirm, Cancel, Swallow }`).

- [ ] Tests : clic gauche sur Confirm → `Confirm`, sur Cancel → `Cancel`, ailleurs ou bouton droit → `Swallow` ; survol change → `Some(vec![Redraw])`, inchangé → `Some(vec![])`, sans modale → `None`.
- [ ] Implémenter : en tête de `on_press` (avant `edge_press`), de `on_cursor_moved` (avant `drag_moved`) et de `on_wheel`.
- [ ] Commit « modale : la souris confirme ou annule, rien d'autre ne passe ».

### Task 6 : documentation et version

**Files:** `README.md` (lignes 95–96 et 118–121 : « la modale floutée »), `docs/e2e.md` (lignes 20, 77, 112 ; nouvelle ligne : redimensionner pendant la modale, clic hors boîte sans effet, croix de la barre avalée), `CHANGELOG.md` (`## 0.1.0-alpha.197 — 2026-12-03 · « Modale de confirmation floutée »`), `Cargo.toml` (`0.1.0-alpha.197`), `cargo update -w -q`.

- [ ] fmt, clippy, tests ; commit « rustty 0.1.0-alpha.197 : modale de confirmation floutée » (ou squash des commits précédents en un seul : un commit = une version).
