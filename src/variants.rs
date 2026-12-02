use std::collections::BTreeMap;

/// One cva-style component recipe: a base class list plus per-variant
/// options, compound variants and default selections.
#[derive(Debug, Clone, Default)]
pub struct VariantBuilder {
    base: Vec<String>,
    variants: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    compound: Vec<CompoundVariant>,
    defaults: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
struct CompoundVariant {
    when: Vec<(String, String)>,
    classes: Vec<String>,
}

impl VariantBuilder {
    /// Creates an empty builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds always-on base classes.
    pub fn base(mut self, classes: &str) -> Self {
        self.base.extend(split_classes(classes));
        self
    }

    /// Registers classes for one value of one variant.
    pub fn variant(mut self, name: &str, value: &str, classes: &str) -> Self {
        self.variants
            .entry(name.to_string())
            .or_default()
            .insert(value.to_string(), split_classes(classes));
        self
    }

    /// Registers classes applied when all `(variant, value)` pairs match.
    pub fn compound_variant(mut self, when: &[(&str, &str)], classes: &str) -> Self {
        self.compound.push(CompoundVariant {
            when: when
                .iter()
                .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
                .collect(),
            classes: split_classes(classes),
        });
        self
    }

    /// Sets the default value of a variant, applied when unset.
    pub fn default_variant(mut self, name: &str, value: &str) -> Self {
        self.defaults.insert(name.to_string(), value.to_string());
        self
    }

    /// Resolves the final class string for the requested variant values,
    /// falling back to defaults, applying base classes first, variant
    /// classes second and matching compound variants last.
    pub fn build(&self, selections: &[(&str, &str)]) -> String {
        let mut chosen: BTreeMap<String, String> = self.defaults.clone();
        for (name, value) in selections {
            chosen.insert((*name).to_string(), (*value).to_string());
        }
        let mut classes: Vec<String> = self.base.clone();
        for (name, value) in &chosen {
            if let Some(map) = self.variants.get(name)
                && let Some(list) = map.get(value)
            {
                classes.extend(list.iter().cloned());
            }
        }
        for compound in &self.compound {
            if compound
                .when
                .iter()
                .all(|(name, value)| chosen.get(name).is_some_and(|got| got == value))
            {
                classes.extend(compound.classes.iter().cloned());
            }
        }
        cn(&classes)
    }
}

fn split_classes(raw: &str) -> Vec<String> {
    raw.split_whitespace().map(str::to_string).collect()
}

/// Class-group prefixes used by [`cn`] for conflict resolution: a later
/// class in the same group replaces an earlier one, all others are kept.
const CONFLICT_GROUPS: &[&[&str]] = &[
    &["px-", "pl-", "pr-"],
    &["py-", "pt-", "pb-"],
    &["p-"],
    &["text-"],
    &["bg-"],
    &["border-"],
    &["rounded-"],
    &["shadow-"],
    &["font-"],
    &["w-"],
    &["h-"],
    &["gap-"],
    &["justify-"],
    &["items-"],
];

fn class_group(class: &str) -> Option<usize> {
    CONFLICT_GROUPS
        .iter()
        .enumerate()
        .find(|(_, group)| group.iter().any(|prefix| class.starts_with(prefix)))
        .map(|(index, _)| index)
}

/// The shadcn `cn()` primitive: joins whitespace-separated classes, dropping
/// duplicates and letting later classes win conflicts inside the same group
/// (spacing, colors, borders, radii, shadows, fonts, sizes and alignment).
pub fn cn(classes: &[String]) -> String {
    let mut kept: Vec<String> = Vec::new();
    let mut seen_groups: Vec<usize> = Vec::new();
    for class in classes {
        if kept.iter().any(|existing| existing == class) {
            continue;
        }
        if let Some(group) = class_group(class) {
            if seen_groups.contains(&group) {
                kept.retain(|existing| {
                    class_group(existing).is_none_or(|existing_group| existing_group != group)
                });
            } else {
                seen_groups.push(group);
            }
        }
        kept.push(class.clone());
    }
    kept.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cn_deduplicates_and_keeps_order() {
        let classes: Vec<String> = ["a", "b", "a", "c"].iter().map(|s| s.to_string()).collect();
        assert_eq!(cn(&classes), "a b c");
    }

    #[test]
    fn cn_resolves_conflicts_late_wins() {
        let classes: Vec<String> = ["px-2", "text-sm", "px-4"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(cn(&classes), "text-sm px-4");
        let classes: Vec<String> = ["bg-red-500", "text-white", "bg-blue-500"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(cn(&classes), "text-white bg-blue-500");
    }

    #[test]
    fn cn_keeps_nonconflicting_groups() {
        let classes: Vec<String> = ["px-2", "text-sm", "py-1"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(cn(&classes), "px-2 text-sm py-1");
    }

    fn button_builder() -> VariantBuilder {
        VariantBuilder::new()
            .base("inline-flex items-center rounded-md text-sm font-medium")
            .variant("variant", "default", "bg-primary text-primary-foreground")
            .variant("variant", "destructive", "bg-destructive text-white")
            .variant("variant", "outline", "border border-input bg-background")
            .variant("size", "default", "h-10 px-4 py-2")
            .variant("size", "sm", "h-9 px-3")
            .variant("size", "lg", "h-11 px-8")
            .compound_variant(
                &[("variant", "outline"), ("size", "lg")],
                "text-lg shadow-sm",
            )
            .default_variant("variant", "default")
            .default_variant("size", "default")
    }

    #[test]
    fn defaults_apply_when_unset() {
        let button = button_builder();
        let out = button.build(&[]);
        assert!(out.contains("bg-primary"));
        assert!(out.contains("h-10 px-4 py-2"));
        assert!(!out.contains("border-input"));
    }

    #[test]
    fn selections_override_defaults() {
        let button = button_builder();
        let out = button.build(&[("variant", "destructive"), ("size", "lg")]);
        assert!(out.contains("bg-destructive"));
        assert!(out.contains("h-11 px-8"));
        assert!(!out.contains("bg-primary"));
    }

    #[test]
    fn compound_variants_fire_on_all_match() {
        let button = button_builder();
        let matching = button.build(&[("variant", "outline"), ("size", "lg")]);
        assert!(matching.contains("text-lg shadow-sm"));
        let not_matching = button.build(&[("variant", "outline"), ("size", "sm")]);
        assert!(!not_matching.contains("shadow-sm"));
    }

    #[test]
    fn base_and_variant_conflict_resolves_variant_last() {
        let builder = VariantBuilder::new()
            .base("px-2 text-neutral")
            .variant("wide", "yes", "px-8");
        let out = builder.build(&[("wide", "yes")]);
        assert!(out.contains("px-8"));
        assert!(!out.contains("px-2"));
        assert!(out.contains("text-neutral"));
    }
}
