//! Réactions aux entrées winit : clavier (raccourcis puis encodage), souris
//! (barre d'onglets, sélection, rapports aux applications, molette), focus.

use std::time::Instant;

use rustty_config::Mods;
use rustty_render::HoverTarget;
use rustty_vt::MouseMode;
use winit::event::{ElementState, KeyEvent, MouseButton as WinitButton};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::CursorIcon;

use crate::geometry;
use crate::keyboard::{encode_key, key_combo, mods_from_winit};
use crate::model::{Effect, ScrollRequest};
use crate::mouse::{CellPos, MouseButton, MouseKind, Selection, encode_mouse};
use crate::rename::RenameKey;
use crate::tab::TermId;
use crate::window_state::OsWindow;

impl OsWindow {
    pub fn on_modifiers(&mut self, state: ModifiersState) {
        self.modifiers = mods_from_winit(state);
        self.link_modifiers_changed();
    }

    pub fn on_key(&mut self, event: &KeyEvent) -> Vec<Effect> {
        if event.state != ElementState::Pressed {
            return Vec::new();
        }
        if let Some(effects) = self.drag_key(&event.logical_key) {
            return effects;
        }
        if self.leave_spell_word() | self.leave_link() {
            // Une touche ferme les infobulles, puis agit.
            self.window.request_redraw();
        }
        if self.menu.is_some() {
            // Une touche ferme le menu ; Échap s'arrête là, les autres agissent ensuite.
            let closed = self.close_context_menu();
            if event.logical_key == Key::Named(NamedKey::Escape) {
                return closed;
            }
        }
        if self.model.renaming.is_some() {
            let key = match &event.logical_key {
                Key::Named(NamedKey::Enter) => RenameKey::Commit,
                Key::Named(NamedKey::Escape) => RenameKey::Cancel,
                Key::Named(NamedKey::Backspace) => RenameKey::Backspace,
                _ => match event.text.as_deref() {
                    Some(text) => RenameKey::Text(text.to_string()),
                    None => return Vec::new(),
                },
            };
            return self.model.rename_key(key);
        }
        if self.model.pending_close.is_some() {
            return match &event.logical_key {
                Key::Named(NamedKey::Enter) => {
                    self.dialog_hover = None;
                    self.model.confirm_pending()
                }
                Key::Named(NamedKey::Escape) => {
                    self.dialog_hover = None;
                    self.model.cancel_pending()
                }
                _ => Vec::new(),
            };
        }
        let Some(term) = self.model.workspace.focused_term() else {
            return Vec::new();
        };
        if self.model.is_dead(term) {
            return self.model.key_on_dead_term(term);
        }
        let mods = self.modifiers;
        let combo = key_combo(&event.logical_key, mods);
        if let Some(c) = combo
            && let Some(action) = self.config.keys.resolve(c)
        {
            let confirm = self.config.window.confirm_close_with_running_children;
            let terms = &self.terms;
            let running = |t: TermId| {
                terms
                    .get(&t)
                    .is_some_and(crate::term_window::TermWindow::has_running_children)
            };
            return self.model.apply(action, confirm, &running);
        }
        let Some(tw) = self.terms.get(&term) else {
            return Vec::new();
        };
        let bytes = encode_key(combo, event.text.as_deref(), mods, &tw.modes());
        if bytes.is_empty() {
            return Vec::new();
        }
        tw.write(bytes);
        tw.scroll(ScrollRequest::ToBottom);
        self.selection = None;
        vec![Effect::Redraw]
    }

    fn bar_target(&self, x: f64, y: f64) -> HoverTarget {
        if x < 0.0 || y < 0.0 {
            return HoverTarget::None;
        }
        self.tab_bar
            .as_ref()
            .map(|b| b.hit_test(x as u32, y as u32))
            .unwrap_or(HoverTarget::None)
    }

    /// Le terminal et le rectangle du panneau sous le point, dans l'onglet actif.
    pub(crate) fn pane_under(&self, x: f64, y: f64) -> Option<(TermId, rustty_render::PixelRect)> {
        let wid = geometry::pane_at(&self.pane_rects, x, y)?;
        let rect = self.pane_rects.iter().find(|(w, _)| *w == wid)?.1;
        let term = self.model.workspace.active_tab().term_at(wid)?;
        Some((term, rect))
    }

    pub(crate) fn cell_under(
        &self,
        term: TermId,
        rect: rustty_render::PixelRect,
        x: f64,
        y: f64,
    ) -> Option<(usize, usize)> {
        geometry::cell_at(
            rect,
            self.metrics_of(term),
            self.config.window.padding,
            x,
            y,
        )
    }

