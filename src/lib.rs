#![deny(missing_docs)]

//! shadcn/ui-style engine: cva variant recipes, the `cn()` class merger and
//! CSS-variable themes.

/// CSS-variable themes.
pub mod theme;
/// cva variant recipes and the class merger.
pub mod variants;

pub use theme::{THEME_COLORS, Theme};
pub use variants::{VariantBuilder, cn};
