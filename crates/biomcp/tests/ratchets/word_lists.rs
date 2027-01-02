//! No list of words and no shipped copy of a source is new or grows unless the project owner
//! approved it (1758). Each stands in `word_lists.txt`: approved, a publisher's whole file, a
//! publisher's own words, or leaving. An approved line and a leaving one hold the number of
//! entries counted here; an approved one counts every text in its function.
//!
//! The check reads the source as words and signs and sees the usual shapes: a constant or an
//! array of texts, a constant text of nothing but words, `matches!`, a `match` whose arms give a
//! text or `true`, and a data file in a source folder. It doesn't see fewer than `ENTRIES`
//! words or a chain of `==` or `strip_suffix`, and it can't tell a publisher's words from typed
//! ones. In the `biomcp` crate, which holds our commands and their help, it reports no new list.
use super::{Check, source::tokens};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const REGISTER: &str = "crates/biomcp/tests/ratchets/word_lists.txt";
/// Shorter lists are left to the reviewer: at three the check flags half as many places again.
const ENTRIES: usize = 4;
/// A constant text of fewer words is nearly always a sentence of ours.
const TEXT_WORDS: usize = 9;
/// Crates that hold no source of the program.
const NOT_READ: [&str; 2] = ["biodata-convert-example", "biomcp-test-support"];
/// What a leaving line says of a rule without a list, or of a list too short to be seen.
const UNCOUNTED: &str = "not counted";
const INSTEAD: &str =
    "join the source by its identifiers, or ask the project owner for an approval";

pub(super) fn check(root: &Path) -> Check {
    let found = found(root)?;
    // An isolated proof tree without a list owes no register.
    let register = root.join(REGISTER);
    if found.is_empty() && !register.exists() {
        return Ok(());
    }
    let text = fs::read_to_string(register).unwrap_or_default();
    let (listed, mut faults) = read(root, &text, &found);
    for key in found.keys() {
        if !listed.contains(key) && !key.starts_with("biomcp/") {
            faults.push(format!(
                "crates/{key}: a new hand-kept list; {INSTEAD}. If these are a publisher's own \
                 words, the reviewer checks them against the publisher's page"
            ));
        }
    }
    if faults.is_empty() {
        Ok(())
    } else {
        Err(faults.join("\n").into())
    }
}

/// The register's keys and what is wrong with its lines.
fn read(
    root: &Path,
    text: &str,
    found: &BTreeMap<String, usize>,
) -> (BTreeSet<String>, Vec<String>) {
    let (mut listed, mut faults) = (BTreeSet::new(), Vec::new());
    let (mut part, mut limit, mut leaving) = ("", 0, 0);
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(heading) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let (name, count) = heading.split_once(':').unwrap_or((heading, ""));
            part = name;
            if part == "leaving" {
                limit = count.trim().parse().unwrap_or(0);
            }
            continue;
        }
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        let key = *fields.first().unwrap_or(&"");
        let filled = fields.iter().all(|field| !field.is_empty());
        let fault = match (part, fields.as_slice()) {
            ("approved", [_, _, _, _, day, entries]) if filled && is_day(day) => {
                regrown(root, key, entries)
            }
            ("approved", _) => Some(
                "needs: file and name | what it does | what breaks without it | why no source can \
                 do it | the day the project owner approved it, as 2027-01-02 | how many entries"
                    .to_owned(),
            ),
            ("copies", [_, _, _, day, script, _])
                if filled && is_day(day) && root.join(script).is_file() =>
            {
                None
            }
            ("copies", _) => Some(
                "needs: file and name | what it holds | its address | day read, as 2027-01-02 | the \
                 script that fetches it | how a reply says its age"
                    .to_owned(),
            ),
            ("a publisher's words", [_, _]) if filled => None,
            ("a publisher's words", _) => {
                Some("needs: file and name | whose words they are".to_owned())
            }
            ("leaving", [_, _, entries]) if filled => miscounted(entries, found.get(key)),
            ("leaving", _) => {
                Some("needs: file and name | what it decides | how many entries it has".to_owned())
            }
            _ => Some("stands under no known heading".to_owned()),
        };
        leaving += usize::from(part == "leaving");
        if let Some(fault) = fault {
            faults.push(format!("{REGISTER}: {key} {fault}"));
        }
        if held(root, key).is_none() {
            faults.push(format!(
                "{REGISTER}: {key} is no longer in the program; delete its line"
            ));
        }
        if !listed.insert(key.to_owned()) {
            faults.push(format!("{REGISTER}: {key} has two lines"));
        }
    }
    if leaving != limit {
        faults.push(format!(
            "{REGISTER}: [leaving: {limit}] stands over {leaving} lines; lower the number with \
             each line that goes, and never raise it"
        ));
    }
    (listed, faults)
}

