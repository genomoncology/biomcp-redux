//! Render documentation from the parser, schema help and harvested case steps.

use clap::Command;
use std::{collections::BTreeSet, fmt::Write, fs, path::PathBuf};

type Check = Result<(), Box<dyn std::error::Error>>;

pub(super) fn documents() -> Result<Vec<(&'static str, String)>, Box<dyn std::error::Error>> {
    let parser = super::root().map_err(|_| "command grammar unavailable")?;
    let help = crate::help::reference(&parser)?;
    let mut reference = String::from(
        "# Command reference\n\nGenerated from the command grammar and schema help. \
        Run `make docs-generate` to update.\n\n\
        The blocks below show the command grammar in text form. The CLI's `--help` \
        prints a short plain page in a terminal and structured JSON everywhere else.\n\n\
        Options shown on the root command apply to its subcommands. \
        Query sections and source rules follow each command.\n\n",
    );
    writeln!(reference, "{}\n", super::ENUM_CASE_GUIDANCE)?;
    let mut printed = BTreeSet::new();
    command(&mut reference, &parser, &[], &help, &mut printed)?;
    // Saved work sits outside the shared tree MCP discovery reads; typed MCP has its own saved tool.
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
    let mut rendered = rendered
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    if parents.is_empty() {
        rendered = with_saved(&rendered, "\n  help ", "\n  saved       ");
    }
    writeln!(output, "{rendered}\n\n```\n")?;
    if let Some(entry) = help.commands.iter().find(|entry| {
        entry
            .command
            .iter()
            .map(String::as_str)
            .eq(path.iter().skip(1).copied())
    }) {
        let mut entry = entry.clone();
        if parents.is_empty() {
            entry.description = with_saved(&entry.description, "\nhelp: ", "\nsaved: ");
        }
        details(output, &entry)?;
    }
    for child in parser.get_subcommands() {
        command(output, child, &path, help, printed)?;
    }
    Ok(())
}

/// Saved work sits outside the parser MCP discovery reads, so the root command lists name it
/// before `help`; the command line's root help names it too.
fn with_saved(text: &str, before: &str, label: &str) -> String {
    let about = crate::saved::grammar().get_about().map(ToString::to_string);
    let line = format!("{label}{}{before}", about.unwrap_or_default());
    text.replacen(before, &line, 1)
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
    let redirects = std::process::Command::new("git")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["show", &format!("{revision}:site/src/data/redirects.json")])
        .output()?;
    if !redirects.status.success() {
        return Err(format!("cannot read site redirects at {revision}").into());
    }
    let map = serde_json::from_slice(&redirects.stdout)?;
    Ok(with_direct_redirects(routes, &map))
}

fn with_direct_redirects(
    pages: BTreeSet<String>,
    redirects: &std::collections::BTreeMap<String, String>,
) -> BTreeSet<String> {
    let mut routes = pages.clone();
    for (from, target) in redirects {
        let page = target
            .split('#')
            .next()
            .unwrap_or_default()
            .trim_end_matches('/');
        if pages.contains(page) || matches!(page, "/privacy" | "/terms" | "/support") {
            routes.insert(from.trim_end_matches('/').to_owned());
        }
    }
    routes
}

#[test]
fn help_routes_allow_one_redirect() {
    let pages = BTreeSet::from(["/reference".into()]);
    let redirects = std::collections::BTreeMap::from([
        ("/user-guide/gene/".into(), "/reference/".into()),
        ("/chain/".into(), "/user-guide/gene/".into()),
        ("/broken/".into(), "/missing/".into()),
    ]);
    let routes = with_direct_redirects(pages, &redirects);
    assert!(routes.contains("/user-guide/gene"));
    assert!(!routes.contains("/chain"));
    assert!(!routes.contains("/broken"));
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

/// Every option of every command round-trips from the next-call writer back through the
/// command-line reader as the same request (1725).
#[test]
fn every_spelled_option_reads_back_as_the_same_request() -> Result<(), String> {
    let parser = super::root().map_err(|_| "command grammar unavailable")?;
    let bases = harvested_requests(&parser)?;
    let mut failures = Vec::new();
    let mut checked = 0usize;
    for (verb, entity, schema_id) in super::command_paths() {
        let schema: serde_json::Value = serde_json::from_str(
            crate::schema::find(schema_id).ok_or_else(|| format!("missing schema {schema_id}"))?,
        )
        .map_err(|error| error.to_string())?;
        let via = biomcp_types::COMMANDS
            .iter()
            .find(|command| (command.verb, command.entity) == (verb, entity))
            .ok_or_else(|| format!("missing command spec {verb} {entity}"))?
            .via;
        let command_bases = bases.get(&(verb, entity)).map(Vec::as_slice).unwrap_or(&[]);
        check_command_options(
            &parser,
            via,
            (verb, entity),
            &schema,
            command_bases,
            &mut checked,
            &mut failures,
        );
    }
    assert!(
        checked > 400,
        "only {checked} command options checked for writer/reader round-trip"
    );
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} option round-trip failures (of {checked}):\n{}",
            failures.len(),
            failures.join("\n")
        ))
    }
}

