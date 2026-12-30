//! Paging and text matching shared by FDA drug lists.
use crate::{Ctx, Outcome, status};
use biomcp_types::{DrugSearch, Paged, Request, Source, StepKind};

pub(super) fn page<T>(
    cx: &Ctx<'_>,
    q: &DrugSearch,
    rows: impl Iterator<Item = T>,
    out: &mut Outcome,
) -> Box<[T]> {
    let rows = rows.collect::<Vec<_>>();
    let total = rows.len() as u64;
    let offset = q.offset();
    let items: Box<_> = rows
        .into_iter()
        .skip(offset as usize)
        .take(q.limit() as usize)
        .collect();
    let returned = items.len() as u32;
    out.page = Some(status::page_info(offset, returned, total));
    if let Some(next) = offset
        .checked_add(returned)
        .filter(|next| returned > 0 && u64::from(*next) < total)
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[q.source().source()],
            Request::SearchDrug(q.at_offset(next)),
            cx.fresh,
        ));
    }
    items
}

#[derive(Default)]
pub(super) struct Longer {
    count: u32,
    words: Vec<String>,
}

impl Longer {
    pub(super) fn matches(&mut self, needle: Option<&str>, cells: &[&str]) -> bool {
        let Some(needle) = needle else { return true };
        let mut words = Vec::new();
        let hit = cells
            .iter()
            .any(|cell| contains(&cell.to_lowercase(), needle, &mut words));
        if !hit && !words.is_empty() {
            self.count += 1;
            for word in words {
                if self.words.len() < 4 && !self.words.contains(&word) {
                    self.words.push(word);
                }
            }
        }
        hit
    }

    pub(super) fn notice(mut self, q: &DrugSearch) -> Option<String> {
        let term = q.query()?;
        let n = self.count;
        let rows = if n == 1 { "row has" } else { "rows have" };
        let more = if self.words.len() > 3 {
            " and others"
        } else {
            ""
        };
        self.words.truncate(3);
        let examples = self.words.join(", ");
        (n > 0).then(|| {
            format!(r#"{n} more {rows} "{term}" only inside a longer word: {examples}{more}."#)
        })
    }
}

fn contains(cell: &str, needle: &str, words: &mut Vec<String>) -> bool {
    cell.match_indices(needle).any(|(start, _)| {
        let boundary = |c: char| !c.is_alphanumeric();
        let before = &cell[..start];
        let prefix = if before.ends_with("tbo-") {
            "tbo-"
        } else {
            before.rsplit(boundary).next().unwrap_or("")
        };
        let after = &cell[start + needle.len()..];
        let suffix = after.split(boundary).next().unwrap_or("");
        // FDA prints "tbo-filgrastime" and "sumatriptaniontophoretic".
        let hit = prefix.is_empty()
            && matches!(
                (needle, suffix),
                (_, "" | "s") | ("tbo-filgrastim", "e") | ("sumatriptan", "iontophoretic")
            );
        if !hit {
            words.push(format!("{prefix}{needle}{suffix}"));
        }
        hit
    })
}

pub(super) fn source(
    source: Source,
    out: &mut Outcome,
    report: biomcp_fetch::LegReport,
    error: Option<biomcp_fetch::RequestError>,
    notice: Option<String>,
) {
    out.local = error.and_then(status::local);
    let mut source = status::source(source, report, error);
    if let Some(page) = out.page.as_ref() {
        source.count = Some(page.total);
        source.retrieved_count = Some(page.returned);
    }
    if let Some(message) = notice {
        source.guide(message);
    }
    out.sources.push(source);
    status::search(out);
}
