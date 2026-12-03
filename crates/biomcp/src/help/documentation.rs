//! Match the site's command reference slugs and guide routes.
use crate::{exit::Status, grammar::Root};
use std::ffi::OsString;

const SITE: &str = "https://biomcp.org";
const ERROR_CODES: &str = "https://biomcp.org/reference/error-codes/";

pub(crate) fn documentation(root: &Root, path: &[String]) -> String {
    match path {
        [] => command_reference(""),
        [topic] if topic == "questions" => format!("{SITE}/reference/entities/"),
        [topic] if topic == "examples" => format!("{SITE}/answers/"),
        [topic] if topic == "exit" => ERROR_CODES.into(),
        [topic] if topic == "sources" => format!("{SITE}/sources/"),
        [topic, ..] if matches!(topic.as_str(), "config" | "network" | "relations") => {
            command_reference(&format!("help-{}", path.join("-")))
        }
        [topic, ..] if topic == "saved" => command_reference("saved"),
        [verb, entity, ..] if verb == "get" && entity == "clingen" => command_reference("get-gene"),
        [verb, entity, _] if verb == "get" => command_reference(&format!("{verb}-{entity}")),
        [topic] if topic == "grant" => command_reference("search-grant"),
        [entity]
            if crate::grammar::command_paths()
                .iter()
                .any(|(verb, name, _)| matches!(*verb, "get" | "search") && entity == name) =>
        {
            format!("{SITE}/user-guide/{entity}/")
        }
        _ if known(root, path) => command_reference(&path.join("-")),
        _ if root
            .find_subcommand("help")
            .is_some_and(|help| known(help, path)) =>
        {
            command_reference(&format!("help-{}", path.join("-")))
        }
        _ => command_reference("help"),
    }
}

pub(crate) fn key_documentation(source: &str) -> String {
    command_reference(&format!("help-key-{source}"))
}

pub(crate) fn argument_documentation(root: &Root, args: &[OsString]) -> Option<String> {
    let mut command = &**root;
    let mut path = Vec::new();
    for word in crate::grammar::command_words(root, args) {
        let Some(child) = command.find_subcommand(word) else {
            break;
        };
        path.push(child.get_name().to_owned());
        command = child;
    }
    match path.as_slice() {
        [] => None,
        [help, target @ ..] if help == "help" => Some(documentation(root, target)),
        _ => Some(documentation(root, &path)),
    }
}

pub(crate) fn error_documentation(status: Status) -> String {
    match status {
        Status::Local => format!("{SITE}/troubleshooting/local-failure/"),
        _ => ERROR_CODES.into(),
    }
}

fn known(root: &clap::Command, path: &[String]) -> bool {
    path.iter()
        .try_fold(root, |node, word| node.find_subcommand(word))
        .is_some()
}

pub(crate) fn command_reference(slug: &str) -> String {
    if slug.is_empty() {
        format!("{SITE}/reference/commands/")
    } else {
        format!("{SITE}/reference/commands/{}/", slug.replace('.', ""))
    }
}
