//! Résolution des couleurs : des `Color` abstraites de l'émulation vers des
//! `Rgba` concrètes, selon la palette de la configuration.

use std::sync::LazyLock;

use rustty_config::{Colors, Rgb, Rgba8};
use rustty_vt::{Attrs, Color, Style};

/// Couleur flottante non pré-multipliée, composantes dans [0, 1].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_rgb(rgb: Rgb) -> Self {
        Self::new(
            f32::from(rgb.r) / 255.0,
            f32::from(rgb.g) / 255.0,
            f32::from(rgb.b) / 255.0,
            1.0,
        )
    }

    pub fn from_rgba8(c: Rgba8) -> Self {
        Self::new(
            f32::from(c.r) / 255.0,
            f32::from(c.g) / 255.0,
            f32::from(c.b) / 255.0,
            f32::from(c.a) / 255.0,
        )
    }

    /// Rapproche chaque composante de couleur du blanc, pas l'alpha.
    pub fn lighten(self, amount: f32) -> Self {
        let up = |c: f32| c + (1.0 - c) * amount;
        Self::new(up(self.r), up(self.g), up(self.b), self.a)
    }

    pub const fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    pub const fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    pub fn to_u8(self) -> [u8; 4] {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        [q(self.r), q(self.g), q(self.b), q(self.a)]
    }

    /// Luminance relative approchée (coefficients Rec. 709 sur les composantes sRGB).
    pub fn luminance(self) -> f32 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }

    /// Luminance relative au sens du WCAG : composantes sRGB linéarisées.
    pub fn relative_luminance(self) -> f32 {
        0.2126 * to_linear(self.r) + 0.7152 * to_linear(self.g) + 0.0722 * to_linear(self.b)
    }

    /// Assombrit les composantes de couleur, pas l'alpha.
    pub fn dim(self, factor: f32) -> Self {
        Self::new(self.r * factor, self.g * factor, self.b * factor, self.a)
    }
}

/// sRGB → lumière linéaire, tabulé sur 8 bits et interpolé entre deux
/// entrées : appelé pour chaque cellule à chaque image, pas de `powf`.
static LINEAR: LazyLock<[f32; 256]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let c = i as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
});

fn to_linear(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0) * 255.0;
    let i = x as usize;
    let (a, b) = (LINEAR[i], LINEAR[(i + 1).min(255)]);
    a + (b - a) * (x - i as f32)
}

fn to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn contrast_of(l1: f32, l2: f32) -> f32 {
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Rapport de contraste WCAG entre deux couleurs, de 1 (identiques) à 21.
pub fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    contrast_of(a.relative_luminance(), b.relative_luminance())
}

/// `fg` rapproché du blanc ou du noir juste assez pour atteindre le rapport
/// `minimum` sur `bg`, quoi que montre la fenêtre derrière : avec `opacity`
/// < 1 le fond vu est `bg` mêlé à ce qui est derrière, et on prend le pire
/// cas, une page blanche quand le texte s'éclaircit, un fond noir quand il
/// s'assombrit. Mélange en lumière linéaire : la teinte est gardée.
/// Inchangé si le contraste suffit déjà ; `minimum` ≤ 1 désactive.
pub fn ensure_contrast(fg: Rgba, bg: Rgba, minimum: f32, opacity: f32) -> Rgba {
    if minimum <= 1.0 {
        return fg;
    }
    let (lf, lb) = (fg.relative_luminance(), bg.relative_luminance());
    let seen_over = |behind: f32| opacity * lb + (1.0 - opacity) * behind;
    let (lb_dark, lb_light) = (seen_over(0.0), seen_over(1.0));
    if contrast_of(lf, lb_dark) >= minimum && contrast_of(lf, lb_light) >= minimum {
        return fg;
    }
    // Vers le blanc sur un fond sombre, vers le noir sur un fond clair.
    let to_white = contrast_of(1.0, lb) >= contrast_of(0.0, lb);
    let (target, needed) = if to_white {
        (1.0, minimum * (lb_light + 0.05) - 0.05)
    } else {
        (0.0, (lb_dark + 0.05) / minimum - 0.05)
    };
    let span = target - lf;
    let t = if span.abs() < f32::EPSILON {
        1.0
    } else {
        ((needed - lf) / span).clamp(0.0, 1.0)
    };
    let mix = |c: f32| {
        let lin = to_linear(c);
        to_srgb(lin + (target - lin) * t)
    };
    Rgba::new(mix(fg.r), mix(fg.g), mix(fg.b), fg.a)
}

