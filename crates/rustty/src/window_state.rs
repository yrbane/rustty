//! La fenêtre système et tout ce qu'elle porte : surface, renderer,
//! terminaux, modèle. Les réactions aux entrées sont dans `input.rs`, les
//! effets dans `effects.rs` ; ici, création, mise en page et rendu.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Context as _;
use rustty_config::{Config, DecorationsTheme, Mods, TitleButton};
use rustty_layout::{Rect, SplitId, WindowId};
use rustty_pty::Shell;
use rustty_render::{
    Blur, CellMetrics, DialogButton, GpuContext, HoverTarget, Palette, PixelRect, TabBarLayout,
    TabBarStyle, TitleBarLayout, TitleBarStyle,
};
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::{CursorIcon, Icon, Theme, Window, WindowAttributes};

use crate::banner::Banner;
use crate::context_menu::ContextMenu;
use crate::drag::Drag;
use crate::events::Waker;
use crate::gpu_surface::{self, Surface};
use crate::link_input::LinkHover;
use crate::links;
use crate::model::Model;
use crate::mouse::{DoubleClick, MotionFilter, MouseButton, Selection, WheelAccumulator};
use crate::pane_fonts::{PaneFonts, SizeKey};
use crate::pane_header::{HeaderHit, PaneHeader};
use crate::rename::RenameTarget;
use crate::renderers::{RendererSpec, Renderers};
use crate::spell::SpellState;
use crate::tab::TermId;
use crate::term_window::{Launch, TermWindow};
use crate::title;
use crate::title_input::TitleDrag;

/// Icône de fenêtre (X11, Windows) ; Wayland passe par le `.desktop`.
const ICON_PNG: &[u8] = include_bytes!("../../../assets/icons/rustty-256.png");
/// Identifiant d'application : `app_id` Wayland et `WM_CLASS` X11.
const APP_ID: &str = "rustty";
const DEFAULT_SIZE: LogicalSize<f64> = LogicalSize::new(960.0, 600.0);
/// Alpha de la surbrillance de sélection posée par-dessus le texte.
pub(crate) const SELECTION_ALPHA: f32 = 0.4;

pub struct OsWindow {
    pub window: Arc<Window>,
    pub ctx: GpuContext,
    pub surface: Surface,
    pub renderers: Renderers,
    /// Flou du fond sous la modale de confirmation.
    pub blur: Blur,
    /// Bouton de la modale sous la souris.
    pub dialog_hover: Option<DialogButton>,
    /// La modale était ouverte à la dernière synchronisation (`sync_modal`).
    pub modal_shown: bool,
    /// Taille de police de chaque panneau (zoom par panneau).
    pub pane_fonts: PaneFonts,
    pub palette: Palette,
    pub tab_style: TabBarStyle,
    /// Barre de titre maison, en pixels physiques.
    pub title_style: TitleBarStyle,
    pub config: Config,
    pub config_path: Option<PathBuf>,
    pub model: Model,
    pub terms: HashMap<TermId, TermWindow>,
    pub titles: HashMap<TermId, String>,
    pub modifiers: Mods,
    pub cursor: (f64, f64),
    /// Faux tant que la souris n'est pas entrée (ou après sa sortie).
    pub cursor_inside: bool,
    pub selection: Option<(TermId, Selection)>,
    pub dragging: bool,
    pub held: Option<(TermId, MouseButton)>,
    /// Dernière cellule rapportée en mouvement (une fois par cellule).
    pub motion: MotionFilter,
    pub tab_clicks: DoubleClick,
    pub header_clicks: DoubleClick,
    /// Double clic sur le titre de la barre maison (renommage de la fenêtre).
    pub title_clicks: DoubleClick,
    pub wheel: WheelAccumulator,
    pub press_target: HoverTarget,
    pub tab_bar: Option<TabBarLayout>,
    /// Barre de titre maison disposée ; `None` si désactivée.
    pub title_bar: Option<TitleBarLayout>,
    /// Bouton de la barre de titre sous la souris.
    pub title_hover: Option<TitleButton>,
    /// Bouton de la barre de titre enfoncé, déclenché au relâchement dessus.
    pub title_press: Option<TitleButton>,
    /// Clic ou déplacement de fenêtre depuis la zone de titre.
    pub title_drag: TitleDrag,
    /// Fenêtre agrandie (icône restaurer).
    pub maximized: bool,
    /// Rectangles du contenu des panneaux (bandeau retiré).
    pub pane_rects: Vec<(WindowId, PixelRect)>,
    pub headers: Vec<PaneHeader>,
    pub header_hover: Option<HeaderHit>,
    pub dividers: Vec<(SplitId, PixelRect)>,
    /// Zone des panneaux (sous ou sur la barre d'onglets).
    pub content: Rect,
    /// Barre de split en cours de glisser.
    pub divider_drag: Option<SplitId>,
    /// Panneau ou onglet en cours de glisser-déposer.
    pub drag: Option<Drag>,
    pub cursor_icon: CursorIcon,
    /// Menu du clic droit ouvert.
    pub menu: Option<ContextMenu>,
    /// Survol d'un mot souligné et infobulle de correction.
    pub spell: SpellState,
    /// Hyperlien sous la souris.
    pub link_hover: Option<LinkHover>,
    /// Un relayout est dû : il est fait une fois, au prochain rendu, quel
    /// que soit le nombre d'événements (glisser de barre) qui l'ont demandé.
    pub layout_dirty: bool,
    /// Appui en cours sur un hyperlien.
    pub link_click: links::LinkClick,
    pub focused: bool,
    pub clipboard: Option<arboard::Clipboard>,
    pub shell: Shell,
    pub waker: Waker,
}

