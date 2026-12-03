//! Fermeture (avec confirmation) et renommage des onglets du modèle.

use super::{CloseRequest, Effect, Model};
use crate::rename::{Rename, RenameKey, RenameOutcome, RenameTarget};
use crate::tab::{Tab, TermId};

impl Model {
    pub(super) fn terms_of(&self, req: CloseRequest) -> Vec<TermId> {
        match req {
            CloseRequest::Tab(i) => self
                .workspace
                .tabs()
                .get(i)
                .map(|t| t.terms())
                .unwrap_or_default(),
            CloseRequest::OtherTabs(keep) => self
                .workspace
                .tabs()
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != keep)
                .flat_map(|(_, t)| t.terms())
                .collect(),
            CloseRequest::Term(t) => vec![t],
            CloseRequest::Window => self.workspace.tabs().iter().flat_map(Tab::terms).collect(),
        }
    }

    pub fn request_close_window(
        &mut self,
        confirm_close: bool,
        running: &dyn Fn(TermId) -> bool,
    ) -> Vec<Effect> {
        let needs = confirm_close
            && self
                .terms_of(CloseRequest::Window)
                .iter()
                .any(|t| running(*t));
        self.request_close(CloseRequest::Window, needs)
    }

    pub fn request_close(&mut self, req: CloseRequest, needs_confirm: bool) -> Vec<Effect> {
        if needs_confirm {
            // La confirmation prend le clavier : une saisie de nom en cours
            // (alt+F4 pendant un renommage) est abandonnée.
            let mut effects = self.cancel_rename();
            self.pending_close = Some(req);
            effects.push(Effect::Redraw);
            return effects;
        }
        self.execute_close(req)
    }

    /// Ouvre l'édition du nom de l'onglet `tab`, pré-remplie avec son nom actuel.
    pub fn start_rename(&mut self, tab: usize) -> Vec<Effect> {
        if self.pending_close.is_some() {
            return Vec::new();
        }
        let Some(t) = self.workspace.tabs().get(tab) else {
            return Vec::new();
        };
        let current = t.custom_title.clone().unwrap_or_default();
        self.renaming = Some(Rename::new(RenameTarget::Tab(tab), &current));
        vec![Effect::Redraw]
    }

    /// Ouvre l'édition du nom du panneau `term`, pré-remplie avec son nom actuel.
    pub fn start_pane_rename(&mut self, term: TermId) -> Vec<Effect> {
        if self.pending_close.is_some() {
            return Vec::new();
        }
        if !self
            .workspace
            .tabs()
            .iter()
            .any(|t| t.window_of(term).is_some())
        {
            return Vec::new();
        }
        let current = self.workspace.pane_name(term).unwrap_or_default();
        self.renaming = Some(Rename::new(RenameTarget::Pane(term), current));
        vec![Effect::Redraw]
    }

    /// Ouvre l'édition du nom de la fenêtre, pré-remplie avec le nom actuel.
    /// Mise en page plutôt que redessin : c'est elle qui pousse le titre
    /// (tampon et curseur) à la fenêtre du système.
    pub fn start_window_rename(&mut self) -> Vec<Effect> {
        // La confirmation de fermeture garde le clavier (Entrée, Échap).
        if self.pending_close.is_some() {
            return Vec::new();
        }
        let current = self.window_name.clone().unwrap_or_default();
        self.renaming = Some(Rename::new(RenameTarget::Window, &current));
        vec![Effect::Relayout]
    }

    pub fn rename_key(&mut self, key: RenameKey) -> Vec<Effect> {
        let Some(rename) = self.renaming.as_mut() else {
            return Vec::new();
        };
        match rename.apply(key) {
            // La largeur de l'onglet suit le nom tapé : mise en page complète.
            RenameOutcome::Editing => vec![Effect::Relayout],
            RenameOutcome::Commit(title) => {
                let target = rename.target;
                self.renaming = None;
                match target {
                    RenameTarget::Tab(tab) => self.workspace.rename(tab, title),
                    RenameTarget::Pane(term) => self.workspace.rename_pane(term, title),
                    RenameTarget::Window => self.window_name = title,
                }
                vec![Effect::Relayout]
            }
            RenameOutcome::Cancel => {
                // La fenêtre doit reprendre son titre système : mise en page.
                let window = rename.target == RenameTarget::Window;
                self.renaming = None;
                vec![if window {
                    Effect::Relayout
                } else {
                    Effect::Redraw
                }]
            }
        }
    }

    /// Les panneaux qui identifient la cible d'une demande en attente : ceux
    /// de l'onglet visé (ou gardé), le panneau lui-même, aucun pour la fenêtre.
    fn pending_anchor(&self) -> Vec<TermId> {
        match self.pending_close {
            Some(CloseRequest::OtherTabs(keep)) => self.terms_of(CloseRequest::Tab(keep)),
            Some(req) => self.terms_of(req),
            None => Vec::new(),
        }
    }

    /// Après une fermeture survenue pendant la confirmation, la demande en
    /// attente suit sa cible (les index d'onglet ont pu bouger) ou tombe si
    /// cette cible n'existe plus.
    fn revalidate_pending(&mut self, anchor: &[TermId]) {
        let tab = anchor.iter().find_map(|t| self.workspace.tab_of(*t));
        self.pending_close = match self.pending_close {
            Some(CloseRequest::Tab(_)) => tab.map(CloseRequest::Tab),
            Some(CloseRequest::OtherTabs(_)) => tab.map(CloseRequest::OtherTabs),
            Some(CloseRequest::Term(t)) => tab.map(|_| CloseRequest::Term(t)),
            other => other,
        };
    }

    pub(super) fn execute_close(&mut self, req: CloseRequest) -> Vec<Effect> {
        // Les index d'onglet bougent : une édition en cours n'a plus de cible sûre.
        self.renaming = None;
        let anchor = self.pending_anchor();
        let killed = match req {
            CloseRequest::Tab(i) => self.workspace.close_tab(i),
            CloseRequest::OtherTabs(keep) => self.workspace.close_other_tabs(keep),
            CloseRequest::Term(t) => self
                .workspace
                .close_term(t)
                .then_some(t)
                .into_iter()
                .collect(),
            CloseRequest::Window => {
                let mut all = Vec::new();
                while !self.workspace.is_empty() {
                    all.extend(self.workspace.close_tab(0));
                }
                all
            }
        };
        let mut effects: Vec<Effect> = killed.iter().map(|t| Effect::CloseTerm(*t)).collect();
        for t in &killed {
            self.dead.remove(t);
        }
        self.revalidate_pending(&anchor);
        effects.push(if self.workspace.is_empty() {
            Effect::Exit
        } else {
            Effect::Relayout
        });
        effects
    }

    pub fn confirm_pending(&mut self) -> Vec<Effect> {
        match self.pending_close.take() {
            Some(req) => self.execute_close(req),
            None => Vec::new(),
        }
    }

    pub fn cancel_pending(&mut self) -> Vec<Effect> {
        match self.pending_close.take() {
            Some(_) => vec![Effect::Redraw],
            None => Vec::new(),
        }
    }
}
