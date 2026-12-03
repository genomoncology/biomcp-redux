//! Render help for the CLI and MCP with their own available commands.
use super::{Encoding, Outcome};
use biomcp_types::{Envelope, HelpQuery, Status};
use std::io;

pub(super) fn help_response(
    root: &crate::grammar::Root,
    path: Vec<String>,
    encoding: Encoding,
) -> io::Result<Outcome> {
    let mcp = matches!(encoding, Encoding::Mcp);
    let mut help = if mcp && path == ["skill", "render"] {
        crate::help::guide::mcp_skill_guide()?
    } else {
        crate::help::dispatch(root, &path)?
    };
    // Saved work is command-line only, so only the command line's root help names it.
    if !mcp && path.is_empty() {
        help.commands.push(crate::saved_help::root_help());
    }
    let reply = Envelope::new(Status::Complete, HelpQuery { command: path }, Some(help));
    encoding.encode_help(&reply, || {
        crate::help::documentation(root, &reply.query.command)
    })
}
