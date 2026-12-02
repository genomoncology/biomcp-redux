//! Process options share one declaration with installed replay discovery.
use clap::{Arg, ArgAction, Command, builder::TypedValueParser};
use std::path::PathBuf;

/// Shared literal semantics for actual booleans; fixed-value enum switches opt out.
pub(crate) fn boolean_argument(argument: Arg) -> Arg {
    argument
        .action(ArgAction::SetTrue)
        .num_args(0..=1)
        .require_equals(true)
        .default_missing_value("true")
}

pub(crate) fn boolean_value(argument: &Arg, value: Option<&std::ffi::OsString>) -> bool {
    matches!(argument.get_action(), ArgAction::SetTrue)
        && argument.is_require_equals_set()
        && value.is_some_and(|value| matches!(value.to_str(), Some("true" | "false")))
}

pub(crate) fn command() -> Command {
    let mut root = Command::new("biomcp")
        .disable_help_flag(true)
        .disable_help_subcommand(true)
        .disable_version_flag(true)
        .arg_required_else_help(true)
        .subcommand_required(true);
    root = root.arg(
        Arg::new("format")
            .long("format")
            .help("Choose JSON or Markdown output; configuration can change the default.")
            .default_value("json")
            .global(true)
            .value_parser(["json", "md"]),
    );
    root = root.arg(
        Arg::new("disable-sources")
            .long("disable-sources")
            .help("Exclude source names or source terms groups. Example: --disable-sources civic.")
            .global(true)
            .num_args(1)
            .value_delimiter(',')
            .action(ArgAction::Append),
    );
    // Help names each search's row fields; the option stays out of every command's help.
    root = root.arg(
        Arg::new("fields")
            .long("fields")
            .hide(true)
            .help("Keep only these row fields, or dotted paths inside them, of a search or a named section. Example: --fields nct_id,title.")
            .global(true)
            .num_args(1)
            .value_delimiter(',')
            .action(ArgAction::Append),
    );
    root = root.arg(
        Arg::new("source_pacing")
            .long("source-pacing")
            .help(
                "Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.",
            )
            .global(true),
    );
    for name in ["config", "replay", "record", "case-cache", "observe"] {
        root = root.arg(
            Arg::new(name)
                .long(name)
                .hide(name != "config")
                .help("Read configuration from this file. Example: --config config.json.")
                .global(true)
                .value_parser(clap::value_parser!(PathBuf)),
        );
    }
    for name in ["offline", "fresh"] {
        root = root.arg(boolean_argument(
            Arg::new(name)
                .long(name)
                .help(if name == "offline" {
                    "Read local data without source requests."
                } else {
                    "Request fresh source data instead of cached replies."
                })
                .global(true)
                .overrides_with(name),
        ));
    }
    case_choices(root)
}

/// Apply the same choice matching to every parser-owned enum, including local commands.
pub(super) fn case_choices(command: Command) -> Command {
    command
        .mut_args(|argument| {
            let parser = argument.get_value_parser();
            let Some(choices) = parser.possible_values().map(Iterator::collect::<Vec<_>>) else {
                return argument;
            };
            let strings = parser.type_id() == clap::builder::ValueParser::string().type_id();
            let argument = argument.ignore_case(true);
            if strings {
                let canonical = choices.clone();
                argument.value_parser(clap::builder::PossibleValuesParser::new(choices).map(
                    move |text| {
                        canonical
                            .iter()
                            .find(|choice| choice.matches(&text, true))
                            .map_or(text.clone(), |choice| choice.get_name().to_owned())
                    },
                ))
            } else {
                argument
            }
        })
        .mut_subcommands(case_choices)
}

/// The configuration field IDs keep the old spelling while the public flags use dashes.
pub(super) fn renamed(
    root: &Command,
    command: &Command,
    path: &[&str],
    spelling: &str,
    args: &[std::ffi::OsString],
) -> Option<biomcp_types::UsageArguments> {
    use biomcp_types::{ErrorMessage, Step, StepKind, UsageArguments};
    let old = spelling.split('=').next()?;
    let id = old.strip_prefix("--")?;
    if !matches!(
        id,
        "source_pacing" | "http_max_calls" | "http_max_connections"
    ) {
        return None;
    }
    let option = root
        .get_arguments()
        .chain(command.get_arguments())
        .find(|argument| {
            argument.get_id() == id
                && argument
                    .get_long()
                    .is_some_and(|long| long == id.replace('_', "-"))
        })?;
    let new = format!("--{}", option.get_long()?);
    let corrected = corrected_call(root, args, old, &new, id).unwrap_or_else(|| {
        path.iter()
            .copied()
            .map(Box::from)
            .chain([new.clone().into_boxed_str(), "<value>".into()])
            .collect()
    });
    Some(UsageArguments {
        argument: Some(old.into()),
        message: Some(ErrorMessage::ArgumentUnknown),
        valid_values: Some([biodata::Text::new(&new).ok()?].into()),
        next: vec![Step {
            kind: StepKind::Configure,
            args: corrected,
            options: Default::default(),
        }],
    })
}

fn corrected_call(
    root: &Command,
    args: &[std::ffi::OsString],
    old: &str,
    new: &str,
    id: &str,
) -> Option<Box<[Box<str>]>> {
    let mut words = args
        .iter()
        .map(|word| word.to_str())
        .collect::<Option<Vec<_>>>()?;
    let index = words
        .iter()
        .take_while(|word| **word != "--")
        .position(|word| word.split('=').next() == Some(old))?;
    let value = words[index].split_once('=').map(|(_, value)| value);
    let input = value.or_else(|| words.get(index + 1).copied())?;
    if id == "source_pacing" {
        let pacing = crate::config::file::pacing(serde_json::from_str(input).ok()?).ok()?;
        biomcp_query::sources::source_pacing(&pacing).ok()?;
    } else {
        input.parse::<std::num::NonZeroUsize>().ok()?;
    }
    let option = value.map_or_else(|| new.to_owned(), |value| format!("{new}={value}"));
    words[index] = &option;
    root.clone()
        .try_get_matches_from(std::iter::once("biomcp").chain(words.iter().copied()))
        .ok()?;
    Some(words.into_iter().map(Box::from).collect())
}
