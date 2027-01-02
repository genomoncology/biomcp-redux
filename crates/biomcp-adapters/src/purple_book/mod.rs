//! Dated FDA Purple Book snapshots from bundled public data or manual CSV imports.
mod dates;
pub(crate) mod decl;
mod decode;
mod licence;
pub use licence::{
    CberProduct, LabelNames, cber_products, cited, label_names, licences_named, products_with_name,
};
mod notice;
mod products;
pub use products::summarize;
mod read;
mod record;
pub use record::to_presentations;
mod snapshot;
mod stored;
pub use notice::unavailable_notice;
pub use read::SPEC;
pub use read::{SnapshotSearch, reference_products, search, search_with_ingredients, sync_file};
