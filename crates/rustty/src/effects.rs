//! Exécution des effets décidés par le modèle : terminaux à lancer ou
//! tuer, défilement, presse-papiers, rechargement, mise en page, sortie.

use winit::event_loop::ActiveEventLoop;

use rustty_config::Config;

use crate::banner::Banner;
use crate::config_watch::{self, ReloadOutcome};
use crate::config_write;
use crate::events::UserEvent;
use crate::external;
use crate::keyboard::paste_bytes;
use crate::model::Effect;
use crate::pane_fonts::zoom_target;
use crate::tab::TermId;
use crate::term_window::TermWindow;
use crate::window_state::OsWindow;

impl OsWindow {
    pub fn run_effects(&mut self, effects: Vec<Effect>, event_loop: &ActiveEventLoop) {
        self.apply_effects(effects, event_loop);
        // L'ouverture ou la fermeture de la modale a ses propres suites
        // (glisser annulé, redessin) ; une fois synchronisée, rien ne suit.
        let follow_up = self.sync_modal();
        if !follow_up.is_empty() {
            self.apply_effects(follow_up, event_loop);
        }
    }

    fn apply_effects(&mut self, effects: Vec<Effect>, event_loop: &ActiveEventLoop) {
        for effect in effects {
            match effect {
                Effect::SpawnTerm { term, cwd_of } => {
                    if let Err(e) = self.spawn_term(term, cwd_of) {
                        tracing::error!("{e:#}");
                        self.model.set_notice(Some(Banner::error(format!("{e:#}"))));
                        self.model.workspace.close_term(term);
                    }
                }
                Effect::CloseTerm(id) => self.close_term(id),
                Effect::Scroll(id, request) => {
                    if scroll_clears_selection(self.selection.as_ref().map(|(t, _)| *t), id) {
                        self.selection = None;
                    }
                    if let Some(tw) = self.terms.get(&id) {
                        tw.scroll(request);
                    }
                    self.window.request_redraw();
                }
                Effect::Copy => self.copy_selection(),
                Effect::Paste => self.paste(),
                Effect::SetOpacity(opacity) => {
                    // Le contraste minimal du texte dépend de ce qui se voit
                    // à travers la fenêtre.
                    self.palette.opacity = opacity;
                    self.renderers.set_palette(&self.palette);
                    self.window.request_redraw();
                }
                Effect::Redraw => self.window.request_redraw(),
                Effect::FontSize(change) => {
                    // Seul le panneau survolé (sinon le focalisé) change de taille.
                    let (x, y) = self.cursor;
                    let hovered = self.pane_under(x, y).map(|(term, _)| term);
                    if let Some(term) = zoom_target(
                        hovered,
                        self.cursor_inside,
                        self.model.workspace.focused_term(),
                    ) && self.pane_fonts.apply(term, change)
                    {
                        self.relayout();
                    }
                    self.window.request_redraw();
                }
                Effect::ReloadConfig => self.reload_config(),
                Effect::Relayout => {
                    self.layout_dirty = true;
                    self.window.request_redraw();
                }
                Effect::Minimize => self.window.set_minimized(true),
                Effect::ToggleMaximize => {
                    // `maximized` est relu au `Resized` qui suit : un bureau
                    // qui refuse ne laisse pas l'icône « restaurer ».
                    self.window.set_maximized(!self.window.is_maximized());
                    self.window.request_redraw();
                }
                Effect::OpenConfig => self.open_config(),
                Effect::OpenCwd => self.open_cwd(),
                Effect::OpenLink(uri) => self.open_link(&uri),
                Effect::PickTitleBarColor => {
                    let effects = self.open_title_bar_palette();
                    self.run_effects(effects, event_loop);
                }
                Effect::SaveTitleBarColor(slot) => self.save_titlebar_color(slot),
                Effect::Exit => event_loop.exit(),
            }
        }
    }

    fn close_term(&mut self, id: TermId) {
        // Le Drop du Pty tue et moissonne le shell dans un thread détaché.
        self.terms.remove(&id);
        self.titles.remove(&id);
        self.pane_fonts.forget(id);
        if self.menu.as_ref().is_some_and(|m| m.dropped_by_exit_of(id)) {
            self.menu = None;
        }
        if self.spell.popup.as_ref().is_some_and(|p| p.term == id) {
            self.leave_spell_word();
        }
        if self.selection.as_ref().is_some_and(|(t, _)| *t == id) {
            self.selection = None;
        }
    }

    fn copy_selection(&mut self) {
        let Some((term, sel)) = &self.selection else {
            return;
        };
        let Some(tw) = self.terms.get(term) else {
            return;
        };
        let text = sel.text(&tw.snapshot());
        if text.is_empty() {
            return;
        }
        if let Some(cb) = self.clipboard.as_mut()
            && let Err(e) = cb.set_text(text)
        {
            tracing::warn!("copie : {e}");
        }
    }

    fn paste(&mut self) {
        let Some(term) = self.model.workspace.focused_term() else {
            return;
        };
        let Some(tw) = self.terms.get(&term) else {
            return;
        };
        let Some(cb) = self.clipboard.as_mut() else {
            return;
        };
        match cb.get_text() {
            Ok(text) => {
                tw.write(paste_bytes(&text, tw.modes().bracketed_paste));
                tw.scroll(crate::model::ScrollRequest::ToBottom);
                self.window.request_redraw();
            }
            Err(e) => tracing::debug!("collage : {e}"),
        }
    }