/// La fenêtre système : titre, taille, transparence, thème, décorations, icône.
fn create_window(event_loop: &ActiveEventLoop, config: &Config) -> anyhow::Result<Arc<Window>> {
    let attrs = Window::default_attributes()
        .with_title(title::window_title(None, "", crate::VERSION))
        .with_inner_size(DEFAULT_SIZE)
        .with_transparent(true)
        .with_theme(winit_theme(config.window.decorations_theme))
        .with_decorations(crate::title_bar::decorations_wanted(&config.titlebar))
        .with_window_icon(load_icon());
    let attrs = with_app_id(attrs);
    Ok(Arc::new(
        event_loop
            .create_window(attrs)
            .context("création de la fenêtre")?,
    ))
}

/// Le renderer de la taille de police configurée.
fn build_renderers(
    ctx: &GpuContext,
    surface: &Surface,
    config: &Config,
    window: &Window,
    palette: &Palette,
) -> Renderers {
    Renderers::new(
        &RendererSpec {
            ctx,
            format: surface.view_format(),
            family: &config.font.family,
            scale_factor: window.scale_factor(),
            palette,
            padding: config.window.padding,
        },
        config.font.size,
    )
}

impl OsWindow {
    pub fn open(
        event_loop: &ActiveEventLoop,
        config: Config,
        hold: bool,
        config_error: Option<String>,
        config_path: Option<PathBuf>,
        waker: Waker,
    ) -> anyhow::Result<Self> {
        let window = create_window(event_loop, &config)?;
        let (ctx, raw_surface) = gpu_surface::init_gpu(Arc::clone(&window))?;
        let size = window.inner_size();
        let surface = Surface::new(raw_surface, &ctx, size.width, size.height)?;
        let palette = Palette::from_config(&config.colors, config.font.bold_is_bright)
            .with_opacity(config.window.opacity);
        let renderers = build_renderers(&ctx, &surface, &config, &window, &palette);
        let blur = Blur::new(&ctx, surface.view_format());
        let pane_fonts = PaneFonts::new(config.font.size);
        let tab_style = TabBarStyle::from_config(&palette, &config.tabs);
        let title_style = TitleBarStyle::from_config(&config.titlebar, window.scale_factor());
        let maximized = window.is_maximized();
        let (mut model, first) = Model::new(config.window.opacity, hold);
        if let Some(e) = config_error {
            model.set_notice(Some(Banner::error(format!("configuration : {e}"))));
        }
        let clipboard = arboard::Clipboard::new()
            .map_err(|e| tracing::warn!("presse-papiers indisponible : {e}"))
            .ok();
        let mut this = Self {
            window,
            ctx,
            surface,
            renderers,
            blur,
            dialog_hover: None,
            modal_shown: false,
            pane_fonts,
            palette,
            tab_style,
            title_style,
            config,
            config_path,
            model,
            terms: HashMap::new(),
            titles: HashMap::new(),
            modifiers: Mods::empty(),
            cursor: (0.0, 0.0),
            cursor_inside: false,
            selection: None,
            dragging: false,
            held: None,
            motion: MotionFilter::default(),
            tab_clicks: DoubleClick::default(),
            header_clicks: DoubleClick::default(),
            title_clicks: DoubleClick::default(),
            wheel: WheelAccumulator::default(),
            press_target: HoverTarget::None,
            tab_bar: None,
            title_bar: None,
            title_hover: None,
            title_press: None,
            title_drag: TitleDrag::Idle,
            maximized,
            pane_rects: Vec::new(),
            headers: Vec::new(),
            header_hover: None,
            dividers: Vec::new(),
            content: Rect::new(0, 0, 0, 0),
            divider_drag: None,
            drag: None,
            cursor_icon: CursorIcon::Default,
            menu: None,
            spell: SpellState::default(),
            link_hover: None,
            layout_dirty: false,
            link_click: links::LinkClick::default(),
            focused: true,
            clipboard,
            shell: default_shell(),
            waker,
        };
        this.spawn_term(first, None)?;
        this.relayout();
        Ok(this)
    }

