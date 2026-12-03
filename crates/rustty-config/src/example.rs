//! Le fichier de configuration d'exemple. Chaque valeur est le défaut : copier
//! ce fichier ne change rien, le modifier change exactement ce qu'on touche.

pub const DEFAULT_TOML: &str = r###"# Configuration de rustty — ~/.config/rustty/rustty.toml
# Chaque valeur ci-dessous est la valeur par défaut : tout est optionnel.

[font]
# Famille de police ; repli automatique sur une police à chasse fixe du système.
family = "monospace"
# Taille en points.
size = 11.0
# Afficher le gras avec la couleur vive correspondante (0–7 → 8–15).
bold_is_bright = false

[window]
# Opacité du fond, de 0.0 (transparent) à 1.0 (opaque).
opacity = 1.0
# Marge intérieure en pixels autour de la grille.
padding = 4
# Lignes d'historique conservées par fenêtre (plafond : 1 000 000).
scrollback_lines = 10000
# Demander confirmation avant de fermer une fenêtre dont le shell a des enfants.
confirm_close_with_running_children = true
# Laisser les programmes écrire dans le presse-papiers (séquence OSC 52).
osc52_clipboard = true
# Thème des décorations de la fenêtre (barre de titre, bordures) quand rustty
# les dessine lui-même, par exemple sous GNOME Wayland : "dark", "light" ou
# "system" (préférence du bureau). Ne change que cette fenêtre.
decorations_theme = "dark"

[titlebar]
# Barre de titre dessinée par rustty (les décorations du système sont retirées).
# false : barre du système, colorée par window.decorations_theme.
enabled = true
# Toutes les tailles de cette section sont en pixels logiques.
# Hauteur de la barre (16 à 64).
height = 28
# Fond ; les couleurs acceptent "#rrggbb" ou "#rrggbbaa" (alpha).
background = "#141414"
# Reflet : liseré clair en haut et léger dégradé, de 0.0 (plat) à 1.0.
gloss = 0.1
# Trait de 1 px sous la barre.
separator_color = "#000000"
title_color = "#d8d8d8"
# Marge à gauche et à droite, espace entre les boutons.
padding = 6
spacing = 4
# Marge invisible sur le pourtour de la fenêtre qui la redimensionne (0 à 16).
resize_border = 6
# Côté des icônes Material des boutons (8 à 32).
icon_size = 14
# Bouton réglages : éditeur du fichier de configuration, avec ses arguments ;
# guillemets doubles autour d'un chemin qui contient des espaces.
# Vide : $VISUAL, puis $EDITOR (un éditeur de terminal comme vim ou nano y est
# ignoré : détaché, il ne s'ouvrirait pas), puis l'ouvreur du bureau
# (xdg-open, open, start).
editor = "code"
# Bouton dossier : explorateur ouvert sur le dossier courant du panneau actif.
# Vide : l'ouvreur du bureau.
file_manager = ""

# Style commun des boutons ; chaque bouton peut le surcharger ci-dessous.
[titlebar.button]
# Côté du bouton (8 à height).
size = 22
background = "#00000000"
border_color = "#00000000"
# Largeur de la bordure (0 à 4) et rayon des coins (0 à 32 ; ≥ size/2 : disque).
border_width = 0
radius = 5
icon_color = "#bdbdbd"
# Au survol.
hover_background = "#ffffff1a"
hover_border_color = "#00000000"
hover_icon_color = "#ffffff"

# Boutons, de gauche à droite : settings, color, folder, font_smaller,
# font_bigger, puis minimize, maximize, close. Chaque table accepte visible et
# les clés de [titlebar.button].
[titlebar.buttons.settings]
visible = true

[titlebar.buttons.color]
visible = true

[titlebar.buttons.folder]
visible = true

# Police du panneau actif, un point par clic (comme decrease_font_size et
# increase_font_size).
[titlebar.buttons.font_smaller]
visible = true

[titlebar.buttons.font_bigger]
visible = true

# Les trois boutons de fenêtre ont un préréglage : pastille ronde (size = 14,
# radius = 7, border_width = 1, border_color = "#00000099"), fond jaune
# "#f6bd3b" / vert "#3dc84f" / rouge "#ff5f57" conservé au survol, icône
# invisible ("#00000000") sauf au survol ("#111111"). Toute clé écrite ici
# remplace la valeur du préréglage.
[titlebar.buttons.minimize]
visible = true