fn is_day(text: &str) -> bool {
    text.len() == 10
        && text.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

/// What is wrong with a leaving line's number, which only falls.
fn miscounted(entries: &str, seen: Option<&usize>) -> Option<String> {
    match (entries.parse::<usize>(), seen) {
        (Ok(said), Some(seen)) if said == *seen => None,
        (Ok(said), Some(seen)) if said > *seen => Some(format!(
            "got shorter; lower the number of its line to {seen}"
        )),
        (Ok(said), Some(seen)) => Some(format!(
            "holds {seen} entries and its line says {said}; take the new ones out: {INSTEAD}"
        )),
        (Ok(_), None) => Some(format!("is no list this check sees; say `{UNCOUNTED}`")),
        (Err(_), None) if entries == UNCOUNTED => None,
        (Err(_), Some(seen)) if entries == UNCOUNTED => Some(format!(
            "holds {seen} entries and its line says {UNCOUNTED}; take the new ones out: {INSTEAD}"
        )),
        (Err(_), _) => Some(format!("needs how many entries it has, or `{UNCOUNTED}`")),
    }
}

/// What is wrong with an approved line's number. Only a record that its script wrote may hold more.
fn regrown(root: &Path, key: &str, entries: &str) -> Option<String> {
    let held = held(root, key)?;
    let Some((said, script)) = entries.split_once(" and more through ") else {
        return miscounted(entries, Some(&held));
    };
    let text = fs::read_to_string(root.join("crates").join(key)).unwrap_or_default();
    if !root.join(script).is_file()
        || !text.starts_with(&format!("# {held} "))
        || !text.contains(script)
    {
        return Some(format!(
            "holds {held} entries that {script} didn't write; run it"
        ));
    }
    miscounted(said, Some(&held.min(said.parse().unwrap_or(0))))
}

/// Every text in the constant or function named after the file, or the filled lines of a data
/// file; nothing when it is gone.
fn held(root: &Path, key: &str) -> Option<usize> {
    let (file, name) = key.split_once(' ').unwrap_or((key, ""));
    let text = fs::read_to_string(root.join("crates").join(file)).ok()?;
    if name.is_empty() {
        return Some(filled(&text));
    }
    let source = tokens(&text);
    let start = source.windows(2).position(|pair| {
        matches!(pair, [word, given] if given == name && matches!(word.as_str(), "fn" | "const" | "static"))
    })?;
    let end = if source.get(start).is_some_and(|word| word == "fn") {
        until(&source, until(&source, start, "{") + 1, "}")
    } else {
        until(&source, start, ";")
    };
    let item = source.get(start..end)?;
    Some(item.iter().filter(|token| token.starts_with('"')).count())
}

/// The lines of a data file, without its empty ones and its notes.
fn filled(text: &str) -> usize {
    let lines = text.lines().map(str::trim);
    lines
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .count()
}

/// Every list and data file with its number of entries.
fn found(root: &Path) -> Result<BTreeMap<String, usize>, Box<dyn std::error::Error>> {
    let mut result = BTreeMap::new();
    let crates = root.join("crates");
    if !crates.exists() {
        return Ok(result);
    }
    for entry in fs::read_dir(&crates)? {
        let entry = entry?;
        let source = entry.path().join("src");
        if NOT_READ.iter().any(|name| entry.file_name() == *name) || !source.is_dir() {
            continue;
        }
        let mut folders = vec![source];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder)? {
                let path = entry?.path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                let key = path
                    .strip_prefix(&crates)?
                    .to_string_lossy()
                    .replace('\\', "/");
                if key.contains("/generated/")
                    || key.contains("tests/")
                    || key.ends_with("tests.rs")
                    || key.ends_with(".md")
                {
                    continue;
                }
                let text = fs::read_to_string(&path)?;
                if key.ends_with(".rs") {
                    let lists = lists(&tokens(&text));
                    result.extend(
                        lists
                            .into_iter()
                            .map(|(name, entries)| (format!("{key} {name}"), entries)),
                    );
                } else {
                    result.insert(key, filled(&text));
                }
            }
        }
    }
    Ok(result)
}