    /// Métriques de la taille configurée : barre d'onglets, bandeaux.
    pub fn metrics(&self) -> CellMetrics {
        self.renderers.metrics(self.renderers.base_key())
    }

    /// Métriques du panneau de `term`, zoom compris.
    pub fn metrics_of(&self, term: TermId) -> CellMetrics {
        self.renderers
            .metrics(SizeKey::of(self.pane_fonts.size_of(term)))
    }

    fn renderer_spec(&self) -> RendererSpec<'_> {
        RendererSpec {
            ctx: &self.ctx,
            format: self.surface.view_format(),
            family: &self.config.font.family,
            scale_factor: self.window.scale_factor(),
            palette: &self.palette,
            padding: self.config.window.padding,
        }
    }

    /// Lance `id` dans le dossier courant de `cwd_of` quand il se lit.
    pub fn spawn_term(&mut self, id: TermId, cwd_of: Option<TermId>) -> anyhow::Result<()> {
        let cwd = cwd_of
            .and_then(|t| self.terms.get(&t))
            .and_then(TermWindow::cwd);
        let launch = Launch {
            shell: &self.shell,
            cwd: cwd.as_deref(),
        };
        let tw = TermWindow::spawn(
            id,
            launch,
            80,
            24,
            (0, 0),
            self.config.window.scrollback_lines,
            Arc::clone(&self.waker),
        )
        .with_context(|| format!("lancement de {}", self.shell.program))?;
        self.terms.insert(id, tw);
        Ok(())
    }

    /// Titres des onglets selon le gabarit, à partir du terminal focalisé de chacun.
    pub fn tab_titles(&self) -> Vec<String> {
        let template = &self.config.tabs.title_template;
        self.model
            .workspace
            .tabs()
            .iter()
            .enumerate()
            .map(|(i, tab)| {
                let raw = tab.focused_term().map_or("", |t| self.pane_title(t));
                let editing = self
                    .model
                    .renaming
                    .as_ref()
                    .filter(|r| r.target == RenameTarget::Tab(i))
                    .map(|r| r.buffer.as_str());
                title::display_title(template, i, raw, tab.custom_title.as_deref(), editing)
            })
            .collect()
    }

    pub fn update_title(&self) {
        self.window.set_title(&self.window_title_text());
    }

    /// Applique une configuration rechargée : palette, police, onglets, opacité, raccourcis.
    pub fn apply_config(&mut self, new: Config) {
        if new.font.size != self.config.font.size {
            // La taille configurée change : les zooms repartent de la nouvelle base.
            self.pane_fonts.rebase(new.font.size);
        }
        let font_changed = new.font.family != self.config.font.family
            || new.font.size != self.config.font.size
            || new.window.padding != self.config.window.padding;
        self.palette = Palette::from_config(&new.colors, new.font.bold_is_bright)
            .with_opacity(new.window.opacity);
        self.tab_style = TabBarStyle::from_config(&self.palette, &new.tabs);
        self.model.opacity = new.window.opacity;
        if new.window.decorations_theme != self.config.window.decorations_theme {
            self.window
                .set_theme(winit_theme(new.window.decorations_theme));
        }
        let decorations =
            crate::title_bar::decorations_change(&self.config.titlebar, &new.titlebar);
        self.config = new;
        self.rebuild_title_style();
        if let Some(wanted) = decorations {
            self.window.set_decorations(wanted);
        }
        if font_changed {
            self.rebuild_fonts();
        } else {
            self.renderers.set_palette(&self.palette);
        }
        self.relayout();
        self.window.request_redraw();
    }

    /// Renderers refaits avec la police courante (changement de police, de
    /// marge ou d'échelle d'écran) ; les tailles zoomées reviennent au relayout.
    pub fn rebuild_fonts(&mut self) {
        let base = self.pane_fonts.base();
        let spec = self.renderer_spec();
        let fresh = Renderers::new(&spec, base);
        self.renderers = fresh;
    }
}