/// Every `--name` in a refusal, in its option, message, choices and next calls, is an option of
/// the command it speaks of: the one a message or a call names last, else the refused one (1744).
#[test]
fn every_option_a_refusal_names_exists() -> Check {
    let parser = super::root().map_err(|_| "command grammar unavailable")?;
    let mut failures = BTreeSet::new();
    let mut refusals = 0usize;
    for help in crate::help::commands(&parser)? {
        let [verb, entity] = help.command.as_slice() else {
            continue;
        };
        let words = |text: &[&str]| text.iter().map(|word| (*word).to_owned()).collect();
        let sources = help
            .arguments
            .iter()
            .find(|argument| argument.name == "--source")
            .map_or(Vec::new(), |argument| argument.choices.clone());
        let mut endings: Vec<Vec<String>> = vec![
            words(&["--nosuch", "1"]),
            words(&["zzword"]),
            words(&["--limit", "0"]),
            words(&["--pool", "zz"]),
            words(&["--snapshot", "zz"]),
            words(&["--offset", "1"]),
            words(&["--source", "nosuch"]),
        ];
        endings.extend(sources.iter().map(|source| words(&["--source", source])));
        let mut bases = vec![help.command.clone()];
        bases.extend(
            help.examples
                .iter()
                .filter(|example| example.starts_with(&help.command))
                .map(|example| without_source(example)),
        );
        if let Some(id) = help.examples.first().and_then(|example| example.get(2)) {
            bases.extend(help.sections.iter().map(|section| {
                vec![
                    verb.clone(),
                    entity.clone(),
                    id.clone(),
                    section.word.clone(),
                ]
            }));
        }
        bases.sort();
        bases.dedup();
        for call in bases.iter().flat_map(|base| {
            endings
                .iter()
                .map(|ending| [base.as_slice(), ending].concat())
        }) {
            let Some(usage) = refusal(&parser, &call) else {
                continue;
            };
            refusals += 1;
            let reply = serde_json::to_value(biomcp_types::ErrorEnvelope::from(usage))?;
            for name in unknown_names(&parser, (verb, entity), &reply) {
                if !call.contains(&name) {
                    failures.insert(format!("{verb} {entity}: {name}, as in {}", call.join(" ")));
                }
            }
        }
    }
    assert!(refusals > 1000, "only {refusals} refusals read");
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.into_iter().collect::<Vec<_>>().join("\n").into())
    }
}

fn without_source(example: &[String]) -> Vec<String> {
    let mut kept = Vec::new();
    let mut words = example.iter();
    while let Some(word) = words.next() {
        if word == "--source" {
            words.next();
        } else if !word.starts_with("--source=") {
            kept.push(word.clone());
        }
    }
    kept
}

fn refusal(parser: &crate::grammar::Root, call: &[String]) -> Option<biomcp_types::UsageError> {
    let args: Vec<std::ffi::OsString> = call.iter().map(std::ffi::OsString::from).collect();
    match super::parse(parser, &args) {
        Err(cause) => cause.usage,
        Ok(parsed) => {
            let Some(biomcp_query::Action::Run { request, .. }) = parsed.action else {
                return None;
            };
            let (argument, message) = crate::command::saved::fault(&request)?;
            Some(biomcp_types::UsageError::Arguments(
                biomcp_types::UsageArguments {
                    argument: Some(argument),
                    message: Some(message),
                    ..Default::default()
                },
            ))
        }
    }
}

