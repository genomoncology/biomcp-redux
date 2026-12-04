//! Record-owned permissions shared by article adapters and retained replies.
mod policy;
pub(crate) mod pubmed;
pub use policy::{
    item_unchecked, return_unchecked, take_unchecked, text_unchecked, text_withheld,
    unchecked_notice,
};
pub(crate) use policy::{parse_pmid, permitted, unchecked, withheld, withheld_item};
fetch! {
mod abstracts;
mod lookup;
mod pubmed_book;
#[cfg(test)]
#[path = "article_rights/pubmed_book_tests.rs"]
mod pubmed_book_tests;
pub(crate) mod pubtator;
pub(crate) mod semantic;
pub use lookup::{Licenses, licenses};
pub(crate) use policy::{europepmc, litsense};
use policy::{is_abstract, pmid};
pub use policy::{items, snapshot};
}