/// Un glyphe dont l'avant-plan doit rester lisible : ni un blanc, ni un
/// élément de dessin (filets, blocs, formes, braille, zone privée des polices
/// à icônes, symboles historiques), souvent voulu de la couleur du fond voisin.
fn is_text(c: char) -> bool {
    !matches!(
        c,
        ' ' | '\0'
            | '\u{2500}'..='\u{25FF}'
            | '\u{2800}'..='\u{28FF}'
            | '\u{E000}'..='\u{F8FF}'
            | '\u{1FB00}'..='\u{1FBFF}'
    )
}

/// Facteur appliqué à l'avant-plan d'une cellule « atténuée » (SGR 2).
pub const DIM_FACTOR: f32 = 0.66;

/// La couleur de texte la plus lisible sur `background` : `dark` sur un fond
/// clair, `light` sur un fond sombre.
pub fn readable_on(background: Rgba, light: Rgba, dark: Rgba) -> Rgba {
    if background.luminance() > 0.5 {
        dark
    } else {
        light
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub foreground: Rgba,
    pub background: Rgba,
    pub cursor: Rgba,
    pub selection: Rgba,
    pub ansi: [Rgba; 16],
    pub bold_is_bright: bool,
    /// Rapport de contraste WCAG garanti au texte (≤ 1 : aucune correction).
    pub minimum_contrast: f32,
    /// Opacité de la fenêtre : ce qui est derrière compte dans le contraste.
    pub opacity: f32,
}

impl Palette {
    pub fn from_config(colors: &Colors, bold_is_bright: bool) -> Self {
        Self {
            foreground: Rgba::from_rgb(colors.foreground),
            background: Rgba::from_rgb(colors.background),
            cursor: Rgba::from_rgb(colors.cursor),
            selection: Rgba::from_rgb(colors.selection_background),
            ansi: colors.palette.map(Rgba::from_rgb),
            bold_is_bright,
            minimum_contrast: colors.minimum_contrast,
            opacity: 1.0,
        }
    }

    pub fn with_opacity(self, opacity: f32) -> Self {
        Self { opacity, ..self }
    }

    /// Couleur concrète ; `default` sert pour `Color::Default` (avant-plan
    /// ou arrière-plan selon l'appelant).
    pub fn resolve(&self, color: Color, default: Rgba) -> Rgba {
        match color {
            Color::Default => default,
            Color::Indexed(n @ 0..=15) => self.ansi[usize::from(n)],
            Color::Indexed(n @ 16..=231) => {
                const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
                let i = usize::from(n - 16);
                Rgba::from_rgb(Rgb::new(LEVELS[i / 36], LEVELS[(i / 6) % 6], LEVELS[i % 6]))
            }
            Color::Indexed(n) => {
                let v = 8 + 10 * (n - 232);
                Rgba::from_rgb(Rgb::new(v, v, v))
            }
            Color::Rgb(r, g, b) => Rgba::from_rgb(Rgb::new(r, g, b)),
        }
    }

    /// Avant-plan et arrière-plan effectifs d'une cellule, attributs appliqués.
    pub fn cell_colors(&self, style: &Style) -> (Rgba, Rgba) {
        let attrs = style.attrs;
        let fg_color = match style.fg {
            Color::Indexed(n @ 0..=7) if self.bold_is_bright && attrs.contains(Attrs::BOLD) => {
                Color::Indexed(n + 8)
            }
            other => other,
        };
        let mut fg = self.resolve(fg_color, self.foreground);
        let mut bg = self.resolve(style.bg, self.background);
        if attrs.contains(Attrs::INVERSE) {
            std::mem::swap(&mut fg, &mut bg);
        }
        if attrs.contains(Attrs::DIM) {
            fg = fg.dim(DIM_FACTOR);
        }
        if attrs.contains(Attrs::HIDDEN) {
            fg = bg;
        }
        (fg, bg)
    }

    /// Couleurs d'une cellule à lire : celles de `cell_colors`, l'avant-plan
    /// remonté au contraste minimal quand `c` est du texte. Le texte caché
    /// et les glyphes de dessin gardent leurs couleurs.
    pub fn text_colors(&self, c: char, style: &Style) -> (Rgba, Rgba) {
        let (fg, bg) = self.cell_colors(style);
        if self.minimum_contrast <= 1.0 || style.attrs.contains(Attrs::HIDDEN) || !is_text(c) {
            return (fg, bg);
        }
        (
            ensure_contrast(fg, bg, self.minimum_contrast, self.opacity),
            bg,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_rgba8_and_lighten() {
        let c = Rgba::from_rgba8(rustty_config::Rgba8::new(255, 0, 0, 128));
        assert!((c.r - 1.0).abs() < 1e-6 && c.g == 0.0 && (c.a - 128.0 / 255.0).abs() < 1e-6);
        let l = Rgba::new(0.0, 0.5, 1.0, 0.3).lighten(0.5);
        assert_eq!(l, Rgba::new(0.5, 0.75, 1.0, 0.3));
    }

    #[test]
    fn luminance_of_black_white_and_green() {
        assert_eq!(Rgba::new(0.0, 0.0, 0.0, 1.0).luminance(), 0.0);
        assert!((Rgba::new(1.0, 1.0, 1.0, 1.0).luminance() - 1.0).abs() < 1e-6);
        assert!((Rgba::new(0.0, 1.0, 0.0, 1.0).luminance() - 0.7152).abs() < 1e-6);
    }

    #[test]
    fn readable_on_picks_the_contrasting_text() {
        let (light, dark) = (Rgba::new(1.0, 1.0, 1.0, 1.0), Rgba::new(0.0, 0.0, 0.0, 1.0));
        assert_eq!(
            readable_on(Rgba::new(0.9, 0.9, 0.7, 1.0), light, dark),
            dark
        );
        assert_eq!(
            readable_on(Rgba::new(0.1, 0.1, 0.2, 1.0), light, dark),
            light
        );
    }
    use rustty_config::Colors;
    use rustty_vt::{Attrs, Color, Style};

    fn palette() -> Palette {
        Palette::from_config(&Colors::default(), false)
    }

    #[test]
    fn rgba_conversions() {
        let c = Rgba::from_rgb(Rgb::new(255, 0, 128));
        assert_eq!(c.to_array(), [1.0, 0.0, 128.0 / 255.0, 1.0]);
        assert_eq!(c.to_u8(), [255, 0, 128, 255]);
        assert_eq!(c.with_alpha(0.5).a, 0.5);
        assert_eq!(c.dim(0.5).to_u8(), [128, 0, 64, 255]);
    }

    #[test]
    fn default_colors_come_from_config() {
        let p = palette();
        assert_eq!(p.background.to_u8(), [0x1e, 0x1e, 0x2e, 255]);
        assert_eq!(p.ansi[1].to_u8(), [0xf3, 0x8b, 0xa8, 255]);
        assert_eq!(p.resolve(Color::Default, p.foreground), p.foreground);
        assert_eq!(p.resolve(Color::Indexed(1), p.foreground), p.ansi[1]);
    }

    #[test]
    fn cube_and_grayscale_indices() {
        let p = palette();
        assert_eq!(
            p.resolve(Color::Indexed(16), p.foreground).to_u8(),
            [0, 0, 0, 255]
        );
        assert_eq!(
            p.resolve(Color::Indexed(231), p.foreground).to_u8(),
            [255, 255, 255, 255]
        );
        assert_eq!(
            p.resolve(Color::Indexed(196), p.foreground).to_u8(),
            [255, 0, 0, 255],
            "16 + 36*5 = rouge pur"
        );
        assert_eq!(
            p.resolve(Color::Indexed(232), p.foreground).to_u8(),
            [8, 8, 8, 255]
        );
        assert_eq!(
            p.resolve(Color::Indexed(255), p.foreground).to_u8(),
            [238, 238, 238, 255]
        );
        assert_eq!(
            p.resolve(Color::Rgb(1, 2, 3), p.foreground).to_u8(),
            [1, 2, 3, 255]
        );
    }

    #[test]
    fn cell_colors_apply_inverse_dim_hidden_and_bold_is_bright() {
        let mut p = palette();
        let plain = Style {
            fg: Color::Indexed(1),
            bg: Color::Indexed(4),
            attrs: Attrs::empty(),
        };
        assert_eq!(p.cell_colors(&plain), (p.ansi[1], p.ansi[4]));
        let inverse = Style {
            attrs: Attrs::INVERSE,
            ..plain
        };
        assert_eq!(p.cell_colors(&inverse), (p.ansi[4], p.ansi[1]));
        let hidden = Style {
            attrs: Attrs::HIDDEN,
            ..plain
        };
        assert_eq!(p.cell_colors(&hidden), (p.ansi[4], p.ansi[4]));
        let dim = Style {
            fg: Color::Rgb(100, 100, 100),
            attrs: Attrs::DIM,
            ..plain
        };
        assert_eq!(p.cell_colors(&dim).0.to_u8(), [66, 66, 66, 255]);
        let bold = Style {
            attrs: Attrs::BOLD,
            ..plain
        };
        assert_eq!(
            p.cell_colors(&bold).0,
            p.ansi[1],
            "sans bold_is_bright, le gras ne change pas la couleur"
        );
        p.bold_is_bright = true;
        assert_eq!(p.cell_colors(&bold).0, p.ansi[9]);
        let bold_rgb = Style {
            fg: Color::Rgb(1, 2, 3),
            attrs: Attrs::BOLD,
            ..plain
        };
        assert_eq!(
            p.cell_colors(&bold_rgb).0.to_u8(),
            [1, 2, 3, 255],
            "seules les couleurs 0–7 s'éclaircissent"
        );
    }

    #[test]
    fn relative_luminance_linearises_srgb() {
        assert_eq!(Rgba::new(0.0, 0.0, 0.0, 1.0).relative_luminance(), 0.0);
        assert!((Rgba::new(1.0, 1.0, 1.0, 1.0).relative_luminance() - 1.0).abs() < 1e-3);
        // #808080 vaut 0,216 en lumière linéaire, pas 0,5.
        let grey = Rgba::from_rgb(Rgb::new(128, 128, 128)).relative_luminance();
        assert!((grey - 0.2158).abs() < 2e-3, "{grey}");
    }

    #[test]
    fn contrast_ratio_is_symmetric_and_spans_1_to_21() {
        let (w, k) = (Rgba::new(1.0, 1.0, 1.0, 1.0), Rgba::new(0.0, 0.0, 0.0, 1.0));
        assert!((contrast_ratio(w, k) - 21.0).abs() < 1e-2);
        assert!((contrast_ratio(k, w) - 21.0).abs() < 1e-2);
        assert!((contrast_ratio(w, w) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn ensure_contrast_leaves_a_readable_text_alone() {
        let p = palette();
        assert_eq!(
            ensure_contrast(p.foreground, p.background, 3.0, 1.0),
            p.foreground
        );
    }

    #[test]
    fn ensure_contrast_lightens_a_dark_grey_on_a_dark_background_just_enough() {
        let p = palette();
        let grey = p.ansi[8]; // #585b70 : à peine 2,2 sur le fond
        let fixed = ensure_contrast(grey, p.background, 3.0, 1.0);
        let ratio = contrast_ratio(fixed, p.background);
        assert!((3.0..3.1).contains(&ratio), "{ratio}");
        assert!(fixed.relative_luminance() > grey.relative_luminance());
        assert!(
            fixed.b > fixed.r && fixed.b > fixed.g,
            "la teinte est gardée"
        );
        assert_eq!(fixed.a, grey.a);
    }

    #[test]
    fn ensure_contrast_accounts_for_what_shows_through_a_translucent_window() {
        let p = palette();
        let grey = p.ansi[8];
        let opaque = ensure_contrast(grey, p.background, 3.0, 1.0);
        let translucent = ensure_contrast(grey, p.background, 3.0, 0.9);
        assert!(translucent.relative_luminance() > opaque.relative_luminance());
        // Lisible même sur une page blanche vue à travers 10 % de fenêtre.
        let seen = 0.9 * p.background.relative_luminance() + 0.1;
        let ratio = (translucent.relative_luminance() + 0.05) / (seen + 0.05);
        assert!(ratio >= 2.99, "{ratio}");
    }

    #[test]
    fn ensure_contrast_darkens_text_on_a_light_background() {
        let bg = Rgba::from_rgb(Rgb::new(0xf0, 0xf0, 0xf0));
        let fg = Rgba::from_rgb(Rgb::new(0xa0, 0xa0, 0xa0));
        let fixed = ensure_contrast(fg, bg, 3.0, 1.0);
        assert!(fixed.relative_luminance() < fg.relative_luminance());
        assert!(contrast_ratio(fixed, bg) >= 2.99);
    }

    #[test]
    fn ensure_contrast_clamps_to_black_or_white_when_out_of_reach() {
        let grey = Rgba::from_rgb(Rgb::new(0x80, 0x80, 0x80));
        assert_eq!(
            ensure_contrast(grey, grey, 21.0, 1.0).to_u8(),
            [0, 0, 0, 255]
        );
        let dark = palette().background;
        assert_eq!(
            ensure_contrast(dark, dark, 21.0, 1.0).to_u8(),
            [255, 255, 255, 255]
        );
    }

    #[test]
    fn text_colors_fix_dim_and_grey_text_but_not_hidden_text_or_drawing_glyphs() {
        let mut p = palette();
        assert_eq!(p.minimum_contrast, 3.0, "lu dans [colors]");
        let grey = Style {
            fg: Color::Indexed(8),
            bg: Color::Default,
            attrs: Attrs::empty(),
        };
        let (fg, bg) = p.text_colors('a', &grey);
        assert_eq!(bg, p.background);
        assert_ne!(fg, p.ansi[8]);
        assert!(contrast_ratio(fg, p.background) >= 2.99);
        let dim = Style {
            fg: Color::Rgb(0x40, 0x40, 0x40),
            attrs: Attrs::DIM,
            ..grey
        };
        assert!(contrast_ratio(p.text_colors('a', &dim).0, p.background) >= 2.99);
        let hidden = Style {
            attrs: Attrs::HIDDEN,
            ..grey
        };
        assert_eq!(
            p.text_colors('a', &hidden),
            (p.background, p.background),
            "un texte caché reste caché"
        );
        for c in ['▀', '─', '⣿', '\u{e0b0}', '\u{1fb00}', ' '] {
            assert_eq!(
                p.text_colors(c, &grey).0,
                p.ansi[8],
                "{c:?} garde sa couleur"
            );
        }
        p.minimum_contrast = 1.0;
        assert_eq!(p.text_colors('a', &grey).0, p.ansi[8], "1.0 désactive");
    }

    #[test]
    fn palette_opacity_feeds_the_contrast_check() {
        let grey = Style {
            fg: Color::Indexed(8),
            bg: Color::Default,
            attrs: Attrs::empty(),
        };
        let opaque = palette().text_colors('a', &grey).0;
        let seen = palette().with_opacity(0.9).text_colors('a', &grey).0;
        assert!(seen.relative_luminance() > opaque.relative_luminance());
    }
}
