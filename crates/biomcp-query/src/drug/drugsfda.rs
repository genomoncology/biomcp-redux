//! Native FDA application discovery; product and submission scope remain separate.
mod applications;
mod approvals;
pub(super) use applications::search;
mod history;
pub(super) use history::{bound_notices, push_page_step, reads, window_omission_notice};
mod history_list;
pub(super) mod history_read;
pub(super) mod history_reply;
pub(super) mod history_search;
#[cfg(test)]
mod history_search_tests;
pub(super) mod history_settle;
mod history_timeline;
mod label_contents;
mod label_plain;
mod label_sections;
#[cfg(test)]
mod label_sections_tests;
pub(super) mod label_text;
mod letter;
mod lookup;
pub(super) use lookup::get;
mod purpose;
use super::empty;