/// The constants that hold a list and the functions that hold one in their body, with the number
/// of entries.
fn lists(source: &[String]) -> BTreeMap<String, usize> {
    let at = |index: usize| source.get(index).map_or("", String::as_str);
    let mut result = BTreeMap::new();
    let mut function = "";
    let mut index = 0;
    while index < source.len() {
        let next = at(index + 1);
        let mut end = index;
        let held = match at(index) {
            // Test modules stand last in a file.
            "cfg" if at(index + 2) == "test" && at(index + 5) == "mod" => break,
            "fn" => {
                function = next;
                0
            }
            "const" | "static" if at(index + 2) == ":" => {
                end = until(source, index, ";");
                let item = source.get(index + 3..end).unwrap_or_default();
                let entries = constant(item);
                if entries > 0 {
                    result.insert(next.to_owned(), entries);
                }
                0
            }
            "[" => {
                end = until(source, index + 1, "]");
                let inside = source.get(index + 1..end).unwrap_or_default();
                let before = (0..index).rev().map(at).find(|token| *token != "&");
                // An array that is only handed to a call names things of ours, such as options.
                let handed = matches!(before, Some("(" | ",")) && at(end + 1) != ".";
                let plain = inside.iter().all(|token| {
                    token.starts_with('"') || matches!(token.as_str(), "," | "&" | "(" | ")")
                });
                if !plain {
                    end = index;
                }
                if plain && !handed { enough(inside) } else { 0 }
            }
            "matches" if next == "!" => {
                end = until(source, index + 3, ")");
                enough(source.get(index..end).unwrap_or_default())
            }
            "match" => {
                let open = until(source, index, "{");
                let close = until(source, open + 1, "}");
                enough(&patterns(source.get(open + 1..close).unwrap_or_default()))
            }
            _ => 0,
        };
        if held > 0 {
            *result.entry(function.to_owned()).or_default() += held;
        }
        index = end + 1;
    }
    result
}

