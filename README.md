# shadcn-guru

**shadcn/ui-style component engine for Rust** — cva-style variant recipes (base classes, variant maps, compound variants, defaults), a `cn()` class merger with tailwind-merge-style conflict resolution, and CSS-variable themes (light/dark derivation, radius, all 19 shadcn color slots). Zero dependencies.

## Install

```toml
[dependencies]
shadcn-guru = "0.1"
```

The crate has no dependencies.

## Variant recipes

```rust
use shadcn_guru::VariantBuilder;

let button = VariantBuilder::new()
    .base("inline-flex items-center rounded-md text-sm")
    .variant("variant", "default", "bg-primary text-primary-foreground")
    .variant("variant", "outline", "border border-input bg-background")
    .variant("size", "lg", "h-11 px-8")
    .compound_variant(&[("variant", "outline"), ("size", "lg")], "shadow-sm")
    .default_variant("variant", "default")
    .default_variant("size", "default");

let class = button.build(&[("variant", "outline"), ("size", "lg")]);
```

Base classes come first, selected variant classes next, matching compound variants last.

## cn()

```rust
use shadcn_guru::cn;

let class = cn(&["px-2".into(), "text-sm".into(), "px-4".into()]);
assert_eq!(class, "text-sm px-4");
```

Duplicates collapse, later classes win conflicts inside the same group (padding, colors, borders, radii, shadows, fonts, sizes, alignment), and non-conflicting groups all survive.

## Themes

```rust
use shadcn_guru::Theme;

let light = Theme::light("0 0% 100%", "222.2 47.4% 11.2%").with_radius("0.75rem");
let dark = Theme::dark_from(&light);
let css = dark.to_css(); // .dark { --background: 224 71% 4%; ... }
```

All 19 shadcn slots are present; dark themes keep primary/ring and flip surfaces and foregrounds.

## What is verified

Unit tests cover `cn` dedup and conflict resolution, defaults and selection overrides, compound variant matching, complete theme slots, CSS scoping per theme kind and dark-derivation invariants.