[titlebar.buttons.maximize]
visible = true

[titlebar.buttons.close]
visible = true

[tabs]
# Position de la barre d'onglets : "top", "bottom" ou "hidden".
position = "top"
# Nombre d'onglets à partir duquel la barre s'affiche.
min_tabs = 1
# Bouton de fermeture cliquable sur chaque onglet.
close_button = true
# Gabarit du titre : {index} et {title} sont remplacés.
title_template = "{index}: {title}"

# Cellules vides de chaque côté du titre (0 à 8).
padding_horizontal = 1
# Pixels au-dessus et au-dessous du titre : règle la hauteur de la barre (0 à 32).
padding_vertical = 2
# Pixels entre deux onglets (0 à 64).
spacing = 0

[tabs.colors]
# Couleurs des onglets ; décommenter pour remplacer celles tirées de la palette.
# bar_background = "#1e1e2e"
# active_background = "#1e1e2e"
# active_foreground = "#cdd6f4"
# inactive_background = "#45475a"
# inactive_foreground = "#bac2de"
# Une couleur vive de la palette tirée au sort pour chaque onglet ; le texte
# prend automatiquement une couleur lisible dessus.
random = false

[tabs.close_button_style]
foreground = "#ffffff"
background = "#d32f2f"
hover_foreground = "#ffffff"
hover_background = "#ef5350"

[splits]
# Barre entre les panneaux d'un onglet divisé ; false = panneaux bord à bord.
border = true
# Épaisseur de la barre en pixels (1 à 32).
width = 2
# Couleur de la barre ; par défaut la couleur 8 de la palette.
# color = "#585b70"
# Une couleur vive de la palette tirée au sort pour chaque division.
random_colors = false

[links]
# Geste qui ouvre un lien (OSC 8 des programmes comme `ls --hyperlink`) dans
# le navigateur par défaut : "ctrl" (ctrl+clic) ou "plain" (clic simple).
click = "ctrl"
# Schémas d'URL reconnus et ouverts ; tout autre lien reste du texte.
schemes = ["http", "https", "file", "mailto", "ftp", "ssh", "git"]

[spellcheck]
# Infobulle de correction au survol d'un mot souligné (LanguageTool local,
# celui que lance le mod ortho de Claude Code) ; un clic applique la suggestion.
enabled = true
# Racine du serveur LanguageTool interrogé.
url = "http://127.0.0.1:8099"

[colors]
# Thème Catppuccin Mocha.
foreground = "#cdd6f4"
background = "#1e1e2e"
cursor = "#f5e0dc"
selection_background = "#45475a"
# Les 16 couleurs ANSI : 0–7 normales, 8–15 vives.
palette = [
  "#45475a", "#f38ba8", "#a6e3a1", "#f9e2af", "#89b4fa", "#f5c2e7", "#94e2d5", "#bac2de",
  "#585b70", "#f38ba8", "#a6e3a1", "#f9e2af", "#89b4fa", "#f5c2e7", "#94e2d5", "#a6adc8",
]
# Contraste minimal entre un texte et son fond (rapport WCAG) : un texte trop
# proche de son fond, atténué ou gris, est éclairci ou assombri jusqu'à
# l'atteindre, en tenant compte de la transparence de la fenêtre. 1.0 désactive
# la correction, 21.0 force le noir ou le blanc.
minimum_contrast = 3.0

