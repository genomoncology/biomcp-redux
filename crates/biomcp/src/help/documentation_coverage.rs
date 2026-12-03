//! Check the command's links against the files from which the site derives its routes.
use super::{
    COMMAND_REFERENCE, credential_documentation_reference, documentation, documentation_reference,
    key_documentation,
};
use std::{collections::BTreeSet, process::Command};

#[expect(
    clippy::disallowed_methods,
    reason = "The proof can select a docs revision from Git"
)]
pub(crate) fn check() -> Result<(), Box<dyn std::error::Error>> {
    let revision = std::env::var("BIOMCP_DOCS_SITE_REF")
        .unwrap_or_else(|_| "origin/ticket/0401-refresh-docs-site".into());
    let routes = site_routes(&revision)?;
    let root = crate::grammar::root().map_err(|_| "help grammar unavailable")?;
    let base = url::Url::parse(COMMAND_REFERENCE)?;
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
    println!("Checked {} help link pairs against {revision}", links.len());
    Ok(())
}

fn site_routes(revision: &str) -> Result<BTreeSet<String>, Box<dyn std::error::Error>> {
    // Match site/scripts/pages.mjs. The generated command pages are committed under this root.
    let root = "site/src/content/docs/";
    let files = Command::new("git")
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
