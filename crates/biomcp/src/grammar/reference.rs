//! Render documentation from the parser, schema help and harvested case steps.

use clap::Command;
use std::{collections::BTreeSet, fmt::Write, fs, path::PathBuf};

type Check = Result<(), Box<dyn std::error::Error>>;

fn documents() -> Result<Vec<(&'static str, String)>, Box<dyn std::error::Error>> {
    let parser = super::root().map_err(|_| "command grammar unavailable")?;
    let help = crate::help::reference(&parser)?;
    let mut reference = String::from(
        "# Command reference\n\nGenerated from the command grammar and schema help. \
        Run `make docs-generate` to update.\n\n\
        The blocks below show the command grammar in text form. The CLI's `--help` \
        returns structured JSON by default.\n\n\
        Options shown on the root command apply to its subcommands. \
        Query sections and source rules follow each command.\n\n",
    );
    writeln!(reference, "{}\n", super::ENUM_CASE_GUIDANCE)?;
    let mut printed = BTreeSet::new();
    command(&mut reference, &parser, &[], &help, &mut printed)?;
    // Saved work is command-line only, outside the shared tree MCP discovery reads.
    command(
        &mut reference,
        &crate::saved::grammar(),
        &["biomcp"],
        &help,
        &mut printed,
    )?;
    for entry in &help.commands {
        if !printed.contains(&entry.command.join(" ")) {
            writeln!(reference, "## biomcp {}\n", entry.command.join(" "))?;
            details(&mut reference, entry)?;
        }
    }
    let skill = fs::read_to_string(root().join("skills/SKILL.md"))?;
    let (before, rest) = skill
        .split_once("<!-- exit-reference:start -->")
        .ok_or("missing exit reference start")?;
    let (_, after) = rest
        .split_once("<!-- exit-reference:end -->")
        .ok_or("missing exit reference end")?;
    let skill = format!(
        "{before}<!-- exit-reference:start -->\n{}\n<!-- exit-reference:end -->{after}",
        crate::exit::reference()
    );
    Ok(vec![
        ("skills/SKILL.md", skill),
        ("docs/reference/commands.md", reference),
        ("docs/reference/source-pacing.md", pacing_document()?),
        (
            "site/src/data/help.json",
            format!("{}\n", serde_json::to_string_pretty(&help)?),
        ),
    ])
}

fn command(
    output: &mut String,
    parser: &Command,
    parents: &[&str],
    help: &biomcp_types::Help,
    printed: &mut BTreeSet<String>,
) -> Result<(), std::fmt::Error> {
    let mut path = parents.to_vec();
    path.push(parser.get_name());
    printed.insert(path.iter().skip(1).copied().collect::<Vec<_>>().join(" "));
    writeln!(output, "## {}\n\n```text", path.join(" "))?;
    let mut printable = parser.clone().bin_name(path.join(" "));
    let rendered = printable.render_long_help().to_string();
    let rendered = rendered
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    writeln!(output, "{rendered}\n\n```\n")?;
    if let Some(entry) = help.commands.iter().find(|entry| {
        entry
            .command
            .iter()
            .map(String::as_str)
            .eq(path.iter().skip(1).copied())
    }) {
        details(output, entry)?;
    }
    for child in parser.get_subcommands() {
        command(output, child, &path, help, printed)?;
    }
    Ok(())
}

