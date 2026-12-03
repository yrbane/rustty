use rustty_config::Colors;

use super::*;
use crate::color::Palette;

fn metrics() -> CellMetrics {
    CellMetrics {
        width: 10,
        height: 20,
        baseline: 15,
        underline_y: 17,
        underline_thickness: 1,
        strike_y: 10,
    }
}

const MESSAGE: &str = "Fermer cet onglet ? Des programmes y tournent encore.";
const HINT: &str = "Entrée pour confirmer, Échap pour annuler";

fn spec(hover: Option<DialogButton>) -> DialogSpec<'static> {
    DialogSpec {
        message: MESSAGE,
        hint: HINT,
        confirm_label: "Fermer",
        cancel_label: "Annuler",
        hover,
    }
}

#[test]
fn the_box_is_centred_in_the_viewport() {
    let l = layout_dialog(&spec(None), (1000, 600), metrics());
    assert_eq!(l.rect.x, (1000 - l.rect.width) / 2);
    assert_eq!(l.rect.y, (600 - l.rect.height) / 2);
}

#[test]
fn width_follows_the_longest_line_between_the_bounds() {
    let m = metrics();
    // Message de 53 cellules + 2 × 2 cellules de marge = 57 cellules.
    let l = layout_dialog(&spec(None), (1000, 600), m);
    assert_eq!(l.rect.width, 57 * m.width);
    let short = DialogSpec {
        message: "Court ?",
        hint: "ok",
        ..spec(None)
    };
    assert_eq!(
        layout_dialog(&short, (1000, 600), m).rect.width,
        DIALOG_MIN_CELLS * m.width
    );
    let long = "x".repeat(200);
    let wide = DialogSpec {
        message: &long,
        ..spec(None)
    };
    assert_eq!(
        layout_dialog(&wide, (2000, 600), m).rect.width,
        DIALOG_MAX_CELLS * m.width
    );
}

#[test]
fn a_narrow_window_leaves_one_cell_on_each_side() {
    let m = metrics();
    let l = layout_dialog(&spec(None), (30 * m.width, 600), m);
    assert_eq!(l.rect.width, 28 * m.width);
    assert_eq!(l.rect.x, m.width);
}

#[test]
fn height_stacks_message_hint_gap_and_buttons() {
    let m = metrics();
    let l = layout_dialog(&spec(None), (1000, 600), m);
    let row = m.height + 2 * DIALOG_ROW_PAD;
    assert_eq!(l.rect.height, 2 * m.height + 3 * row + m.height / 2);
    assert_eq!(l.message.y, l.rect.y + m.height);
    assert_eq!(l.hint.y, l.message.y + row);
    assert_eq!(l.confirm.y, l.hint.y + row + m.height / 2);
    assert_eq!((l.message.height, l.confirm.height), (row, row));
}

#[test]
fn buttons_sit_at_the_right_cancel_before_confirm() {
    let m = metrics();
    let l = layout_dialog(&spec(None), (1000, 600), m);
    assert_eq!(l.confirm.width, (6 + 2) * m.width);
    assert_eq!(l.cancel.width, (7 + 2) * m.width);
    assert_eq!(
        l.confirm.x + l.confirm.width,
        l.rect.x + l.rect.width - 2 * m.width
    );
    assert_eq!(l.cancel.x + l.cancel.width + m.width, l.confirm.x);
}

#[test]
fn hit_tells_the_buttons_from_the_rest() {
    let l = layout_dialog(&spec(None), (1000, 600), metrics());
    let centre = |r: PixelRect| (r.x + r.width / 2, r.y + r.height / 2);
    let (cx, cy) = centre(l.confirm);
    assert_eq!(l.hit(cx, cy), Some(DialogButton::Confirm));
    let (cx, cy) = centre(l.cancel);
    assert_eq!(l.hit(cx, cy), Some(DialogButton::Cancel));
    let (mx, my) = centre(l.message);
    assert_eq!(l.hit(mx, my), None);
    assert_eq!(l.hit(0, 0), None);
}

#[test]
fn chrome_starts_with_the_panel_then_the_buttons() {
    let m = metrics();
    let p = Palette::from_config(&Colors::default(), false);
    let l = layout_dialog(&spec(None), (1000, 600), m);
    let c = dialog_chrome(&spec(None), &l, &p, m);
    let panel = &c.shapes[0];
    assert_eq!(panel.rect, l.rect);
    assert_eq!(
        (panel.style.fill, panel.style.border),
        (p.background, p.ansi[8])
    );
    assert_eq!(panel.style.border_width, 1.0);
    assert!(panel.style.radius > 0.0);
    let cancel = c.shapes.iter().find(|s| s.rect == l.cancel).unwrap();
    let confirm = c.shapes.iter().find(|s| s.rect == l.confirm).unwrap();
    assert_eq!(
        (cancel.style.fill, confirm.style.fill),
        (p.ansi[8], p.ansi[1])
    );
}

#[test]
fn the_hovered_button_is_lighter() {
    let m = metrics();
    let p = Palette::from_config(&Colors::default(), false);
    let l = layout_dialog(&spec(None), (1000, 600), m);
    let c = dialog_chrome(&spec(Some(DialogButton::Confirm)), &l, &p, m);
    let confirm = c.shapes.iter().find(|s| s.rect == l.confirm).unwrap();
    assert_eq!(confirm.style.fill, p.ansi[1].lighten(DIALOG_HOVER_LIGHTEN));
    let cancel = c.shapes.iter().find(|s| s.rect == l.cancel).unwrap();
    assert_eq!(cancel.style.fill, p.ansi[8]);
}

#[test]
fn texts_carry_message_hint_and_labels_in_their_colours() {
    let m = metrics();
    let p = Palette::from_config(&Colors::default(), false);
    let l = layout_dialog(&spec(None), (1000, 600), m);
    let c = dialog_chrome(&spec(None), &l, &p, m);
    let text = |s: &str| c.texts.iter().find(|t| t.text == s).unwrap().clone();
    let message = text(MESSAGE);
    assert_eq!(
        (message.x, message.y),
        (l.message.x, l.message.y + DIALOG_ROW_PAD)
    );
    assert_eq!(message.color, p.foreground);
    assert_eq!(text(HINT).color, p.ansi[8].lighten(0.25));
    let fermer = text("Fermer");
    assert_eq!(
        (fermer.x, fermer.y),
        (l.confirm.x + m.width, l.confirm.y + DIALOG_ROW_PAD)
    );
    assert_eq!(text("Annuler").color, p.foreground);
}

#[test]
fn a_long_message_is_truncated_with_an_ellipsis() {
    let m = metrics();
    let p = Palette::from_config(&Colors::default(), false);
    let long = "mot ".repeat(50);
    let s = DialogSpec {
        message: &long,
        ..spec(None)
    };
    let l = layout_dialog(&s, (2000, 600), m);
    let c = dialog_chrome(&s, &l, &p, m);
    let message = c.texts.iter().find(|t| t.text.ends_with('…')).unwrap();
    assert!(title_cells(&message.text) <= DIALOG_MAX_CELLS - 4);
}
