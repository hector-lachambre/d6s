//! What every drawing is made of: geometry, texts, icons, colors and the SVG they end up in. Knows nothing of diagrams.

pub mod geometry;
pub mod icons;
#[cfg(not(target_arch = "wasm32"))]
pub mod png;
pub mod svg;
pub mod text;
pub mod theme;