[keys]
# Les raccourcis ci-dessous sont ceux par défaut ; en ajouter en surcharge
# un existant, et "none" délie une combinaison.
# Actions sans paramètre : "new_tab", "close_tab", "next_tab", "prev_tab",
# "close_window", "toggle_zoom", "rotate", "copy", "paste", "scroll_to_bottom",
# "reload_config", "rename_tab", "increase_font_size", "decrease_font_size",
# "reset_font_size", "minimize_window", "toggle_maximize", "open_config",
# "open_cwd", "rename_window", "pick_titlebar_color", "none".
# Touches de ponctuation : "plus", "minus", "equal".
# Actions à paramètre : { split = "horizontal" | "vertical" },
# { focus = "left" | "right" | "up" | "down" },
# { resize = "narrower" | "wider" | "taller" | "shorter" },
# { opacity = +0.05 }, { go_to_tab = 3 }, { scroll_lines = -3 }, { scroll_pages = 1 }.
"ctrl+shift+t" = "new_tab"
"ctrl+shift+q" = "close_tab"
"ctrl+shift+w" = "close_window"
"ctrl+shift+right" = "next_tab"
"ctrl+shift+left" = "prev_tab"
"ctrl+tab" = "next_tab"
"ctrl+shift+tab" = "prev_tab"
"alt+1" = { go_to_tab = 1 }
"alt+2" = { go_to_tab = 2 }
"alt+3" = { go_to_tab = 3 }
"alt+4" = { go_to_tab = 4 }
"alt+5" = { go_to_tab = 5 }
"ctrl+shift+o" = { split = "horizontal" }
"ctrl+shift+e" = { split = "vertical" }
"shift+left" = { focus = "left" }
"shift+right" = { focus = "right" }
"shift+up" = { focus = "up" }
"shift+down" = { focus = "down" }
"ctrl+left" = { resize = "narrower" }
"ctrl+right" = { resize = "wider" }
"ctrl+up" = { resize = "taller" }
"ctrl+down" = { resize = "shorter" }
"ctrl+shift+z" = "toggle_zoom"
"ctrl+shift+r" = "rotate"
"ctrl+shift+c" = "copy"
"ctrl+shift+v" = "paste"
"shift+page_up" = { scroll_pages = 1 }
"shift+page_down" = { scroll_pages = -1 }
"ctrl+shift+end" = "scroll_to_bottom"
"ctrl+shift+f5" = "reload_config"
"ctrl+shift+alt+t" = "rename_tab"
"ctrl+shift+alt+w" = "rename_window"
"ctrl+plus" = "increase_font_size"
"ctrl+shift+plus" = "increase_font_size"
"ctrl+equal" = "increase_font_size"
"ctrl+minus" = "decrease_font_size"
"ctrl+0" = "reset_font_size"
"ctrl+shift+0" = "reset_font_size"
"###;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn example_file_parses_to_the_defaults() {
        let parsed = Config::from_str(DEFAULT_TOML).unwrap();
        assert_eq!(
            parsed,
            Config::default(),
            "chaque valeur de l'exemple doit être un défaut"
        );
    }

    #[test]
    fn example_file_is_published_in_docs() {
        let published = include_str!("../../../docs/rustty.example.toml");
        assert_eq!(
            published, DEFAULT_TOML,
            "régénérer docs/rustty.example.toml depuis DEFAULT_TOML"
        );
    }

    #[test]
    fn every_section_and_key_is_documented() {
        for key in [
            "[font]",
            "family",
            "size",
            "bold_is_bright",
            "[window]",
            "opacity",
            "padding",
            "scrollback_lines",
            "confirm_close_with_running_children",
            "osc52_clipboard",
            "decorations_theme",
            "[titlebar]",
            "enabled",
            "gloss",
            "separator_color",
            "title_color",
            "resize_border",
            "[titlebar.button]",
            "hover_icon_color",
            "[titlebar.buttons.close]",
            "[titlebar.buttons.font_smaller]",
            "[titlebar.buttons.font_bigger]",
            "[tabs]",
            "position",
            "min_tabs",
            "close_button",
            "title_template",
            "[tabs.close_button_style]",
            "hover_background",
            "[colors]",
            "palette",
            "minimum_contrast",
            "[keys]",
            "[splits]",
            "random_colors",
            "padding_horizontal",
            "padding_vertical",
            "spacing",
            "[tabs.colors]",
            "[links]",
            "click",
            "schemes",
            "[spellcheck]",
            "enabled",
            "url",
            "rename_tab",
            "increase_font_size",
            "minimize_window",
            "toggle_maximize",
            "icon_size",
            "editor",
            "file_manager",
            "open_config",
            "open_cwd",
            "rename_window",
            "pick_titlebar_color",
        ] {
            assert!(DEFAULT_TOML.contains(key), "{key} absent de l'exemple");
        }
    }
}
