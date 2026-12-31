//! A long list of drugs, cut into pages that every app passes on whole. The first words of a page
//! say where it stands and how to go on.
use biodata::Text;
use biomcp_types::{PageInfo, Problem, Source};
use serde::Serialize;
use sha2::{Digest, Sha256};

/// Most characters of a reply. Some apps cut a longer one in the middle: replies of 27,000 to
/// 32,000 characters arrived as 20,600 (measured 2026-12-28).
const REPLY: usize = 18_000;
/// Characters kept for what the page itself adds: its place, the next call and field names.
const FRAME: usize = 1_200;

/// The most that a page holds.
#[derive(Clone, Copy)]
struct Room {
    characters: usize,
    rows: usize,
}

/// The page that a token opens.
pub(crate) struct SizedPage<R> {
    pub rows: Box<[R]>,
    pub info: PageInfo,
    /// Which page this is and, when there is more, the next call.
    pub place: String,
    /// The token of the next page.
    pub next: Option<Text>,
}

/// Cut the page that `token` opens, or the first. A token of a list that has changed since opens
/// none. `frame` is what the reply holds beside the rows, in characters, and `limit` the most rows that
/// the caller wants.
pub(crate) fn cut<R: Serialize>(
    rows: Vec<R>,
    name: impl Fn(&R) -> Option<&str>,
    (frame, none): (usize, &str),
    (limit, token): (Option<u32>, Option<&Text>),
    (source, problems): (Source, &mut Vec<Problem>),
) -> Option<SizedPage<R>> {
    let sizes: Vec<_> = rows.iter().map(|row| characters(row) + 1).collect();
    let total = rows.len();
    let room = Room {
        characters: REPLY.saturating_sub(FRAME + frame),
        rows: limit.map_or(usize::MAX, |limit| limit as usize),
    };
    let mark = mark(rows.iter().filter_map(name));
    let from = match token {
        Some(token) => (0..total).find(|from| token.as_str() == opens(*from, &mark))?,
        None => 0,
    };
    let to = from + fitting(&sizes, from, room);
    let next = (to < total)
        .then(|| Text::new(&opens(to, &mark)))
        .and_then(|token| crate::next::checked(token, source, problems));
    // A cached source states itself in a few characters more, so an earlier reply can have
    // cut its pages a row away from these.
    let number = starts(&sizes, 0, room)
        .enumerate()
        .min_by_key(|(_, start)| start.abs_diff(from))
        .map_or(1, |(before, _)| before + 1);
    let pages = number + starts(&sizes, to, room).count();
    let place = if total == 0 {
        none.into()
    } else {
        place((number, pages), (from, to, total), next.as_ref())
    };
    Some(SizedPage {
        rows: rows.into_iter().skip(from).take(to - from).collect(),
        info: PageInfo {
            offset: count(from),
            returned: count(to - from),
            total: total as u64,
            pool: None,
            truncated: None,
        },
        place,
        next,
    })
}

/// A mark of the whole list in its order. A later page carries it, so a list that changed since
/// is refused, never cut at a row that has moved.
fn mark<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let mut hash = Sha256::new();
    for name in names {
        hash.update(name);
        hash.update([0]);
    }
    let mark = hash.finalize();
    mark.iter()
        .take(4)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The token that opens the page from this row of this list on.
fn opens(from: usize, mark: &str) -> String {
    format!("{from}-{mark}")
}

/// Where the pages from here on start.
fn starts(sizes: &[usize], from: usize, room: Room) -> impl Iterator<Item = usize> {
    std::iter::successors(Some(from), move |at| Some(at + fitting(sizes, *at, room)))
        .take_while(|at| *at < sizes.len())
}

/// How many rows from here fit; a page always holds one.
fn fitting(sizes: &[usize], from: usize, room: Room) -> usize {
    let mut used = 0;
    let fit = sizes
        .iter()
        .skip(from)
        .take(room.rows)
        .take_while(|size| {
            used += **size;
            used <= room.characters
        })
        .count();
    fit.max(usize::from(from < sizes.len()))
}

fn place(
    (number, pages): (usize, usize),
    (from, to, total): (usize, usize, usize),
    token: Option<&Text>,
) -> String {
    let shown = if from == 0 {
        format!("{to} of {total} drugs")
    } else {
        format!("drugs {} to {to} of {total}", from + 1)
    };
    let next = token.map_or_else(
        || "last page".into(),
        |token| format!("next call: the same with next_page {token}"),
    );
    format!("page {number} of {pages}, {shown}; {next}")
}

pub(crate) fn characters(value: &impl Serialize) -> usize {
    serde_json::to_string(value).map_or(0, |text| text.chars().count())
}

fn count(rows: usize) -> u32 {
    u32::try_from(rows).unwrap_or(u32::MAX)
}