    /// Le shell de `id` s'est-il terminé ? Si oui, le modèle décide de la suite.
    pub fn check_exit(&mut self, id: TermId) -> Vec<Effect> {
        let Some(tw) = self.terms.get_mut(&id) else {
            return Vec::new();
        };
        match tw.poll_exit() {
            Some(status) => {
                // Avec --hold le panneau mort reste : le menu ne doit pas le viser.
                if self.menu.as_ref().is_some_and(|m| m.dropped_by_exit_of(id)) {
                    self.menu = None;
                }
                self.model.term_exited(id, status)
            }
            None => Vec::new(),
        }
    }

    pub fn reload_config(&mut self) {
        match config_watch::reload(self.config_path.as_deref()) {
            ReloadOutcome::Applied(c) => {
                self.model.set_notice(None);
                self.apply_config(*c);
            }
            ReloadOutcome::Rejected(e) => {
                self.model
                    .set_notice(Some(Banner::error(format!("configuration : {e}"))));
                self.window.request_redraw();
            }
        }
    }
}

/// Le défilement d'un terminal efface sa sélection : les cellules sélectionnées
/// ne désignent plus les mêmes lignes (effacer coûte moins que décaler).
pub fn scroll_clears_selection(selected: Option<TermId>, scrolled: TermId) -> bool {
    selected == Some(scrolled)
}

impl OsWindow {
    /// Bouton réglages : le fichier de configuration dans l'éditeur, créé
    /// depuis le modèle s'il manquait.
    fn open_config(&mut self) {
        let result = self
            .config_path
            .clone()
            .or_else(Config::default_path)
            .ok_or_else(|| std::io::Error::other("dossier de configuration introuvable"))
            .and_then(|path| {
                external::ensure_config_file(&path)?;
                self.waker.wake(UserEvent::ConfigFileCreated);
                let editors = external::editor_candidates(
                    &self.config.titlebar.editor,
                    env("VISUAL").as_deref(),
                    env("EDITOR").as_deref(),
                );
                external::spawn_first(&editors, path.as_os_str())
            });
        self.report_external("ouvrir la configuration", result);
    }

    /// Bouton dossier : le dossier courant du panneau actif, sinon le dossier
    /// personnel, dans l'explorateur.
    fn open_cwd(&mut self) {
        let cwd = self
            .model
            .workspace
            .focused_term()
            .and_then(|t| self.terms.get(&t))
            .and_then(TermWindow::cwd);
        let home = directories::BaseDirs::new().map(|b| b.home_dir().to_path_buf());
        let result = external::folder_to_open(cwd, home)
            .ok_or_else(|| std::io::Error::other("aucun dossier à ouvrir"))
            .and_then(|dir| {
                let command = external::file_manager_command(&self.config.titlebar.file_manager);
                external::spawn_detached(&command, dir.as_os_str())
            });
        self.report_external("ouvrir le dossier", result);
    }

    /// « Par défaut » du nuancier : la couleur de session va dans
    /// `[titlebar] background` du fichier de configuration, puis la couleur
    /// de session s'efface et la configuration courante prend la couleur
    /// écrite (pas de clignotement avant le rechargement du veilleur).
    fn save_titlebar_color(&mut self, slot: usize) {
        let color = config_write::rgba8_of(self.palette.ansi[slot]);
        let result = self
            .config_path
            .clone()
            .or_else(Config::default_path)
            .ok_or_else(|| std::io::Error::other("dossier de configuration introuvable"))
            .and_then(|path| config_write::save_background(&path, color));
        match result {
            Ok(()) => {
                self.waker.wake(UserEvent::ConfigFileCreated);
                self.model.titlebar_color = None;
                self.config.titlebar.background = color;
                self.rebuild_title_style();
                self.window.request_redraw();
            }
            Err(e) => self.report_external("enregistrer la couleur", Err(e)),
        }
    }

    /// Un hyperlien : l'ouvreur du bureau reçoit l'URI seule, après le
    /// contrôle du schéma (`[links] schemes`).
    fn open_link(&mut self, uri: &str) {
        let result = if self.config.links.scheme_allowed(uri) {
            external::spawn_detached(&external::opener(), std::ffi::OsStr::new(uri))
        } else {
            Err(std::io::Error::other("schéma non autorisé"))
        };
        self.report_external("ouvrir le lien", result);
    }

    fn report_external(&mut self, what: &str, result: std::io::Result<()>) {
        if let Err(e) = result {
            tracing::error!("{what} : {e}");
            self.model
                .set_notice(Some(Banner::error(format!("{what} : {e}"))));
            self.window.request_redraw();
        }
    }
}

/// Une variable d'environnement, `None` si absente.
fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

#[cfg(test)]
mod scroll_tests {
    use super::*;

    #[test]
    fn scrolling_clears_only_that_terms_selection() {
        assert!(scroll_clears_selection(Some(TermId(1)), TermId(1)));
        assert!(!scroll_clears_selection(Some(TermId(1)), TermId(2)));
        assert!(!scroll_clears_selection(None, TermId(1)));
    }
}
