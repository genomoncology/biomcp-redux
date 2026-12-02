//! Match the site's command reference slugs and guide routes.
const SITE: &str = "https://biomcp.org";

pub(crate) fn documentation(root: &crate::grammar::Root, path: &[String]) -> String {
    match path {
        [] => command_reference(""),
        [topic] if topic == "questions" => format!("{SITE}/reference/entities/"),
        [topic] if topic == "examples" => format!("{SITE}/answers/"),
        [topic] if topic == "exit" => format!("{SITE}/reference/error-codes/"),
        [topic] if topic == "sources" => format!("{SITE}/sources/"),
        [topic, ..] if matches!(topic.as_str(), "config" | "network" | "relations") => {
            command_reference(&format!("help-{}", path.join("-")))
        }
        [topic, ..] if topic == "saved" => command_reference("saved"),
        [verb, entity] if verb == "get" && entity == "clingen" => command_reference("get-gene"),
        [verb, entity, _] if verb == "get" => command_reference(&format!("{verb}-{entity}")),
        [topic] if topic == "grant" => command_reference("search-grant"),
        [entity]
            if crate::grammar::command_paths()
                .iter()
                .any(|(_, name, _)| entity.as_str() == *name) =>
        {
            format!("{SITE}/user-guide/{entity}/")
        }
        [topic, ..]
            if topic == "help"
                && path
                    .iter()
                    .try_fold(&**root, |node, word| node.find_subcommand(word))
                    .is_none() =>
        {
            command_reference("help")
        }
        _ => command_reference(&path.join("-")),
    }
}

pub(crate) fn key_documentation(source: &str) -> String {
    command_reference(&format!("help-key-{source}"))
}

fn command_reference(slug: &str) -> String {
    if slug.is_empty() {
        format!("{SITE}/reference/commands/")
    } else {
        format!("{SITE}/reference/commands/{slug}/")
    }
}
