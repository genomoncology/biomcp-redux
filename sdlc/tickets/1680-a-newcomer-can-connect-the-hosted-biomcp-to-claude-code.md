# 1680 — A newcomer can connect the hosted BioMCP to Claude Code

Status: COMPLETE.
Landed: 19aee39e1416d14c16782180bab72adae0f7bcbf

## Outcome

A newcomer can connect the hosted BioMCP to Claude Code from our own pages, finds the right screen in Claude at once, and knows what to do when the sign-in ends on a page that can't connect to localhost.

## Why

On December 27, 2026 a first-time user tried it with only our pages and stopped in three places:

1. "Connect an agent" covers only your own installed copy. The hosted service has no Claude Code steps, only a link to Claude's docs.
2. "Connect your AI app" says "find where you add a custom connector" and gives no address.
3. Signing in from a phone, or for a Claude Code that runs on another computer, ends on a browser page that can't connect to localhost. No page mentions it.

## Change

Three pages' worth of text at most, in plain words, short sentences and the style of the page around it. No code, no new page, no new component.

**`site/src/content/docs/getting-started/mcp-clients.mdx`** ("Connect an agent")

- A new section, `## Use the hosted service in Claude Code`, before "Add the server". Nothing to install. The two commands, each in its own `sh` block, because the first one wraps:

  ```sh
  claude mcp add --scope user --transport http biomcp https://biomcp.org/mcp
  claude mcp login biomcp
  ```

- It says that the second command opens a sign-in with Google, that `--scope user` makes BioMCP available in every folder (without it, only in the folder where you ran the command), and that `claude mcp list` shows whether it is connected.
- One sentence: if you added BioMCP in the Claude app and use the same Claude account in Claude Code, it is already there.
- Under it, `### If the sign-in page can't connect to localhost`. This happens when the browser is on a phone or on another computer than Claude Code, and the sign-in itself can still have worked. What to do: keep the terminal with `claude mcp login` open, copy the whole address of the page that failed from the browser's address bar, and paste it where the terminal says "Or paste the redirect URL here:". If no browser opens, open the link that the command prints. Say also that this address is good for one sign-in only and should go nowhere but that terminal.
- The first paragraph, the title in `head`, the description, the goal and the reader still say what the page now holds.

**`site/src/content/docs/getting-started/use-the-mcp.mdx`** ("Connect your AI app")

- Step 1 gives Claude's address, [claude.ai/customize/connectors](https://claude.ai/customize/connectors), and its buttons: "+ Add", then "Add custom connector". Other apps keep the present words.
- On a Claude Team or Enterprise plan an owner adds BioMCP for the organization first, and then each member opens the same address and clicks "Connect". This replaces the general sentence about work accounts only as far as Claude goes.
- The Claude Code link goes to the new section, not to Claude's docs.
- "If something goes wrong" gets one line for the localhost page, with a link to the new part.

Set `verified` to 2026-12-27 on both pages.

## Checked before this was filed

- December 27, 2026, Claude Code 2.1.358, in an empty settings folder: `claude mcp add` with and without `--scope user`; `claude mcp login biomcp`, with and without `--no-browser`, prints a link to biomcp.org, waits, and shows "Or paste the redirect URL here:". A wrong address gets a refusal and the question again. Not tried to the end, because that needs a person's Google account.
- Claude's own help page gives the connector address, the buttons and the Team and Enterprise steps: https://support.claude.com/en/articles/11175166-get-started-with-custom-connectors-using-remote-mcp

## Not in this ticket

A table in the terminal in place of JSON, other clients' hosted steps, and any change to the live site. It goes out with a normal update.

## Proof

- `make docs-check` and the site's own checks pass.
- Both pages looked at on a phone and a desktop, light and dark: the commands can be read and copied, and nothing runs off the page.
