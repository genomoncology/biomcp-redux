//! User-visible guidance for invalid input and commands waiting for data.
use super::{Check, Environment, trial};
use libtest_mimic::Trial;
use serde_json::{Value, json};

pub(super) fn trials() -> Vec<Trial> {
    let trials = vec![
        trial("cli-errors/flag-like-gene-input", flag_like_input),
        trial("cli-errors/config-file-path", config_file),
        trial("cli-errors/empty-key-input", empty_key),
        trial("cli-errors/skill-install-path", skill_install),
        trial("cli-errors/unknown-command-word", unknown_command),
        trial("cli-errors/bare-usage", bare_usage),
        trial("cli-errors/retired-cache-clear", cache_clear),
    ];
    #[cfg(unix)]
    let trials = trials.into_iter().chain(terminal::trials()).collect();
    trials
}

fn run(env: &Environment, args: &[&str]) -> std::io::Result<std::process::Output> {
    let args: Vec<_> = args.iter().map(|word| (*word).to_owned()).collect();
    env.command(env!("CARGO_BIN_EXE_biomcp"), &args).output()
}

fn check(output: &std::process::Output, exit: i32, text: &str) -> Check {
    if output.status.code() == Some(exit) && String::from_utf8_lossy(&output.stderr).contains(text)
    {
        return Ok(());
    }
    Err(format!("expected exit {exit} and {text:?} on stderr: {output:?}").into())
}

fn flag_like_input() -> Check {
    let env = Environment::new()?;
    let proxy = std::net::TcpListener::bind("127.0.0.1:0")?;
    proxy.set_nonblocking(true)?;
    env.config(&json!({
        "proxy": format!("http://{}", proxy.local_addr()?),
        "command_timeout_seconds": 1
    }))?;
    for (words, invalid) in [
        (vec!["get", "gene", "-"], "-"),
        (vec!["get", "gene", "--", "--unknown"], "--unknown"),
    ] {
        let output = run(&env, &words)?;
        let value: Value = serde_json::from_slice(&output.stdout)?;
        if output.status.code() != Some(2)
            || value.pointer("/error/option") != Some(&json!(invalid))
        {
            return Err(format!("expected usage refusal for {invalid:?}: {value}").into());
        }
    }
    match proxy.accept() {
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => Ok(()),
        _ => Err("invalid gene input reached the proxy".into()),
    }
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
    use crate::runner::network_stub::{self, Stub};
    use libtest_mimic::Trial;
    use serde_json::json;
    use std::{fs::File, process::Stdio, sync::mpsc, time::Duration};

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
        let mut master = File::from(terminal.master);
        std::io::Write::write_all(&mut master, b"\x04")?;
        let output = command.wait_with_output(child)?;
        check(&output, 0, "waiting for MCP requests")?;
        if !output.stdout.is_empty() || output.stderr.iter().filter(|&&b| b == b'\n').count() != 1 {
            return Err("expected one terminal notice on stderr".into());
        }
        Ok(())
    }

    fn download() -> Check {
        let env = Environment::new()?;
        let (hold, held) = mpsc::channel::<()>();
        let peer = Stub::for_source(
            "storage.googleapis.com",
            "text/tab-separated-values",
            move |request| {
                let withdrawn = request.contains("withdrawn.txt");
                if !withdrawn {
                    // Keep the first download in progress past the notice threshold.
                    let _ = held.recv_timeout(Duration::from_secs(2));
                }
                network_stub::body(withdrawn)
            },
        )?;
        let ca = env.root().join("ca.pem");
        std::fs::write(&ca, &peer.certificate)?;
        env.config(&json!({"proxy":format!("http://{}",peer.address),"ca_bundle":ca}))?;
        let args = ["search", "gene", "BRAF"].map(str::to_owned);
        let terminal = nix::pty::openpty(None, None)?;
        let mut command = env.command(env!("CARGO_BIN_EXE_biomcp"), &args);
        let first = command.stdin(File::from(terminal.slave)).output()?;
        check(&first, 0, "First-time download")?;
        let warm = command.output()?;
        drop(hold);
        peer.finish()?;
        if first.stderr.iter().filter(|&&b| b == b'\n').count() != 1
            || !warm.status.success()
            || !warm.stderr.is_empty()
        {
            return Err("expected one notice on a cold download and silence on a warm read".into());
        }
        Ok(())
    }
}