fn unknown_names(
    parser: &Command,
    refused: (&str, &str),
    reply: &serde_json::Value,
) -> Vec<String> {
    let strings = |value: Option<&serde_json::Value>| -> Vec<String> {
        value
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|word| word.as_str().map(str::to_owned))
            .collect()
    };
    let mut texts = strings(reply.pointer("/error/valid_values"));
    for field in ["/error/option", "/error/message"] {
        texts.extend(
            reply
                .pointer(field)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
        );
    }
    for step in reply
        .get("next")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
    {
        let mut call = strings(step.get("args"));
        if let Some(options) = step.get("options").and_then(serde_json::Value::as_object) {
            call.extend(options.keys().cloned());
        }
        texts.push(call.join(" "));
    }
    let mut unknown = Vec::new();
    for text in texts {
        let mut path = refused;
        let mut before = "";
        for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))) {
            if let Some(named) = biomcp_types::COMMANDS
                .iter()
                .find(|command| (command.verb, command.entity) == (before, word))
            {
                path = (named.verb, named.entity);
            }
            if word.starts_with("--") && word.len() > 2 && !takes(parser, path, word) {
                unknown.push(word.to_owned());
            }
            before = word;
        }
    }
    unknown
}

/// Whether a command, or BioMCP itself, has an option of this name.
fn takes(parser: &Command, (verb, entity): (&str, &str), name: &str) -> bool {
    let verb = parser.find_subcommand(verb);
    verb.and_then(|verb| verb.find_subcommand(entity))
        .into_iter()
        .chain(verb)
        .chain([parser])
        .flat_map(Command::get_arguments)
        .any(|argument| {
            argument
                .get_long()
                .into_iter()
                .chain(argument.get_all_aliases().into_iter().flatten())
                .any(|long| name.strip_prefix("--") == Some(long))
        })
}

fn check_command_options(
    parser: &Command,
    via: biomcp_types::Rewrite,
    path: (&str, &str),
    schema: &serde_json::Value,
    command_bases: &[biomcp_types::Request],
    checked: &mut usize,
    failures: &mut Vec<String>,
) {
    let (verb, entity) = path;
    let Some(properties) = schema
        .get("properties")
        .and_then(serde_json::Value::as_object)
    else {
        return;
    };
    for (name, property) in properties {
        if let Some(flags) = property
            .get("x-cli-flags")
            .and_then(serde_json::Value::as_object)
        {
            for (flag, target) in flags {
                *checked += 1;
                let label = format!("{verb} {entity} --{flag} ({name}={target})");
                if property.get("default") != Some(target) {
                    let mut spelled = Vec::new();
                    crate::spell::fields(
                        schema,
                        &serde_json::json!({ name: target }),
                        &mut spelled,
                    );
                    if spelled != [format!("--{flag}")] {
                        failures.push(format!(
                            "{label}: writer spelled {spelled:?} instead of [\"--{flag}\"]"
                        ));
                    }
                }
                match build_option_request(via, path, schema, command_bases, name, target) {
                    Some(request) => {
                        if let Err(error) = round_trip(parser, &request) {
                            failures.push(format!("{label}: {error}"));
                        }
                    }
                    None => failures.push(format!("{label}: no valid request built")),
                }
            }
            continue;
        }
        *checked += 1;
        let samples = option_samples(schema, property);
        let request = samples
            .iter()
            .filter_map(|sample| {
                build_option_request(via, path, schema, command_bases, name, sample)
            })
            .find(|request| carries_non_default(request, name, property))
            .or_else(|| {
                command_bases
                    .iter()
                    .find(|base| carries_non_default(base, name, property))
                    .cloned()
            })
            .or_else(|| {
                samples.iter().find_map(|sample| {
                    build_option_request(via, path, schema, command_bases, name, sample)
                })
            });
        match request {
            Some(request) => {
                if let Err(error) = round_trip(parser, &request) {
                    failures.push(format!("{verb} {entity} {name}: {error}"));
                }
            }
            None => failures.push(format!("{verb} {entity} {name}: no valid request built")),
        }
    }
}

