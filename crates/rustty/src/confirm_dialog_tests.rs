use super::*;

#[test]
fn only_the_left_button_on_a_button_acts() {
    assert_eq!(
        press_outcome(Some(DialogButton::Confirm), MouseButton::Left),
        DialogPress::Confirm
    );
    assert_eq!(
        press_outcome(Some(DialogButton::Cancel), MouseButton::Left),
        DialogPress::Cancel
    );
    assert_eq!(press_outcome(None, MouseButton::Left), DialogPress::Swallow);
    assert_eq!(
        press_outcome(Some(DialogButton::Confirm), MouseButton::Right),
        DialogPress::Swallow
    );
    assert_eq!(
        press_outcome(Some(DialogButton::Cancel), MouseButton::Middle),
        DialogPress::Swallow
    );
}

#[test]
fn a_transition_happens_only_when_the_modal_opens_or_closes() {
    assert_eq!(modal_transition(false, true), Some(ModalTransition::Opened));
    assert_eq!(modal_transition(true, false), Some(ModalTransition::Closed));
    assert_eq!(modal_transition(false, false), None);
    assert_eq!(modal_transition(true, true), None);
}

#[test]
fn the_spec_uses_the_prompt_texts_and_the_shared_cancel_label() {
    let prompt = ConfirmPrompt {
        message: "Quitter rustty ? Des programmes tournent encore.",
        hint: "Entrée pour confirmer, Échap pour annuler",
        confirm_label: "Quitter",
    };
    let spec = spec_of(&prompt, Some(DialogButton::Cancel));
    assert_eq!(spec.message, prompt.message);
    assert_eq!(spec.hint, prompt.hint);
    assert_eq!(spec.confirm_label, "Quitter");
    assert_eq!(spec.cancel_label, "Annuler");
    assert_eq!(spec.hover, Some(DialogButton::Cancel));
}