    pub fn on_cursor_moved(&mut self, x: f64, y: f64) -> Vec<Effect> {
        self.cursor = (x, y);
        self.cursor_inside = true;
        if let Some(effects) = self.dialog_hover_moved(x, y) {
            // La modale prend la souris : rien derrière elle ne réagit.
            return effects;
        }
        if let Some(effects) = self.drag_moved(x, y) {
            return effects;
        }
        if self.title_drag_moved(x, y) {
            return Vec::new();
        }
        let mut menu_effects = Vec::new();
        if let Some(effects) = self.menu_hover(x, y) {
            menu_effects = effects;
            let inside = self
                .menu
                .as_ref()
                .is_some_and(|m| self.menu_layout(m).contains(x, y));
            if inside {
                // Le menu capte la souris : curseur ordinaire, barre non survolée.
                if self.cursor_icon != CursorIcon::Default {
                    self.cursor_icon = CursorIcon::Default;
                    self.window.set_cursor(CursorIcon::Default);
                }
                if self.model.hover_changed(HoverTarget::None) | self.title_hover.take().is_some() {
                    menu_effects.push(Effect::Redraw);
                }
                return menu_effects;
            }
        }
        if let Some(changed) = self.spell_popup_hover(x, y) {
            // L'infobulle capte la souris : rien d'autre ne réagit au survol.
            if changed {
                menu_effects.push(Effect::Redraw);
            }
            return menu_effects;
        }
        self.update_cursor_icon(x, y);
        if let Some(effects) = self.drag_divider_to(x, y) {
            return effects;
        }
        let mut effects = menu_effects;
        if self.update_title_hover(x, y) {
            effects.push(Effect::Redraw);
        }
        if self.update_header_hover(x, y) {
            effects.push(Effect::Redraw);
        }
        if self.model.hover_changed(self.bar_target(x, y)) {
            effects.push(Effect::Redraw);
        }
        let Some((term, rect)) = self.pane_under(x, y) else {
            if self.leave_spell_word() | self.leave_link() {
                effects.push(Effect::Redraw);
            }
            return effects;
        };
        let cell = self.cell_under(term, rect, x, y);
        // Au plus un instantané par mouvement, pris au premier besoin et
        // partagé par le correcteur et les liens.
        let mut snapshot = None;
        if self.spell_hover(term, cell, &mut snapshot) {
            effects.push(Effect::Redraw);
        }
        if self.link_hover(term, cell, &mut snapshot) {
            effects.push(Effect::Redraw);
            self.update_cursor_icon(x, y);
        }
        if self.dragging
            && let Some((sel_term, sel)) = &mut self.selection
            && *sel_term == term
            && let Some((col, row)) = cell
        {
            sel.extend(CellPos { col, row });
            effects.push(Effect::Redraw);
        }
        self.report_motion(term, cell);
        effects
    }

    pub fn on_cursor_left(&mut self) -> Vec<Effect> {
        self.cursor_inside = false;
        let dialog_changed = self.dialog_hover.take().is_some();
        let header_changed = self.update_header_hover(self.cursor.0, self.cursor.1);
        let spell_closed = self.leave_spell_word() | self.leave_link();
        let title_changed = self.leave_title_bar();
        if self.model.hover_changed(HoverTarget::None)
            || dialog_changed
            || header_changed
            || spell_closed
            || title_changed
        {
            vec![Effect::Redraw]
        } else {
            Vec::new()
        }
    }

    pub fn on_mouse_input(&mut self, state: ElementState, button: WinitButton) -> Vec<Effect> {
        let button = match button {
            WinitButton::Left => MouseButton::Left,
            WinitButton::Middle => MouseButton::Middle,
            WinitButton::Right => MouseButton::Right,
            _ => return Vec::new(),
        };
        let (x, y) = self.cursor;
        match state {
            ElementState::Pressed => self.on_press(button, x, y),
            ElementState::Released => self.on_release(button, x, y),
        }
    }