fn round_trip(parser: &Command, request: &biomcp_types::Request) -> Result<(), String> {
    let action = biomcp_query::Action::Run {
        request: request.clone(),
        fresh: false,
    };
    let words = crate::spell::action_args(&action).map_err(|error| error.to_string())?;
    let args: Vec<std::ffi::OsString> = words.iter().map(std::ffi::OsString::from).collect();
    let parsed = super::parse(parser, &args)
        .map_err(|error| format!("reader refused {words:?}: {:?}", error.usage))?;
    let Some(biomcp_query::Action::Run {
        request: read_back, ..
    }) = parsed.action
    else {
        return Err(format!("wrote {words:?}, read back {:?}", parsed.action));
    };
    let expected = super::rewrite::query_value(request).map_err(|error| error.to_string())?;
    let actual = super::rewrite::query_value(&read_back).map_err(|error| error.to_string())?;
    if std::mem::discriminant(&read_back) != std::mem::discriminant(request) || actual != expected {
        return Err(format!(
            "wrote {words:?}, read back {actual} instead of {expected}"
        ));
    }
    Ok(())
}

type CommandRequests =
    std::collections::BTreeMap<(&'static str, &'static str), Vec<biomcp_types::Request>>;

fn harvested_requests(parser: &crate::grammar::Root) -> Result<CommandRequests, String> {
    let mut files = Vec::new();
    collect_yaml(&root().join("tests/cases"), &mut files).map_err(|error| error.to_string())?;
    files.sort();
    let mut commands = Vec::new();
    for help in crate::help::commands(parser).map_err(|error| error.to_string())? {
        commands.extend(help.examples);
    }
    for file in files {
        let text = fs::read_to_string(&file).map_err(|error| error.to_string())?;
        let Ok(case) = serde_saphyr::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        for step in case
            .get("steps")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
        {
            for key in ["run", "mcp"] {
                if let Some(words) = step.get(key).and_then(serde_json::Value::as_array) {
                    let words: Vec<String> = words
                        .iter()
                        .filter_map(|word| word.as_str().map(str::to_owned))
                        .collect();
                    if !words.is_empty() {
                        commands.push(words);
                    }
                }
            }
        }
    }
    let mut grouped: CommandRequests = std::collections::BTreeMap::new();
    let mut shapes = BTreeSet::new();
    for words in commands {
        let shape = command_shape(&words);
        if shapes.contains(&shape) {
            continue;
        }
        let args: Vec<std::ffi::OsString> = words.iter().map(std::ffi::OsString::from).collect();
        if let Ok(parsed) = super::parse(parser, &args)
            && let Some(biomcp_query::Action::Run { request, .. }) = parsed.action
        {
            shapes.insert(shape);
            let entry = grouped.entry(request.path()).or_default();
            if !entry.contains(&request) {
                entry.push(request);
            }
        }
    }
    for requests in grouped.values_mut() {
        requests.sort_by_key(|request| {
            super::rewrite::query_value(request)
                .ok()
                .and_then(|value| value.as_object().map(serde_json::Map::len))
                .unwrap_or(usize::MAX)
        });
    }
    Ok(grouped)
}

fn command_shape(words: &[String]) -> (String, String, Vec<String>) {
    let verb = words.first().cloned().unwrap_or_default();
    let entity = words.get(1).cloned().unwrap_or_default();
    let mut flags: Vec<String> = words
        .iter()
        .skip(2)
        .take_while(|word| word.as_str() != "--")
        .filter(|word| word.starts_with('-'))
        .map(|word| word.split('=').next().unwrap_or(word).to_owned())
        .collect();
    flags.sort();
    flags.dedup();
    (verb, entity, flags)
}

fn collect_yaml(folder: &std::path::Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_yaml(&path, files)?;
        } else if path
            .extension()
            .is_some_and(|ext| ext == "yaml" || ext == "yml")
        {
            files.push(path);
        }
    }
    Ok(())
}

fn carries_non_default(
    request: &biomcp_types::Request,
    name: &str,
    property: &serde_json::Value,
) -> bool {
    let Ok(value) = super::rewrite::query_value(request) else {
        return false;
    };
    match value.get(name) {
        None | Some(serde_json::Value::Null) => false,
        Some(serde_json::Value::Bool(false)) => {
            property.get("default") == Some(&serde_json::json!(true))
        }
        Some(serde_json::Value::Array(items)) if items.is_empty() => false,
        Some(val) => property.get("default") != Some(val),
    }
}

