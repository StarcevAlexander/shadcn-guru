//! shadcn/ui-style engine: cva variant recipes, the `cn()` class merger and
//! CSS-variable themes.

pub mod theme;
pub mod variants;

pub use theme::{THEME_COLORS, Theme};
pub use variants::{VariantBuilder, cn};
