//! User-visible guidance for invalid input and commands waiting for data.
use super::{Check, Environment, trial};
use libtest_mimic::Trial;
use serde_json::{Value, json};

pub(super) fn trials() -> Vec<Trial> {
    let mut trials = vec![
        trial("cli-errors/flag-like-gene-input", flag_like_input),
        trial("cli-errors/config-file-path", config_file),
        trial("cli-errors/empty-key-input", empty_key),
        trial("cli-errors/skill-install-path", skill_install),
        trial("cli-errors/unknown-command-word", unknown_command),
        trial("cli-errors/bare-usage", bare_usage),
        trial("cli-errors/retired-cache-clear", cache_clear),
    ];
    #[cfg(unix)]
    trials.extend(terminal::trials());
    trials
}

fn run(env: &Environment, args: &[&str]) -> std::io::Result<std::process::Output> {
    let args: Vec<_> = args.iter().map(|word| (*word).to_owned()).collect();
    env.command(env!("CARGO_BIN_EXE_biomcp"), &args).output()
}

fn check(output: &std::process::Output, exit: i32, text: &str) -> Check {
    if output.status.code() == Some(exit) && String::from_utf8_lossy(&output.stderr).contains(text) {
        return Ok(());
    }
    Err(format!("expected exit {exit} and {text:?} on stderr: {output:?}").into())
}

fn flag_like_input() -> Check {
    let env = Environment::new()?;
    for (words, invalid) in [
        (vec!["get", "gene", "-", "--offline"], "-"),
        (vec!["get", "gene", "--offline", "--", "--unknown"], "--unknown"),
    ] {
        let output = run(&env, &words)?;
        let value: Value = serde_json::from_slice(&output.stdout)?;
        if output.status.code() != Some(2)
            || value.pointer("/error/option") != Some(&json!(invalid))
        {
            return Err(format!("expected usage refusal for {invalid:?}: {value}").into());
        }
    }
    Ok(())
}

fn config_file() -> Check {
    let env = Environment::new()?;
    let path = env.root().join("broken.json");
    let path = path.to_str().ok_or("configuration path")?;
    let args = ["health", "--config", path];
    check(&run(&env, &args)?, 5, path)?;
    std::fs::write(path, "{")?;
    check(&run(&env, &args)?, 5, path)
}

fn empty_key() -> Check {
    check(
        &run(&Environment::new()?, &["key", "set", "oncokb"])?,
        2,
        "API key",
    )
}

fn skill_install() -> Check {
    let env = Environment::new()?;
    let path = env.root().join("not-a-directory");
    std::fs::write(&path, "")?;
    let path = path.to_str().ok_or("skill path")?;
    check(&run(&env, &["skill", "install", path])?, 5, path)
}

fn unknown_command() -> Check {
    let output = run(&Environment::new()?, &["serach"])?;
    check(&output, 2, "serach")?;
    check(&output, 2, "biomcp help search")
}

fn bare_usage() -> Check {
    let output = run(&Environment::new()?, &[])?;
    let usage = String::from_utf8(output.stdout)?;
    if output.status.success() && usage.lines().count() == 2 && usage.contains("biomcp --help") {
        return Ok(());
    }
    Err("bare invocation should print a two-line usage and help pointer".into())
}

fn cache_clear() -> Check {
    check(
        &run(&Environment::new()?, &["cache", "clear"])?,
        2,
        "biomcp store clean",
    )
}

#[cfg(unix)]
mod terminal {
    use super::{Check, Environment, check, trial};
    use libtest_mimic::Trial;
    use std::{fs::File, process::Stdio};

    pub(super) fn trials() -> [Trial; 2] {
        [
            trial("cli-errors/serve-terminal", serve),
            trial("cli-errors/first-download-terminal", download),
        ]
    }

    fn serve() -> Check {
        let env = Environment::new()?;
        let terminal = nix::pty::openpty(None, None)?;
        let mut command = env.command(env!("CARGO_BIN_EXE_biomcp"), &["serve".into()]);
        let child = command
            .stdin(File::from(terminal.slave))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        std::io::Write::write_all(&mut File::from(terminal.master), b"\x04")?;
        let output = command.wait_with_output(child)?;
        check(&output, 0, "waiting for MCP requests")?;
        if !output.stdout.is_empty() || output.stderr.iter().filter(|&&b| b == b'\n').count() != 1 {
            return Err("expected one terminal notice on stderr".into());
        }
        Ok(())
    }

    fn download() -> Check {
        let env = Environment::new()?;
        let replay = crate::runner::response_cases::replay(&env, Some("gene/main"), false)?;
        let mut args = env.globals(replay.as_deref(), false);
        args.extend(["get".into(), "gene".into(), "BRAF".into()]);
        let terminal = nix::pty::openpty(None, None)?;
        let mut command = env.command(env!("CARGO_BIN_EXE_biomcp"), &args);
        let first = command.stdin(File::from(terminal.slave)).output()?;
        check(&first, 0, "First-time download")?;
        let warm = command.output()?;
        if first.stderr.iter().filter(|&&b| b == b'\n').count() != 1
            || !warm.status.success()
            || !warm.stderr.is_empty()
        {
            return Err("expected one notice on a cold download and silence on a warm read".into());
        }
        Ok(())
    }
}