    fn on_press(&mut self, button: MouseButton, x: f64, y: f64) -> Vec<Effect> {
        if let Some(effects) = self.dialog_press(button, x, y) {
            // La modale prend la souris, barre de titre et bords compris.
            return effects;
        }
        if self.edge_press(button, x, y) {
            // Le système prend la souris : un glisser d'onglet ou de panneau
            // en cours ne verrait jamais son relâchement.
            return self.cancel_drag();
        }
        if let Some(effects) = self.drag_press() {
            return effects;
        }
        if let Some(effects) = self.menu_click(button, x, y) {
            return effects;
        }
        if let Some(effects) = self.spell_click(button, x, y) {
            return effects;
        }
        if let Some(effects) = self.title_press(button, x, y) {
            return effects;
        }
        let on_bar = self.bar_target(x, y);
        if on_bar != HoverTarget::None {
            if button == MouseButton::Right {
                return self.bar_right_click(on_bar, x, y);
            }
            self.press_target = on_bar;
            self.arm_tab_drag(on_bar, button, x, y);
            return Vec::new();
        }
        if let Some(effects) = self.header_press(button, x, y, Instant::now()) {
            return effects;
        }
        if button == MouseButton::Left && self.start_divider_drag(x, y) {
            return Vec::new();
        }
        let Some((term, rect)) = self.pane_under(x, y) else {
            return Vec::new();
        };
        // Un clic dans un panneau ramène au terminal : l'édition de nom s'arrête.
        let mut effects = self.model.cancel_rename();
        if self.leave_link() {
            effects.push(Effect::Redraw);
        }
        if self.model.workspace.focused_term() != Some(term) {
            self.model.workspace.focus_term(term);
            self.update_title();
            effects.push(Effect::Redraw);
        }
        let cell = self.cell_under(term, rect, x, y);
        let Some(modes) = self.terms.get(&term).map(|tw| tw.modes()) else {
            return effects;
        };
        let captured = modes.mouse != MouseMode::None;
        if button == MouseButton::Left && self.link_press(term, cell, captured) {
            // Appui armé sur un lien : ni sélection ni envoi au programme.
            return effects;
        }
        let Some(tw) = self.terms.get(&term) else {
            return effects;
        };
        if captured && !self.modifiers.contains(Mods::SHIFT) {
            if let Some(bytes) =
                encode_mouse(MouseKind::Press, Some(button), cell, self.modifiers, &modes)
            {
                tw.write(bytes);
            }
            self.hold(term, button);
            return effects;
        }
        match button {
            MouseButton::Left => {
                self.selection =
                    cell.map(|(col, row)| (term, Selection::start(CellPos { col, row })));
                self.dragging = self.selection.is_some();
                effects.push(Effect::Redraw);
            }
            MouseButton::Middle => effects.push(Effect::Paste),
            MouseButton::Right => effects.extend(self.open_context_menu(term, x, y)),
            _ => {}
        }
        effects
    }

    fn on_release(&mut self, button: MouseButton, x: f64, y: f64) -> Vec<Effect> {
        if self.model.pending_close.is_some() {
            // La modale prend la souris ; un programme qui avait reçu
            // l'appui reçoit tout de même le relâchement.
            self.dragging = false;
            self.release_held(x, y);
            return Vec::new();
        }
        if let Some(effects) = self.title_release(button, x, y) {
            return effects;
        }
        if let Some(effects) = self.drag_released(button) {
            return effects;
        }
        if self.end_divider_drag() {
            return Vec::new();
        }
        if self.press_target != HoverTarget::None {
            let target = std::mem::replace(&mut self.press_target, HoverTarget::None);
            if target != self.bar_target(x, y) {
                return Vec::new();
            }
            if let (HoverTarget::Tab(i), MouseButton::Left) = (target, button)
                && self.tab_clicks.register(i, Instant::now())
            {
                return self.model.start_rename(i);
            }
            let confirm = self.config.window.confirm_close_with_running_children;
            let terms = &self.terms;
            let running = |t: TermId| {
                terms
                    .get(&t)
                    .is_some_and(crate::term_window::TermWindow::has_running_children)
            };
            return self.model.tab_bar_click(target, button, confirm, &running);
        }
        if self.release_held(x, y) {
            return Vec::new();
        }
        if button == MouseButton::Left {
            let under = self.pane_under(x, y);
            let term = under.map(|(t, _)| t);
            let cell = under.and_then(|(t, rect)| self.cell_under(t, rect, x, y));
            if let Some(effect) = self.link_release(term, cell) {
                self.dragging = false;
                return vec![effect];
            }
        }
        if self.dragging && button == MouseButton::Left {
            self.dragging = false;
            if self.selection.as_ref().is_some_and(|(_, s)| !s.is_empty()) {
                return vec![Effect::Copy];
            }
        }
        Vec::new()
    }
}
