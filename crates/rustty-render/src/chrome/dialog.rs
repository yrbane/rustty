//! La boîte de confirmation modale : un message, une ligne d'aide et deux
//! boutons, centrés dans la fenêtre. Pur, sans GPU.

use super::title_fit::{fit_title, title_cells};
use crate::color::{Palette, Rgba, readable_on};
use crate::font::CellMetrics;
use crate::frame::{Chrome, ChromeShape, ChromeText, PixelRect};
use crate::pipeline::quad::QuadStyle;

/// Largeur minimale de la boîte, en cellules.
pub const DIALOG_MIN_CELLS: u32 = 36;
/// Largeur maximale de la boîte, en cellules.
pub const DIALOG_MAX_CELLS: u32 = 72;
/// Pixels au-dessus et au-dessous du texte d'une rangée.
pub const DIALOG_ROW_PAD: u32 = 4;
/// Éclaircissement d'un bouton survolé.
pub const DIALOG_HOVER_LIGHTEN: f32 = 0.15;
/// Éclaircissement de la ligne d'aide par rapport au gris de la palette.
const HINT_LIGHTEN: f32 = 0.25;
/// Cellules de marge horizontale de la boîte et autour d'un libellé.
const PAD_CELLS: u32 = 2;
const LABEL_PAD_CELLS: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogButton {
    Confirm,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialogSpec<'a> {
    pub message: &'a str,
    pub hint: &'a str,
    pub confirm_label: &'a str,
    pub cancel_label: &'a str,
    pub hover: Option<DialogButton>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogLayout {
    pub rect: PixelRect,
    pub message: PixelRect,
    pub hint: PixelRect,
    pub cancel: PixelRect,
    pub confirm: PixelRect,
}

impl DialogLayout {
    pub fn hit(&self, x: u32, y: u32) -> Option<DialogButton> {
        if self.confirm.contains_px(x, y) {
            Some(DialogButton::Confirm)
        } else if self.cancel.contains_px(x, y) {
            Some(DialogButton::Cancel)
        } else {
            None
        }
    }
}

fn button_width(label: &str, cw: u32) -> u32 {
    (title_cells(label) + 2 * LABEL_PAD_CELLS) * cw
}

pub fn layout_dialog(
    spec: &DialogSpec,
    viewport: (u32, u32),
    metrics: CellMetrics,
) -> DialogLayout {
    let (cw, ch) = (metrics.width.max(1), metrics.height.max(1));
    let (pad_x, pad_y) = (PAD_CELLS * cw, ch);
    let row = ch + 2 * DIALOG_ROW_PAD;
    let confirm_w = button_width(spec.confirm_label, cw);
    let cancel_w = button_width(spec.cancel_label, cw);
    let buttons_w = cancel_w + cw + confirm_w;
    let text_w = title_cells(spec.message).max(title_cells(spec.hint)) * cw;
    let floor = (DIALOG_MIN_CELLS * cw).max(buttons_w + 2 * pad_x);
    let width = (text_w.max(buttons_w) + 2 * pad_x)
        .clamp(floor, (DIALOG_MAX_CELLS * cw).max(floor))
        .min(viewport.0.saturating_sub(2 * cw).max(1));
    let height = 2 * pad_y + 3 * row + ch / 2;
    let x = viewport.0.saturating_sub(width) / 2;
    let y = viewport.1.saturating_sub(height) / 2;
    let inner_w = width.saturating_sub(2 * pad_x);
    let message = PixelRect::new(x + pad_x, y + pad_y, inner_w, row);
    let hint = PixelRect::new(x + pad_x, message.y + row, inner_w, row);
    let buttons_y = hint.y + row + ch / 2;
    let confirm_x = (x + width).saturating_sub(pad_x + confirm_w);
    let confirm = PixelRect::new(confirm_x, buttons_y, confirm_w, row);
    let cancel = PixelRect::new(
        confirm_x.saturating_sub(cw + cancel_w),
        buttons_y,
        cancel_w,
        row,
    );
    DialogLayout {
        rect: PixelRect::new(x, y, width, height),
        message,
        hint,
        cancel,
        confirm,
    }
}

fn rounded(fill: Rgba, radius: f32) -> QuadStyle {
    QuadStyle {
        radius,
        ..QuadStyle::flat(fill)
    }
}

pub fn dialog_chrome(
    spec: &DialogSpec,
    layout: &DialogLayout,
    palette: &Palette,
    metrics: CellMetrics,
) -> Chrome {
    let cw = metrics.width.max(1);
    let ch = metrics.height as f32;
    let (light, dark) = if palette.foreground.luminance() >= palette.background.luminance() {
        (palette.foreground, palette.background)
    } else {
        (palette.background, palette.foreground)
    };
    let mut chrome = Chrome {
        shapes: vec![ChromeShape {
            rect: layout.rect,
            style: QuadStyle {
                border_width: 1.0,
                border: palette.ansi[8],
                ..rounded(palette.background.with_alpha(1.0), ch * 0.4)
            },
        }],
        ..Chrome::default()
    };
    let max_cells = layout.message.width / cw;
    let line = |rect: PixelRect, text: &str, color: Rgba| ChromeText {
        x: rect.x,
        y: rect.y + DIALOG_ROW_PAD,
        text: fit_title(text, max_cells),
        color,
    };
    chrome
        .texts
        .push(line(layout.message, spec.message, palette.foreground));
    chrome.texts.push(line(
        layout.hint,
        spec.hint,
        palette.ansi[8].lighten(HINT_LIGHTEN),
    ));
    let buttons = [
        (
            DialogButton::Cancel,
            layout.cancel,
            spec.cancel_label,
            palette.ansi[8],
        ),
        (
            DialogButton::Confirm,
            layout.confirm,
            spec.confirm_label,
            palette.ansi[1],
        ),
    ];
    for (button, rect, label, base) in buttons {
        let fill = if spec.hover == Some(button) {
            base.lighten(DIALOG_HOVER_LIGHTEN)
        } else {
            base
        };
        chrome.shapes.push(ChromeShape {
            rect,
            style: rounded(fill, ch * 0.3),
        });
        chrome.texts.push(ChromeText {
            x: rect.x + LABEL_PAD_CELLS * cw,
            y: rect.y + DIALOG_ROW_PAD,
            text: label.to_string(),
            color: readable_on(fill, light, dark),
        });
    }
    chrome
}

#[cfg(test)]
#[path = "dialog_tests.rs"]
mod tests;
