//! OncoKB without the fetch layer: only the variant annotation reader, for its public conversion.
mod narrative;
mod variant;
mod variant_groups;
mod variant_map;
mod variant_map_support;

pub use variant_map::to_variant;