fn option_samples(
    schema: &serde_json::Value,
    property: &serde_json::Value,
) -> Vec<serde_json::Value> {
    use serde_json::{Value, json};
    let resolved = super::validation::resolve(schema, property);
    let array = super::property_type(property) == Some("array");
    let default = property.get("default");
    let mut scalars: Vec<Value> =
        if let Some(choices) = resolved.get("enum").and_then(Value::as_array) {
            choices.clone()
        } else {
            match super::property_type(resolved) {
                Some("boolean") => vec![json!(true), json!(false)],
                Some("integer") => {
                    let min = resolved.get("minimum").and_then(Value::as_u64).unwrap_or(0);
                    let max = resolved
                        .get("maximum")
                        .and_then(Value::as_u64)
                        .unwrap_or(u64::MAX);
                    let def = default.and_then(Value::as_u64).unwrap_or(0);
                    let mut nums = Vec::new();
                    for n in [
                        min.max(1),
                        def.saturating_add(1),
                        min.saturating_add(1),
                        2,
                        1,
                        min,
                    ] {
                        if (min..=max).contains(&n) && !nums.contains(&n) {
                            nums.push(n);
                        }
                    }
                    nums.into_iter().map(Value::from).collect()
                }
                Some("number") => vec![json!(0.5), json!(1.0)],
                Some("string") => [
                    "x",
                    "2024-01-01",
                    "PA1",
                    "1",
                    "BRCA1",
                    "NDA000001",
                    "P000001",
                ]
                .into_iter()
                .map(Value::from)
                .collect(),
                _ => Vec::new(),
            }
        };
    if array {
        scalars = scalars.into_iter().map(|v| Value::Array(vec![v])).collect();
    }
    scalars.sort_by_key(|v| usize::from(default == Some(v)));
    scalars
}

fn build_option_request(
    via: biomcp_types::Rewrite,
    path: (&str, &str),
    schema: &serde_json::Value,
    bases: &[biomcp_types::Request],
    name: &str,
    target: &serde_json::Value,
) -> Option<biomcp_types::Request> {
    for base in bases {
        let Ok(mut candidate) = super::rewrite::query_value(base) else {
            continue;
        };
        if let Some(fields) = candidate.as_object_mut() {
            fields.insert(name.to_owned(), target.clone());
        }
        if let Some(request) = try_with_repair(via, path, schema, candidate, name) {
            return Some(request);
        }
    }
    let required: Vec<&str> = schema
        .get("required")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .collect();
    for base in bases {
        let Ok(base_value) = super::rewrite::query_value(base) else {
            continue;
        };
        let mut fields = serde_json::Map::new();
        for req in &required {
            if let Some(val) = base_value.get(*req) {
                fields.insert((*req).to_owned(), val.clone());
            }
        }
        fields.insert(name.to_owned(), target.clone());
        if let Some(request) =
            try_with_repair(via, path, schema, serde_json::Value::Object(fields), name)
        {
            return Some(request);
        }
    }
    None
}

fn try_with_repair(
    via: biomcp_types::Rewrite,
    path: (&str, &str),
    schema: &serde_json::Value,
    candidate: serde_json::Value,
    name: &str,
) -> Option<biomcp_types::Request> {
    let cause = match super::rewrite::request(via, path.0, path.1, candidate.clone()) {
        Ok(request) => return Some(request),
        Err(cause) => cause,
    };
    let others: Vec<&str> = cause
        .arguments()
        .iter()
        .map(AsRef::as_ref)
        .filter(|arg| *arg != name)
        .collect();
    if others.is_empty() {
        return None;
    }
    let mut trimmed = candidate.clone();
    if let Some(fields) = trimmed.as_object_mut() {
        for other in &others {
            fields.remove(*other);
        }
    }
    if let Ok(request) = super::rewrite::request(via, path.0, path.1, trimmed.clone()) {
        return Some(request);
    }
    let properties = schema
        .get("properties")
        .and_then(serde_json::Value::as_object)?;
    for other in &others {
        let Some(prop) = properties.get(*other) else {
            continue;
        };
        for sample in option_samples(schema, prop) {
            let mut filled = trimmed.clone();
            if let Some(fields) = filled.as_object_mut() {
                fields.insert((*other).to_owned(), sample);
            }
            if let Ok(request) = super::rewrite::request(via, path.0, path.1, filled) {
                return Some(request);
            }
        }
    }
    None
}
