//! Rendu GPU : transforme un `Snapshot` de `rustty-vt` et le chrome de
//! l'interface en passes wgpu. Testé hors écran, sans fenêtre.

pub mod color;

pub use color::{Palette, Rgba, readable_on};
pub mod font;

pub use font::{
    CellMetrics, FaceData, FontError, FontSet, GlyphBitmap, GlyphRef, IconFace, Rasterizer,
    Variant, glyphs as icons,
};
pub mod builtin;

pub use builtin::{builtin_glyph, is_builtin};
pub mod atlas;

pub use atlas::{AtlasPacker, AtlasRegion, DEFAULT_ATLAS_SIZE, atlas_size_for};
pub mod gpu;

pub use gpu::{GpuContext, GpuError, OFFSCREEN_FORMAT, Offscreen, clear};
pub mod pipeline;

pub use pipeline::blur::{Blur, VEIL};
pub use pipeline::common::{GlobalsBinding, InstanceBuffer};
pub use pipeline::glyph::{AtlasTexture, GlyphInstance, GlyphPipeline};
pub use pipeline::image::{ImageInstance, ImagePipeline, ImageStaging, ImageTextures};
pub use pipeline::quad::{QuadInstance, QuadPipeline, QuadStyle};
pub mod frame;
pub mod grid;
pub mod images;

pub use frame::{
    CellRange, Chrome, ChromeIcon, ChromeQuad, ChromeShape, ChromeText, Frame, PaneFrame, PixelRect,
};
pub use grid::{
    CURSOR_BAR_WIDTH, GlyphRequest, GridGeometry, PaneInstances, grid_geometry, pane_instances,
};
pub use images::{ImageDraw, pane_images};
pub mod renderer;

pub use renderer::Renderer;
pub mod chrome;

pub use chrome::{
    ButtonLook, DIALOG_HOVER_LIGHTEN, DIALOG_MAX_CELLS, DIALOG_MIN_CELLS, DIALOG_ROW_PAD,
    DialogButton, DialogLayout, DialogSpec, HoverTarget, INACTIVE_ACCENT_DIM, PaneHeaderSpec,
    TAB_BAR_PADDING, TabBarLayout, TabBarStyle, TabRect, TabSpec, TitleBarLayout, TitleBarState,
    TitleBarStyle, TitleTarget, dialog_chrome, layout_dialog, layout_tab_bar, layout_title_bar,
    pane_header_chrome, pane_header_close_rect, tab_bar_chrome, tab_bar_height, title_bar_chrome,
    title_bar_height,
};
