//! Glisser une barre de split à la souris, et la forme du curseur qui
//! l'annonce (↔ entre deux panneaux côte à côte, ↕ entre deux empilés).

use rustty_layout::{Axis, SplitId};
use rustty_render::PixelRect;
use winit::window::CursorIcon;

use crate::geometry::{self, GRAB_WIDTH};
use crate::model::Effect;
use crate::window_edges::resize_cursor;
use crate::window_state::OsWindow;

impl OsWindow {
    /// Appui gauche : commence un glisser si une barre est sous la souris.
    pub(crate) fn start_divider_drag(&mut self, x: f64, y: f64) -> bool {
        self.divider_drag = geometry::divider_at(&self.dividers, x, y, GRAB_WIDTH);
        self.divider_drag.is_some()
    }

    /// Mouvement : déplace la barre saisie ; `None` si aucun glisser en cours.
    pub(crate) fn drag_divider_to(&mut self, x: f64, y: f64) -> Option<Vec<Effect>> {
        let id = self.divider_drag?;
        let gap = geometry::split_gap(&self.config.splits);
        let content = self.content;
        let (px, py) = (x.max(0.0) as u32, y.max(0.0) as u32);
        let moved = !self.model.workspace.is_empty()
            && self
                .model
                .workspace
                .active_tab_mut()
                .layout
                .drag_divider(id, content, gap, px, py);
        Some(if moved {
            vec![Effect::Relayout]
        } else {
            Vec::new()
        })
    }

    /// Relâchement : vrai si un glisser vient de se terminer.
    pub(crate) fn end_divider_drag(&mut self) -> bool {
        self.divider_drag.take().is_some()
    }

    /// Met à jour la forme du curseur selon ce qu'il survole.
    pub(crate) fn update_cursor_icon(&mut self, x: f64, y: f64) {
        if let Some(icon) = self.edge_cursor(x, y) {
            self.set_cursor_icon(icon);
            return;
        }
        let over = self
            .divider_drag
            .or_else(|| geometry::divider_at(&self.dividers, x, y, GRAB_WIDTH));
        let axis = over.and_then(|id| {
            (!self.model.workspace.is_empty())
                .then(|| self.model.workspace.active_tab().layout.split_axis(id))
                .flatten()
        });
        let grabbing = self.drag.as_ref().is_some_and(crate::drag::Drag::is_active);
        let icon = match axis {
            _ if grabbing => CursorIcon::Grabbing,
            _ if self.link_armed() => CursorIcon::Pointer,
            Some(Axis::Vertical) => CursorIcon::ColResize,
            Some(Axis::Horizontal) => CursorIcon::RowResize,
            None if geometry::pane_at(&self.pane_rects, x, y).is_some() => CursorIcon::Text,
            None => CursorIcon::Default,
        };
        self.set_cursor_icon(icon);
    }

    pub(crate) fn set_cursor_icon(&mut self, icon: CursorIcon) {
        if icon != self.cursor_icon {
            self.cursor_icon = icon;
            self.window.set_cursor(icon);
        }
    }

    /// Le curseur de redimensionnement si la souris est dans la marge d'une
    /// fenêtre sans décorations système.
    fn edge_cursor(&self, x: f64, y: f64) -> Option<CursorIcon> {
        self.edge_direction(x, y).map(resize_cursor)
    }
}

/// Le glisser en cours, s'il désigne encore une barre existante.
pub fn drag_still_valid(
    drag: Option<SplitId>,
    dividers: &[(SplitId, PixelRect)],
) -> Option<SplitId> {
    drag.filter(|id| dividers.iter().any(|(d, _)| d == id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_is_cancelled_when_its_split_disappears() {
        let bars = [(SplitId(2), PixelRect::new(400, 0, 2, 600))];
        assert_eq!(drag_still_valid(Some(SplitId(2)), &bars), Some(SplitId(2)));
        assert_eq!(drag_still_valid(Some(SplitId(3)), &bars), None);
        assert_eq!(drag_still_valid(Some(SplitId(2)), &[]), None);
        assert_eq!(drag_still_valid(None, &bars), None);
    }
}