/// Thème winit des décorations côté client. `None` laisse winit suivre la
/// préférence du bureau ; une valeur explicite n'interroge jamais le bureau et
/// ne concerne que cette fenêtre.
fn winit_theme(theme: DecorationsTheme) -> Option<Theme> {
    match theme {
        DecorationsTheme::System => None,
        DecorationsTheme::Light => Some(Theme::Light),
        DecorationsTheme::Dark => Some(Theme::Dark),
    }
}

fn load_icon() -> Option<Icon> {
    let image = image::load_from_memory(ICON_PNG)
        .map_err(|e| tracing::warn!("icône : {e}"))
        .ok()?
        .to_rgba8();
    let (w, h) = image.dimensions();
    Icon::from_rgba(image.into_raw(), w, h)
        .map_err(|e| tracing::warn!("icône : {e}"))
        .ok()
}

/// Le shell de l'utilisateur. Lancé depuis le bundle macOS, rustty n'hérite
/// que de l'environnement minimal du Finder : un shell de connexion relit le
/// profil (`PATH` de Homebrew, de Cargo…), comme dans les autres terminaux.
fn default_shell() -> Shell {
    let shell = Shell::default_for_platform();
    if crate::macos_app::launched_from_bundle() {
        shell.login()
    } else {
        shell
    }
}

/// Annonce `rustty` comme identifiant d'application, pour que le bureau
/// associe la fenêtre au lanceur et à son icône.
#[cfg(target_os = "linux")]
fn with_app_id(attrs: WindowAttributes) -> WindowAttributes {
    use winit::platform::wayland::WindowAttributesExtWayland;
    use winit::platform::x11::WindowAttributesExtX11;
    let attrs = WindowAttributesExtWayland::with_name(attrs, APP_ID, APP_ID);
    WindowAttributesExtX11::with_name(attrs, APP_ID, APP_ID)
}

#[cfg(not(target_os = "linux"))]
fn with_app_id(attrs: WindowAttributes) -> WindowAttributes {
    let _ = APP_ID;
    attrs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decorations_theme_maps_to_winit_theme() {
        assert_eq!(winit_theme(DecorationsTheme::Dark), Some(Theme::Dark));
        assert_eq!(winit_theme(DecorationsTheme::Light), Some(Theme::Light));
        assert_eq!(winit_theme(DecorationsTheme::System), None);
    }
}
