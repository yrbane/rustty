//! La modale de confirmation de fermeture : sa boîte (disposition et chrome
//! fournis par `rustty-render`), et ce que la souris y fait. Tant qu'elle
//! est ouverte, rien d'autre ne reçoit la souris.

use rustty_render::{
    Chrome, DialogButton, DialogLayout, DialogSpec, HoverTarget, dialog_chrome, layout_dialog,
};
use winit::window::CursorIcon;

use crate::model::{ConfirmPrompt, Effect};
use crate::mouse::MouseButton;
use crate::window_state::OsWindow;

/// Libellé du bouton d'abandon, le même pour toutes les demandes.
const CANCEL_LABEL: &str = "Annuler";

/// Ce qu'un appui de souris fait pendant la modale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogPress {
    Confirm,
    Cancel,
    /// Ailleurs que sur un bouton, ou pas le bouton gauche : avalé.
    Swallow,
}

/// Décide d'un appui : seul le bouton gauche sur un des deux boutons agit.
pub fn press_outcome(hit: Option<DialogButton>, button: MouseButton) -> DialogPress {
    match (button, hit) {
        (MouseButton::Left, Some(DialogButton::Confirm)) => DialogPress::Confirm,
        (MouseButton::Left, Some(DialogButton::Cancel)) => DialogPress::Cancel,
        _ => DialogPress::Swallow,
    }
}

/// Ce qui change entre deux lots d'effets : la modale vient de s'ouvrir ou
/// de se fermer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalTransition {
    Opened,
    Closed,
}

/// `shown` : la modale était affichée ; `pending` : une demande est armée.
pub fn modal_transition(shown: bool, pending: bool) -> Option<ModalTransition> {
    match (shown, pending) {
        (false, true) => Some(ModalTransition::Opened),
        (true, false) => Some(ModalTransition::Closed),
        _ => None,
    }
}

fn spec_of(prompt: &ConfirmPrompt, hover: Option<DialogButton>) -> DialogSpec<'static> {
    DialogSpec {
        message: prompt.message,
        hint: prompt.hint,
        confirm_label: prompt.confirm_label,
        cancel_label: CANCEL_LABEL,
        hover,
    }
}

impl OsWindow {
    /// Les textes de la boîte et le bouton survolé, `None` sans demande.
    fn dialog_spec(&self) -> Option<DialogSpec<'static>> {
        Some(spec_of(&self.model.confirm_prompt()?, self.dialog_hover))
    }

    /// La boîte et ses rectangles, `None` sans demande en cours.
    pub fn dialog_layout(&self) -> Option<DialogLayout> {
        let spec = self.dialog_spec()?;
        Some(layout_dialog(&spec, self.surface.size(), self.metrics()))
    }

    /// Le chrome de la boîte, `None` sans demande en cours.
    pub fn dialog_chrome(&self) -> Option<Chrome> {
        let spec = self.dialog_spec()?;
        let metrics = self.metrics();
        let layout = layout_dialog(&spec, self.surface.size(), metrics);
        Some(dialog_chrome(&spec, &layout, &self.palette, metrics))
    }

    /// Après chaque lot d'effets : à l'ouverture de la modale, tout ce qui
    /// tenait la souris derrière elle lâche prise (glissers, menu, survols,
    /// curseur) ; à sa fermeture, le flou rend ses textures et le curseur
    /// reprend la forme de ce qu'il survole.
    pub(crate) fn sync_modal(&mut self) -> Vec<Effect> {
        let pending = self.model.pending_close.is_some();
        let Some(transition) = modal_transition(self.modal_shown, pending) else {
            return Vec::new();
        };
        self.modal_shown = pending;
        let mut effects = vec![Effect::Redraw];
        match transition {
            ModalTransition::Opened => {
                effects.extend(self.cancel_drag());
                self.dragging = false;
                self.press_target = HoverTarget::None;
                self.end_divider_drag();
                self.menu = None;
                self.leave_link();
                self.leave_spell_word();
                self.leave_title_bar();
                self.header_hover = None;
                self.model.hover_changed(HoverTarget::None);
                self.set_cursor_icon(CursorIcon::Default);
            }
            ModalTransition::Closed => {
                self.dialog_hover = None;
                self.blur.release();
                let (x, y) = self.cursor;
                self.update_cursor_icon(x, y);
            }
        }
        effects
    }

    /// Un appui pendant la modale : confirme, annule, ou est avalé.
    /// `None` sans modale.
    pub(crate) fn dialog_press(
        &mut self,
        button: MouseButton,
        x: f64,
        y: f64,
    ) -> Option<Vec<Effect>> {
        let layout = self.dialog_layout()?;
        let hit = layout.hit(x.max(0.0) as u32, y.max(0.0) as u32);
        Some(match press_outcome(hit, button) {
            DialogPress::Confirm => {
                self.dialog_hover = None;
                self.model.confirm_pending()
            }
            DialogPress::Cancel => {
                self.dialog_hover = None;
                self.model.cancel_pending()
            }
            DialogPress::Swallow => Vec::new(),
        })
    }

    /// Un mouvement pendant la modale : met à jour le bouton survolé, quitte
    /// les survols du fond ; redessine si quelque chose a changé. `None`
    /// sans modale.
    pub(crate) fn dialog_hover_moved(&mut self, x: f64, y: f64) -> Option<Vec<Effect>> {
        let layout = self.dialog_layout()?;
        let hovered = layout.hit(x.max(0.0) as u32, y.max(0.0) as u32);
        let mut changed = self.dialog_hover != hovered;
        self.dialog_hover = hovered;
        self.set_cursor_icon(CursorIcon::Default);
        changed |= self.leave_link() | self.leave_spell_word() | self.title_hover.take().is_some();
        Some(if changed {
            vec![Effect::Redraw]
        } else {
            Vec::new()
        })
    }
}

#[cfg(test)]
#[path = "confirm_dialog_tests.rs"]
mod tests;
