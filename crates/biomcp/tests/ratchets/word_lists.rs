//! No list of words and no shipped copy of a source comes into the program unseen (1738). Each
//! stands in `word_lists.txt`, which says where it comes from or why it isn't such a list.
//!
//! The check reads the source as words and signs and sees the usual shapes: a constant or an
//! array of texts, a constant text of nothing but words, `matches!`, a `match` whose arms give a
//! text or `true`, and a data file in a source folder. It doesn't see fewer than `ENTRIES`
//! words, a chain of `==` or `strip_suffix`, words added to a list that has its line, or the
//! `biomcp` crate, which holds our commands and their help.
use super::{Check, source::tokens};
use std::{collections::BTreeSet, fs, path::Path};

const REGISTER: &str = "crates/biomcp/tests/ratchets/word_lists.txt";
/// Shorter lists are left to the reviewer: at three the check flags half as many places again.
const ENTRIES: usize = 4;
/// A constant text of fewer words is nearly always a sentence of ours.
const TEXT_WORDS: usize = 9;
/// Crates that hold no source of the program, and the one that holds only commands and help.
const NOT_READ: [&str; 3] = ["biodata-convert-example", "biomcp-test-support", "biomcp"];

pub(super) fn check(root: &Path) -> Check {
    let found = found(root)?;
    // An isolated proof tree without a list owes no register.
    let register = root.join(REGISTER);
    if found.is_empty() && !register.exists() {
        return Ok(());
    }
    let text = fs::read_to_string(register).unwrap_or_default();
    let (listed, mut faults) = read(root, &text);
    for key in found.difference(&listed) {
        faults.push(format!(
            "crates/{key}: a list kept by hand; join two sources by their identifiers instead, or give \
             it a line in {REGISTER} with its source, its date, how its age is noticed and what a \
             reply says about a word that isn't in it"
        ));
    }
    if faults.is_empty() {
        Ok(())
    } else {
        Err(faults.join("\n").into())
    }
}

/// The register's keys and what is wrong with its lines.
fn read(root: &Path, text: &str) -> (BTreeSet<String>, Vec<String>) {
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
            ("kept", [_, _, _, day, _, _]) if filled && is_day(day) => None,
            ("kept", _) => Some(
                "needs: file and name | what it decides | source | day read, as 2026-12-31 | how \
                 its age is noticed | what a reply says about a word that isn't in it",
            ),
            ("leaving", [_, _, when]) if filled && leaves(when) => None,
            ("leaving", _) => Some(
                "needs: file and name | what it decides | goes with ticket NUMBER, or after 1.1",
            ),
            ("not lists", [_, _]) if filled => None,
            ("not lists", _) => Some("needs: file and name | whose words they are"),
            _ => Some("stands under no known heading"),
        };
        leaving += usize::from(part == "leaving");
        if let Some(fault) = fault {
            faults.push(format!("{REGISTER}: {key} {fault}"));
        }
        if !exists(root, key) {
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

fn leaves(when: &str) -> bool {
    when == "after 1.1"
        || when
            .strip_prefix("goes with ticket ")
            .is_some_and(|number| number.len() == 4 && number.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether the data file, or the constant or function named after the file, is still there.
fn exists(root: &Path, key: &str) -> bool {
    let (file, name) = key.split_once(' ').unwrap_or((key, ""));
    let path = root.join("crates").join(file);
    if name.is_empty() {
        return path.is_file();
    }
    fs::read_to_string(path).is_ok_and(|text| {
        tokens(&text).windows(2).any(|pair| {
            matches!(pair, [word, given] if given == name && matches!(word.as_str(), "fn" | "const" | "static"))
        })
    })
}

fn found(root: &Path) -> Result<BTreeSet<String>, Box<dyn std::error::Error>> {
    let mut result = BTreeSet::new();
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
                if key.ends_with(".rs") {
                    let names = lists(&tokens(&fs::read_to_string(&path)?));
                    result.extend(names.into_iter().map(|name| format!("{key} {name}")));
                } else {
                    result.insert(key);
                }
            }
        }
    }
    Ok(result)
}

/// The constants that hold a list, and the functions that hold one in their body.
fn lists(source: &[String]) -> BTreeSet<String> {
    let at = |index: usize| source.get(index).map_or("", String::as_str);
    let mut result = BTreeSet::new();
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
                false
            }
            "const" | "static" if at(index + 2) == ":" => {
                end = until(source, index, ";");
                let item = source.get(index + 3..end).unwrap_or_default();
                if constant(item) {
                    result.insert(next.to_owned());
                }
                false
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
                plain && !handed && enough(inside)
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
            _ => false,
        };
        if held {
            result.insert(function.to_owned());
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

/// Whether a constant's type and value are a list of texts, or one text of nothing but words.
fn constant(item: &[String]) -> bool {
    let equal = until(item, 0, "=");
    let kind = item.get(..equal).unwrap_or_default();
    let value = item.get(equal..).unwrap_or_default();
    if kind.iter().any(|token| token == "[") {
        return enough(value);
    }
    let mut texts = value.iter().filter(|token| token.starts_with('"'));
    let (Some(text), None) = (texts.next(), texts.next()) else {
        return false;
    };
    let text = text.trim_matches('"').replace("\\\n", " ");
    kind.iter().any(|token| token == "str")
        && !text.contains(|c: char| c.is_uppercase() || ".:;{}<>()$\"".contains(c))
        && text.split_whitespace().count() >= TEXT_WORDS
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

fn enough(tokens: &[String]) -> bool {
    tokens.iter().filter(|token| is_word(token)).count() >= ENTRIES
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
    const WORDS: &str = "const SALTS: [&str; 5] = [\"mesylate\", \"citrate\", \"tosylate\", \"maleate\", \"besylate\"];";

    fn fault(file: &str, source: &str, register: &str) -> Result<Option<String>, std::io::Error> {
        let tree = tree().map_err(|error| std::io::Error::other(error.to_string()))?;
        for (path, text) in [(file, source), (REGISTER, register)] {
            put(tree.path(), path, text)
                .map_err(|error| std::io::Error::other(error.to_string()))?;
        }
        Ok(check(tree.path()).err().map(|error| error.to_string()))
    }

    /// A list fails without a line, and passes with one that has every field.
    pub(in super::super) fn a_list_needs_its_line() -> Check {
        let full = format!(
            "[kept]\n{KEY} | salts | https://example.org/salts | 2026-12-31 | a release check | says so\n"
        );
        for (register, wanted) in [
            (String::new(), Some("a list kept by hand")),
            (full.clone(), None),
            (full.replace("2026-12-31", "December"), Some("day read")),
            (full.replace("a release check", ""), Some("how its age")),
            (
                full.replace("SALTS", "GONE"),
                Some("no longer in the program"),
            ),
            (full.repeat(2), Some("has two lines")),
            (
                format!("[leaving: 1]\n{KEY} | salts | goes with ticket 1739\n"),
                None,
            ),
            (
                format!("[leaving: 0]\n{KEY} | salts | after 1.1\n"),
                Some("never raise it"),
            ),
            (
                format!("[leaving: 1]\n{KEY} | salts | some day\n"),
                Some("after 1.1"),
            ),
            (
                format!("[not lists]\n{KEY} | a publisher's own words\n"),
                None,
            ),
            (
                format!("[not lists]\n{KEY}\n"),
                Some("whose words they are"),
            ),
        ] {
            expect(&register, fault(PLANTED, WORDS, &register)?, wanted)?;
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
            expect(
                source,
                fault(PLANTED, source, "")?,
                Some("a list kept by hand"),
            )?;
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
            Some("planted/names.tsv: a list"),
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
