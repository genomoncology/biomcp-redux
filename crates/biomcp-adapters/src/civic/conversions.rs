//! CIViC without the fetch layer: only the molecular-profile reader, for its public conversion.
mod convert;
mod member_raw;
mod variant_subject;

pub use convert::to_profiles;