fn details(output: &mut String, entry: &biomcp_types::HelpCommand) -> std::fmt::Result {
    if !entry.description.is_empty() {
        writeln!(output, "{}\n", entry.description)?;
    }
    for arg in &entry.arguments {
        writeln!(output, "- `{}`: {}", arg.name, arg.description)?;
    }
    if let Some(rule) = &entry.section_rule {
        writeln!(output, "\n{rule}\n")?;
    }
    for section in &entry.sections {
        writeln!(output, "- `{}`: {}", section.word, section.description)?;
    }
    writeln!(output)
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn reference_matches_grammar() -> Check {
    for (name, expected) in documents()? {
        assert!(
            fs::read_to_string(root().join(name))? == expected,
            "{name}: run make docs-generate"
        );
        // Plain wording must never leave a doubled word, as "Source source offset" once did.
        let lower = expected.to_ascii_lowercase();
        for doubled in ["source source", "source-source", "source's source"] {
            assert!(
                !lower.contains(doubled),
                "{name}: generated help says {doubled:?}"
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "explicit documentation generation"]
fn write_reference() -> Check {
    generate(&root())
}

fn generate(destination: &std::path::Path) -> Check {
    for (name, text) in documents()? {
        let path = destination.join(name);
        fs::create_dir_all(path.parent().ok_or("documentation directory missing")?)?;
        fs::write(path, text)?;
    }
    Ok(())
}

#[test]
fn documentation_generation_preserves_case_bytes() -> Check {
    let copy = tempfile::tempdir()?;
    let cases = copy.path().join("tests/cases");
    fs::create_dir_all(&cases)?;
    let path = cases.join("help.yaml");
    let mut case: serde_json::Value = serde_saphyr::from_str(&fs::read_to_string(
        root().join("tests/cases/gene/help.yaml"),
    )?)?;
    case.pointer_mut("/steps/0/expect")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or("missing help assertions")?
        .insert(
            "/result/commands/0/description".into(),
            "Retained assertion".into(),
        );
    let original = serde_json::to_vec(&case)?;
    fs::write(&path, &original)?;
    generate(copy.path())?;
    assert_eq!(fs::read(path)?, original, "docs generation changed a case");
    Ok(())
}

#[test]
fn unscoped_help_uses_parser_nodes_and_scoped_topics_remain_available() -> Check {
    let parser = super::root().map_err(|_| "command grammar unavailable")?;
    let help = crate::help::reference(&parser)?;
    assert!(
        help.commands
            .iter()
            .any(|entry| entry.command == ["help", "get", "trial"]),
        "nested parser help command missing"
    );
    assert!(
        !help
            .commands
            .iter()
            .any(|entry| entry.command == ["sync", "hgnc"]),
        "positional bundle became a command"
    );
    assert!(
        !help
            .commands
            .iter()
            .any(|entry| entry.command == ["help", "key", "ncbi"]),
        "positional credential topic became a command"
    );
    let scoped = crate::help::dispatch(&parser, &["help".into(), "key".into(), "ncbi".into()])?;
    assert!(
        scoped
            .commands
            .iter()
            .any(|entry| entry.command == ["help", "key", "ncbi"]),
        "scoped credential topic missing"
    );
    let index = help
        .commands
        .iter()
        .find(|entry| entry.command.is_empty())
        .ok_or("root help missing")?;
    assert!(
        index
            .arguments
            .iter()
            .any(|argument| argument.name == "--help" && argument.aliases == ["-h"]),
        "grammar aliases missing"
    );
    Ok(())
}

fn pacing_document() -> Result<String, std::fmt::Error> {
    let mut text = String::from(
        "# Source pacing\n\nGenerated from the source quota registry. Run `make docs-generate` to update.\n\n\
        Defaults equal ceilings unless a row shows a default below its ceiling. \
        Where no authoritative numeric policy was found, the ceiling remains conservative. \
        Unpublished concurrency keeps the existing local ceiling of one in flight, \
        except where a row below says otherwise. All rates space requests evenly without bursts. \
        Daily quotas and shared upstream pools remain separate provider constraints.\n\n\
        | Source | Keyless default / ceiling | Keyed default / ceiling | In flight default / ceiling | Policy checked |\n\
        | --- | --- | --- | --- | --- |\n",
    );
    let rate = |rate: biomcp_fetch::Rate| {
        let (requests, seconds) = rate.ratio();
        format!("{requests}/{seconds}s")
    };
    for policy in biomcp_query::sources::pacing_policies() {
        let quota = policy.quota;
        let keyed = quota
            .keyed_rate()
            .map(&rate)
            .unwrap_or_else(|| "same as keyless".into());
        writeln!(
            text,
            "| `{}` | {} | {} | {} | {} |",
            quota.key().name(),
            if quota.keyless_default() == quota.rate() {
                rate(quota.rate())
            } else {
                format!("{} / {}", rate(quota.keyless_default()), rate(quota.rate()))
            },
            keyed,
            quota.in_flight(),
            policy.citation
        )?;
    }
    Ok(text)
}

#[test]
fn every_section_rule_keeps_its_complete_source_text() -> Check {
    let parser = super::root().map_err(|_| "grammar unavailable")?;
    let commands = crate::help::commands(&parser)?;
    let paths = super::command_paths();
    for command in &commands {
        let Some(actual) = &command.section_rule else {
            continue;
        };
        let (_, _, id) = paths
            .iter()
            .find(|(verb, entity, _)| command.command == [*verb, *entity])
            .ok_or("section rule has no schema owner")?;
        let schema: serde_json::Value =
            serde_json::from_str(crate::schema::find(id).ok_or("missing schema")?)?;
        let section = schema
            .pointer("/properties/section")
            .ok_or("missing section")?;
        let original = section
            .get("x-section-rule")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("{id}: missing canonical section rule"))?;
        assert_eq!(actual, &crate::help::source_prose(original), "{id}");
        assert!(
            !actual.contains("; help "),
            "{id}: compact guidance leaked into rule"
        );
    }
    Ok(())
}

#[test]
fn every_rendered_flag_retains_its_schema_or_parser_description() -> Check {
    let parser = super::root().map_err(|_| "grammar unavailable")?;
    let mut commands = crate::help::commands(&parser)?;
    crate::help::compact(&mut commands);
    let missing = commands
        .iter()
        .flat_map(|command| {
            command
                .arguments
                .iter()
                .filter(|argument| {
                    argument.name.starts_with("--")
                        && argument
                            .description
                            .split(" Value form:")
                            .next()
                            .unwrap_or_default()
                            .trim()
                            .is_empty()
                })
                .map(|argument| format!("{} {}", command.command.join(" "), argument.name))
        })
        .collect::<Vec<_>>();
    assert!(
        missing.is_empty(),
        "flags lack descriptions: {}",
        missing.join(", ")
    );
    for command in &commands {
        for argument in command
            .arguments
            .iter()
            .filter(|argument| argument.name.starts_with("--"))
        {
            let concise =
                command.command == ["get", "disease"] || command.command == ["trial", "document"];
            let example = argument.description.contains("; example:")
                || (concise
                    && (argument.description.contains("; try ")
                        || (argument.value_type == "boolean"
                            && argument.description.ends_with(" Value form: boolean."))));
            assert!(
                argument.description.contains("Value form:") && example,
                "{} {} lacks form/example metadata",
                command.command.join(" "),
                argument.name
            );
        }
    }
    Ok(())
}

#[test]
fn filtered_cell_line_search_discovery_keeps_both_reply_forms() -> Check {
    use biomcp_types::{CellLineFilteredPage, CellLinePage, ResponseBody};
    let root = super::root().map_err(|_| "command grammar unavailable")?;
    let help = crate::help::reference(&root)?;
    let command = help
        .commands
        .iter()
        .find(|command| command.command == ["search", "cell-line"])
        .ok_or("cell-line search command")?;
    for id in [CellLinePage::SCHEMA, CellLineFilteredPage::SCHEMA] {
        assert!(
            command.reply_schemas.iter().any(|reply| reply == id),
            "complete help omits {id} for cell-line search"
        );
    }
    Ok(())
}

/// Sentences of two or more words, split at line ends and sentence stops.
fn sentences(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .flat_map(|line| line.split_inclusive(". "))
        .map(str::trim)
        .filter(|sentence| sentence.contains(' '))
}

#[test]
fn every_command_help_page_says_each_generated_sentence_once() -> Check {
    let parser = super::root().map_err(|_| "grammar unavailable")?;
    let mut repeats = Vec::new();
    for (verb, entity, id) in super::command_paths() {
        let path = [verb.to_string(), entity.to_string()];
        // Help words its source text as plain prose; compare the same words.
        let schema = crate::help::source_prose(crate::schema::find(id).unwrap_or_default());
        for command in crate::help::dispatch(&parser, &path)?.commands {
            let mut counts = std::collections::BTreeMap::<&str, usize>::new();
            let texts = std::iter::once(&command.description)
                .chain(command.arguments.iter().map(|a| &a.description))
                .chain(command.section_rule.iter())
                .chain(command.sections.iter().map(|s| &s.description));
            for text in texts {
                for sentence in sentences(text) {
                    *counts.entry(sentence).or_default() += 1;
                }
            }
            // Two fields whose schema text says the same thing keep saying it.
            repeats.extend(
                counts
                    .into_iter()
                    .filter(|(sentence, count)| {
                        *count > 1 && schema.matches(sentence.trim_end_matches('.')).count() < 2
                    })
                    .map(|(sentence, count)| format!("help {verb} {entity}: {count}x {sentence}")),
            );
        }
    }
    assert!(
        repeats.is_empty(),
        "repeated help sentences:\n{}",
        repeats.join("\n")
    );
    Ok(())
}

/// Every option that takes a value, given none in any spelling (long, one-letter, alias, or an
/// empty inline value on a query option), says its value is missing and offers a next step (1064).
#[test]
fn every_value_option_given_no_value_says_so() -> Result<(), String> {
    let root = super::root().map_err(|_| "grammar unavailable")?;
    let mut failures = Vec::new();
    for (verb, entity, _) in super::command_paths() {
        let Some(command) = root
            .find_subcommand(verb)
            .and_then(|command| command.find_subcommand(entity))
        else {
            continue;
        };
        for argument in command.get_arguments() {
            let takes = argument.get_action().takes_values()
                && argument
                    .get_num_args()
                    .is_some_and(|range| range.min_values() > 0);
            if !takes || argument.is_positional() {
                continue;
            }
            let identity = argument
                .get_long()
                .map_or_else(|| argument.get_id().to_string(), |long| format!("--{long}"));
            let mut flags = Vec::new();
            super::context::spellings(command, &argument.to_string(), &mut flags);
            // Global options keep their own parsers; every query option refuses an empty value.
            let inline: Vec<String> = flags
                .iter()
                .filter(|_| !argument.is_global_set())
                .map(|flag| format!("{flag}="))
                .collect();
            for flag in flags.iter().chain(&inline) {
                let args = [verb, entity, flag.as_str()].map(std::ffi::OsString::from);
                let outcome = super::parse(&root, &args);
                let named = match &outcome {
                    Err(super::ParseInvalid {
                        usage: Some(biomcp_types::UsageError::Arguments(refusal)),
                        ..
                    }) => {
                        // An empty inline value of an alias, such as --query= for the text
                        // positional, is refused on the field the alias fills.
                        (refusal.argument.as_deref() == Some(identity.as_str())
                            || flag.ends_with('=') && refusal.argument.is_some())
                            && refusal.message == Some(biomcp_types::ErrorMessage::ArgumentNoValue)
                            && !refusal.next.is_empty()
                    }
                    _ => false,
                };
                if !named {
                    let usage = outcome.err().map(|invalid| format!("{:?}", invalid.usage));
                    failures.push(format!("{verb} {entity} {flag}: {usage:?}"));
                }
            }
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

#[test]
#[ignore = "requires the docs site's generated route source in Git; run make help-route-check"]
fn published_help_routes_exist() -> Check {
    use crate::help::{
        credential_documentation_reference, documentation, documentation_reference,
        key_documentation,
    };
    let revision = option_env!("BIOMCP_DOCS_SITE_REF").unwrap_or("HEAD");
    let routes = site_routes(revision)?;
    let root = super::root().map_err(|_| "help grammar unavailable")?;
    let base = url::Url::parse(&documentation(&root, &[]))?;
    let mut links = BTreeSet::new();
    for path in help_paths(&root)? {
        let url = documentation(&root, &path);
        links.insert((url.clone(), documentation_reference(&url)));
    }
    for key in biomcp_query::sources::keys() {
        let url = key_documentation(biomcp_query::sources::key_name(key));
        let suffix = biomcp_query::sources::key_suffix(key);
        links.insert((
            url.clone(),
            credential_documentation_reference(&url, suffix),
        ));
    }
    for (markdown, json) in &links {
        for url in [url::Url::parse(markdown)?, base.join(json)?] {
            let route = url.path().trim_end_matches('/');
            assert!(
                url.scheme() == base.scheme()
                    && url.host_str() == base.host_str()
                    && routes.contains(route),
                "missing site route for {url} at {revision}"
            );
        }
    }
    use std::io::Write as _;
    writeln!(
        std::io::stdout().lock(),
        "Checked {} help link pairs against {revision}",
        links.len()
    )?;
    Ok(())
}

fn site_routes(revision: &str) -> Result<BTreeSet<String>, Box<dyn std::error::Error>> {
    // Match site/scripts/pages.mjs. The generated command pages are committed under this root.
    let root = "site/src/content/docs/";
    let files = std::process::Command::new("git")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "ls-tree",
            "--full-tree",
            "-r",
            "--name-only",
            "-z",
            revision,
            "--",
            root,
        ])
        .output()?;
    if !files.status.success() {
        return Err(format!("cannot read docs site revision {revision}").into());
    }
    let routes: BTreeSet<_> = String::from_utf8(files.stdout)?
        .split('\0')
        .filter_map(|file| file.strip_prefix(root))
        .filter_map(|file| {
            file.strip_suffix(".md")
                .or_else(|| file.strip_suffix(".mdx"))
        })
        .filter(|file| *file != "404")
        .map(|slug| match slug.to_ascii_lowercase().as_str() {
            "index" => String::new(),
            slug => format!("/{}", slug.strip_suffix("/index").unwrap_or(slug)),
        })
        .collect();
    if !routes.contains("/reference/commands") {
        return Err(format!("generated command index missing at {revision}").into());
    }
    Ok(routes)
}

fn help_paths(root: &crate::grammar::Root) -> std::io::Result<BTreeSet<Vec<String>>> {
    let mut paths = BTreeSet::new();
    walk(root, &mut Vec::new(), &mut paths);
    if let Some(help) = root.find_subcommand("help") {
        walk(help, &mut Vec::new(), &mut paths);
    }
    walk(
        &crate::saved::grammar(),
        &mut vec!["saved".into()],
        &mut paths,
    );
    for setting in ["proxy", "ca_bundle"] {
        paths.insert(vec!["network".into(), setting.into()]);
    }
    for command in crate::help::commands(root)? {
        if matches!(command.command.as_slice(), [verb, _] if verb == "get") {
            for section in command.sections {
                let mut path = command.command.clone();
                path.push(section.word);
                paths.insert(path);
            }
        }
        paths.insert(command.command);
    }
    Ok(paths)
}

fn walk(command: &clap::Command, path: &mut Vec<String>, paths: &mut BTreeSet<Vec<String>>) {
    paths.insert(path.clone());
    for child in command.get_subcommands() {
        path.push(child.get_name().into());
        walk(child, path, paths);
        path.pop();
    }
}

/// A command page shows its own description, never the line of a group it shares a word with,
/// as `help search trial` once showed the trial group's "Read trial groups and public documents."
#[test]
fn docs_contract_each_command_describes_itself() -> Check {
    let parser = super::root().map_err(|_| "command grammar unavailable")?;
    let help = crate::help::reference(&parser)?;
    let groups: Vec<_> = help
        .commands
        .iter()
        .filter(|entry| entry.command.len() == 1)
        .filter_map(|entry| Some((entry.command.first()?.as_str(), entry.description.trim())))
        .collect();
    let mut wrong = Vec::new();
    for entry in help.commands.iter().filter(|entry| entry.command.len() > 1) {
        let description = entry.description.trim();
        if description.is_empty() {
            wrong.push(format!("{}: no description", entry.command.join(" ")));
        } else if let Some((group, _)) = groups.iter().find(|(_, line)| *line == description) {
            wrong.push(format!(
                "{}: describes the {group} group instead of itself",
                entry.command.join(" ")
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Every usage line on a command page runs through the parser as shown, once each
/// placeholder holds a value: required options and positionals cannot be left out.
#[test]
fn docs_contract_usage_lines_parse() -> Check {
    let parser = super::root().map_err(|_| "command grammar unavailable")?;
    let saved = crate::saved::grammar();
    let pages = root().join("site/src/content/docs/reference/commands");
    let mut checked = 0;
    let mut wrong = Vec::new();
    for page in fs::read_dir(&pages)? {
        let text = fs::read_to_string(page?.path())?;
        let Some((_, rest)) = text.split_once("## Usage\n\n```text\n") else {
            continue;
        };
        let line = rest.lines().next().unwrap_or_default();
        checked += 1;
        if let Err(error) = usage_parses(&parser, &saved, line) {
            wrong.push(format!("{line}: {error}"));
        }
    }
    assert!(
        checked > 100,
        "only {checked} usage lines found under {pages:?}"
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

fn usage_parses(root: &Command, saved: &Command, line: &str) -> Result<(), String> {
    let words: Vec<_> = line.split_whitespace().collect();
    if words.first() != Some(&"biomcp") {
        return Err("does not start with biomcp".into());
    }
    let (start, words) = if words.get(1) == Some(&"saved") {
        (saved, words.get(2..).unwrap_or_default())
    } else {
        (root, words.get(1..).unwrap_or_default())
    };
    let mut node = start;
    let mut args = Vec::new();
    let mut rest = words.iter().peekable();
    while let Some(word) = rest.peek() {
        let Some(child) = node.find_subcommand(word) else {
            break;
        };
        node = child;
        rest.next();
    }
    let value = |node: &Command, id: &str| {
        node.get_arguments()
            .find(|arg| {
                arg.get_id() == id
                    || arg
                        .get_value_names()
                        .is_some_and(|names| names.iter().any(|name| name == id))
            })
            .and_then(|arg| {
                arg.get_possible_values()
                    .first()
                    .map(|value| value.get_name().to_owned())
            })
            .unwrap_or_else(|| "1".into())
    };
    let mut option: Option<&str> = None;
    for word in rest {
        if word.starts_with('[') {
            continue;
        }
        if let Some(flag) = word.strip_prefix("--") {
            option = Some(flag);
            args.push((*word).to_owned());
            continue;
        }
        let Some(placeholder) = word.strip_prefix('<') else {
            // A literal word, such as the source in `help key nci`.
            args.push((*word).to_owned());
            continue;
        };
        let id = placeholder.trim_end_matches("...").trim_end_matches('>');
        if id == "COMMAND" {
            // A group needs one of its commands; each of those has its own page.
            return Ok(());
        }
        let supplied = match option.take() {
            Some(flag) => node
                .get_arguments()
                .find(|arg| arg.get_long() == Some(flag))
                .map(|arg| value(node, arg.get_id().as_str()))
                .unwrap_or_else(|| "1".into()),
            None => value(node, id),
        };
        args.push(supplied);
    }
    node.clone()
        .no_binary_name(true)
        .try_get_matches_from(&args)
        .map(|_| ())
        .map_err(|error| error.kind().to_string())
}