/// The place of `sign` outside any bracket opened from `start` on, or the end.
fn until(source: &[String], start: usize, sign: &str) -> usize {
    let mut depth = 0_usize;
    for (index, token) in source.iter().enumerate().skip(start) {
        if depth == 0 && token == sign {
            return index;
        }
        match token.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    source.len()
}

/// The entries of a constant that is a list of texts, or one text of nothing but words; else 0.
fn constant(item: &[String]) -> usize {
    let equal = until(item, 0, "=");
    let kind = item.get(..equal).unwrap_or_default();
    let value = item.get(equal..).unwrap_or_default();
    if kind.iter().any(|token| token == "[") {
        return enough(value);
    }
    let mut texts = value.iter().filter(|token| token.starts_with('"'));
    let (Some(text), None) = (texts.next(), texts.next()) else {
        return 0;
    };
    let text = text.trim_matches('"').replace("\\\n", " ");
    let words = text.split_whitespace().count();
    let listed = kind.iter().any(|token| token == "str")
        && !text.contains(|c: char| c.is_uppercase() || ".:;{}<>()$\"".contains(c))
        && words >= TEXT_WORDS;
    if listed { words } else { 0 }
}

/// The texts matched by the arms that give a text or `true`; an arm that gives a typed value
/// decodes a source's own words.
fn patterns(arms: &[String]) -> Vec<String> {
    let mut result = Vec::new();
    let mut rest = arms;
    while !rest.is_empty() {
        let arrow = rest
            .windows(2)
            .position(|pair| matches!(pair, [a, b] if a == "=" && b == ">"))
            .unwrap_or(rest.len());
        let pattern = rest.get(..arrow).unwrap_or_default();
        let after = rest.get(arrow + 2..).unwrap_or_default();
        let block = after.first().is_some_and(|token| token == "{");
        let end = if block {
            until(after, 1, "}") + 1
        } else {
            until(after, 0, ",")
        };
        let body = after.get(..end).unwrap_or(after);
        if body == ["true"] || body.iter().any(|token| token.starts_with('"')) {
            let guard = pattern.iter().position(|token| token == "if");
            result.extend(pattern.iter().take(guard.unwrap_or(arrow)).cloned());
        }
        rest = after.get(end..).unwrap_or_default();
        rest = rest.strip_prefix(&[",".to_owned()]).unwrap_or(rest);
    }
    result
}

/// The number of texts, those written as code too, or 0 when too few words make it a list.
fn enough(tokens: &[String]) -> usize {
    if tokens.iter().filter(|token| is_word(token)).count() < ENTRIES {
        return 0;
    }
    tokens.iter().filter(|token| token.starts_with('"')).count()
}

/// A text with a letter or digit that isn't written as code: a field, an option, a path or a tag.
fn is_word(token: &str) -> bool {
    let Some(text) = token.strip_prefix('"') else {
        return false;
    };
    let text = text.trim_end_matches('"').trim();
    text.contains(char::is_alphanumeric)
        && !text.starts_with(['-', '/', '.', '#'])
        && !text.contains(['_', '{', '}', '<', '>', '$', '=', '\\'])
        && !text.contains("::")
}

pub(super) mod proof {
    use super::super::proof_support::{put, tree};
    use super::{Check, REGISTER, check};

    const PLANTED: &str = "crates/biomcp-query/src/drug/planted.rs";
    const KEY: &str = "biomcp-query/src/drug/planted.rs SALTS";
    const SCRIPT: &str = "scripts/salts.py";
    const WORDS: &str = "const SALTS: [&str; 5] = [\"mesylate\", \"citrate\", \"tosylate\", \"maleate\", \"besylate\"];";

    fn fault(file: &str, source: &str, register: &str) -> Result<Option<String>, std::io::Error> {
        let tree = tree().map_err(|error| std::io::Error::other(error.to_string()))?;
        for (path, text) in [(file, source), (REGISTER, register), (SCRIPT, "")] {
            put(tree.path(), path, text)
                .map_err(|error| std::io::Error::other(error.to_string()))?;
        }
        Ok(check(tree.path()).err().map(|error| error.to_string()))
    }

    /// A new list and a longer one fail, and each part's line needs its fields.
    pub(in super::super) fn a_list_needs_its_line() -> Check {
        let approved =
            format!("[approved]\n{KEY} | salts | no match | no source has them | 2027-01-02 | 5\n");
        let copy = format!(
            "[copies]\n{KEY} | salts | https://example.org/salts | 2027-01-02 | {SCRIPT} | its day\n"
        );
        let words = format!("[a publisher's words]\n{KEY} | a publisher's own words\n");
        let leaving = format!("[leaving: 1]\n{KEY} | salts | 5\n");
        let longer = WORDS.replace("\"mesylate\"", "\"mesylate\", \"maleate\"");
        let shorter = WORDS.replace("\"mesylate\", ", "");
        let three = shorter.replace("\"citrate\", ", "");
        for (source, register, wanted) in [
            (WORDS, String::new(), Some("ask the project owner")),
            (WORDS, approved.clone(), None),
            (WORDS, approved.replace("2027-01-02", ""), Some("the day")),
            (WORDS, approved.replace("no match", ""), Some("what breaks")),
            (
                WORDS,
                approved.replace("SALTS", "GONE"),
                Some("no longer in the program"),
            ),
            (WORDS, approved.repeat(2), Some("has two lines")),
            (WORDS, copy.clone(), None),
            (
                WORDS,
                copy.replace(SCRIPT, "scripts/gone.py"),
                Some("script"),
            ),
            (WORDS, copy.replace(SCRIPT, ""), Some("script")),
            (WORDS, words.clone(), None),
            (
                WORDS,
                words.replace(" | a publisher's own words", ""),
                Some("whose words"),
            ),
            (WORDS, leaving.clone(), None),
            (
                WORDS,
                leaving.replace("leaving: 1", "leaving: 0"),
                Some("never raise it"),
            ),
            (
                WORDS,
                leaving.replace("leaving: 1", "leaving: 2"),
                Some("never raise it"),
            ),
            (
                WORDS,
                leaving.replace("| 5", "| after 1.1"),
                Some("how many entries"),
            ),
            (
                &longer,
                leaving.clone(),
                Some("holds 6 entries and its line says 5"),
            ),
            (
                &longer.replace("maleate\", \"ci", "male_ate\", \"ci"),
                leaving.clone(),
                Some("holds 6 entries and its line says 5"),
            ),
            (
                &shorter,
                leaving.clone(),
                Some("lower the number of its line to 4"),
            ),
            (&shorter, leaving.replace("| 5", "| 4"), None),
            (&three, leaving.clone(), Some("not counted")),
            (&three, leaving.replace("| 5", "| not counted"), None),
            (
                WORDS,
                leaving.replace("| 5", "| not counted"),
                Some("holds 5 entries"),
            ),
        ] {
            expect(&register, fault(PLANTED, source, &register)?, wanted)?;
        }
        Ok(())
    }

    /// An approved list holds what was approved: no text more, and a record grows by its script.
    pub(in super::super) fn an_approved_list_stays_as_approved() -> Check {
        let line = |key: &str, entries: &str| {
            format!("[approved]\n{key} | dummies | no match | no field | 2027-01-02 | {entries}\n")
        };
        let two = "fn SALTS(w: &str) -> bool { w == \"placebo\" || w == \"sham\" }";
        let three = two.replace("w == \"sham\"", "w == \"sham\" || w == \"dummy\"");
        let longer = WORDS.replace("\"mesylate\"", "\"mesylate\", \"maleate\"");
        for (source, entries, wanted) in [
            (two, "2", None),
            (&three, "2", Some("holds 3 entries and its line says 2")),
            (two, "3", Some("lower the number of its line to 2")),
            (two, "two", Some("how many entries")),
            (&longer, "5", Some("holds 6 entries and its line says 5")),
        ] {
            expect(source, fault(PLANTED, source, &line(KEY, entries))?, wanted)?;
        }
        let file = "crates/biomcp-adapters/src/planted/read.txt";
        let key = "biomcp-adapters/src/planted/read.txt";
        let grows = format!("1 and more through {SCRIPT}");
        let written = format!("# 2 studies\n# Written by {SCRIPT}\na\nb\n");
        for (source, entries, wanted) in [
            (written.clone(), grows.as_str(), None),
            (
                written.clone(),
                "1",
                Some("holds 2 entries and its line says 1"),
            ),
            (format!("{written}c\n"), &grows, Some("didn't write")),
            (
                written.clone(),
                "1 and more through scripts/gone.py",
                Some("didn't write"),
            ),
        ] {
            expect(&source, fault(file, &source, &line(key, entries))?, wanted)?;
        }
        Ok(())
    }

    /// Each usual shape is seen, and what looks like one is left alone.
    pub(in super::super) fn the_usual_shapes_are_seen() -> Check {
        for source in [
            "fn f(w: &str) -> bool { [\"mesylate\", \"citrate\", \"tosylate\", \"maleate\"].contains(&w) }",
            "fn f(w: &str) -> bool { matches!(w, \"mesylate\" | \"citrate\" | \"tosylate\" | \"maleate\") }",
            "fn f(w: &str) -> bool { match w { \"mesylate\" | \"citrate\" => true, \"tosylate\" | \"maleate\" => true, _ => false } }",
            "fn f(w: &str) -> &str { match w { \"ASA\" => \"aspirin\", \"MTX\" => { \"methotrexate\" } \"APAP\" => \"paracetamol\", \"HCTZ\" => \"hydrochlorothiazide\", _ => w } }",
            "static NAMES: &[(&str, &str)] = &[(\"ASA\", \"aspirin\"), (\"MTX\", \"methotrexate\")];",
            "const FORMS: &str = \"tablet capsule cream gel film foam patch \\\n spray syrup\";",
        ] {
            expect(source, fault(PLANTED, source, "")?, Some("hand-kept list"))?;
        }
        for source in [
            // A publisher's vocabulary read into typed values.
            "fn f(w: &str) -> S { match w { \"benign\" => S::B, \"likely benign\" => S::L, \"pathogenic\" => S::P, \"uncertain\" => S::U, _ => S::O } }",
            "fn f() { offered(&[\"gene\", \"disease\", \"drug\", \"variant\", \"source\"]); }",
            "const FIELDS: &[&str] = &[\"gene_id\", \"pli_score\", \"/id/name\", \"--source\"];",
            "const NOTE: &str = \"The list holds what the publisher states, and nothing else at all.\";",
            "#[cfg(test)]\nmod tests { const W: [&str; 4] = [\"mesylate\", \"citrate\", \"tosylate\", \"maleate\"]; }",
        ] {
            expect(source, fault(PLANTED, source, "")?, None)?;
        }
        let copy = "crates/biomcp-adapters/src/planted/names.tsv";
        expect(
            copy,
            fault(copy, "aspirin\n", "")?,
            Some("planted/names.tsv: a new hand-kept list"),
        )
    }

    fn expect(what: &str, fault: Option<String>, wanted: Option<&str>) -> Check {
        match (&fault, wanted) {
            (None, None) => Ok(()),
            (Some(fault), Some(wanted)) if fault.contains(wanted) => Ok(()),
            _ => Err(format!("{what}\nwanted {wanted:?}, got {fault:?}").into()),
        }
    }
}
