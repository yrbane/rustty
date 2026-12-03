use super::*;
use crate::color::Rgba8;
use crate::config::Config;

#[test]
fn defaults_match_the_mockup() {
    let t = TitleBar::default();
    assert!(t.enabled);
    assert_eq!(
        (t.height, t.padding, t.spacing, t.resize_border),
        (28, 6, 4, 6)
    );
    assert_eq!(t.background, Rgba8::new(0x14, 0x14, 0x14, 0xff));
    assert_eq!(t.gloss, 0.10);
    let close = t.button_style(TitleButton::Close);
    assert_eq!((close.size, close.radius, close.border_width), (14, 7, 1));
    assert_eq!(close.background, Rgba8::new(0xff, 0x5f, 0x57, 0xff));
    assert_eq!(close.hover_background, close.background);
    assert_eq!(close.icon_color, Rgba8::new(0, 0, 0, 0));
    assert_eq!(close.hover_icon_color, Rgba8::new(0x11, 0x11, 0x11, 0xff));
    let maximize = t.button_style(TitleButton::Maximize);
    assert_eq!(maximize.background, Rgba8::new(0x3d, 0xc8, 0x4f, 0xff));
    let settings = t.button_style(TitleButton::Settings);
    assert_eq!(settings, t.button, "sans surcharge, le style commun");
    assert!(t.button_visible(TitleButton::Settings));
}

#[test]
fn overrides_only_what_they_name() {
    let c = Config::from_str(
        "[titlebar.button]\nradius = 2\n[titlebar.buttons.close]\nbackground = \"#ff0000\"\n",
    )
    .unwrap();
    let close = c.titlebar.button_style(TitleButton::Close);
    assert_eq!(
        close.radius, 7,
        "le préréglage de la pastille garde son rayon"
    );
    assert_eq!(close.background, Rgba8::new(255, 0, 0, 255));
    let settings = c.titlebar.button_style(TitleButton::Settings);
    assert_eq!(
        settings.radius, 2,
        "le style commun atteint les autres boutons"
    );
    let c = Config::from_str("[titlebar.buttons.close]\nvisible = false\n").unwrap();
    assert!(!c.titlebar.button_visible(TitleButton::Close));
    assert!(c.titlebar.button_visible(TitleButton::Minimize));
}

#[test]
fn bounds_are_validated_with_the_key_name() {
    for (toml, key) in [
        ("[titlebar]\nheight = 8\n", "titlebar.height"),
        ("[titlebar]\ngloss = 1.5\n", "titlebar.gloss"),
        ("[titlebar.button]\nsize = 40\n", "titlebar.button.size"),
        (
            "[titlebar.buttons.close]\nradius = 99\n",
            "titlebar.buttons.close.radius",
        ),
        ("[titlebar]\nresize_border = 17\n", "titlebar.resize_border"),
        ("[titlebar]\nicon_size = 33\n", "titlebar.icon_size"),
    ] {
        let err = Config::from_str(toml).unwrap_err().to_string();
        assert!(err.contains(key), "{toml}: {err}");
    }
    assert!(
        Config::from_str("[titlebar]\nvisible = true\n").is_err(),
        "clé inconnue"
    );
}

#[test]
fn a_short_bar_names_the_height_not_only_the_default_button_size() {
    // L'utilisateur n'a écrit que height : l'erreur doit lui montrer les deux clés.
    let err = Config::from_str("[titlebar]\nheight = 18\n")
        .unwrap_err()
        .to_string();
    assert!(err.contains("titlebar.button.size"), "{err}");
    assert!(err.contains("titlebar.height"), "{err}");
    assert!(err.contains("18"), "{err}");
}

#[test]
fn icon_size_and_external_commands_have_the_spec_defaults() {
    let t = TitleBar::default();
    assert_eq!(
        (t.icon_size, t.editor.as_str(), t.file_manager.as_str()),
        (14, "code", "")
    );
    let c = Config::from_str(
        "[titlebar]\nicon_size = 20\neditor = \"\"\nfile_manager = \"nautilus\"\n",
    )
    .unwrap();
    assert_eq!(
        (
            c.titlebar.icon_size,
            c.titlebar.editor.as_str(),
            c.titlebar.file_manager.as_str()
        ),
        (20, "", "nautilus")
    );
}

#[test]
fn font_buttons_are_tools_configured_like_the_others() {
    assert_eq!(TitleButton::ALL.len(), 8);
    assert_eq!(
        TitleButton::ALL[3..5],
        [TitleButton::FontSmaller, TitleButton::FontBigger],
        "après le dossier, avant les boutons de fenêtre"
    );
    assert!(!TitleButton::FontSmaller.is_window_control());
    assert!(!TitleButton::FontBigger.is_window_control());
    let t = TitleBar::default();
    assert!(t.button_visible(TitleButton::FontSmaller));
    assert_eq!(t.button_style(TitleButton::FontBigger), t.button);
    let c = Config::from_str(
        "[titlebar.buttons.font_bigger]\nvisible = false\n[titlebar.buttons.font_smaller]\nradius = 3\n",
    )
    .unwrap();
    assert!(!c.titlebar.button_visible(TitleButton::FontBigger));
    assert!(c.titlebar.button_visible(TitleButton::FontSmaller));
    assert_eq!(c.titlebar.button_style(TitleButton::FontSmaller).radius, 3);
    let err = Config::from_str("[titlebar.buttons.font_bigger]\nradius = 99\n").unwrap_err();
    assert!(
        err.to_string()
            .contains("titlebar.buttons.font_bigger.radius"),
        "{err}"
    );
}
