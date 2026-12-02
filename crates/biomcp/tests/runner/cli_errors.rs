//! The CLI error reply, diagnostic and exit status are independently observable.
use super::{launch::Environment, transcript::trial};
use libtest_mimic::Trial;
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

pub(super) fn trials() -> Vec<Trial> {
    let mut trials = Vec::new();
    for format in ["json", "md"] {
        trials.push(trial(format!("cli-errors/usage-{format}"), move || {
            let env = Environment::new()?;
            reply(
                &env,
                &["version", "--typo"],
                format,
                2,
                "usage.arguments",
                "biomcp help",
            )
        }));
        trials.push(trial(format!("cli-errors/config-{format}"), move || {
            let env = Environment::new()?;
            env.config(&json!({"command_timeout_seconds": 0}))?;
            reply(
                &env,
                &["health"],
                format,
                5,
                "local.failure",
                "command_timeout_seconds",
            )
        }));
        trials.push(trial(format!("cli-errors/skill-{format}"), move || {
            let env = Environment::new()?;
            reply(
                &env,
                &["skill", "overview"],
                format,
                2,
                "usage.arguments",
                "biomcp skill",
            )
        }));
    }
    trials
}

fn reply(
    env: &Environment,
    args: &[&str],
    format: &str,
    exit: i32,
    code: &str,
    fix: &str,
) -> Check {
    let args: Vec<_> = args
        .iter()
        .copied()
        .chain(["--format", format])
        .map(str::to_owned)
        .collect();
    let output = env.command(env!("CARGO_BIN_EXE_biomcp"), &args).output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let streams = if format == "json" {
        serde_json::from_str::<Value>(&stdout)
            .is_ok_and(|value| value.pointer("/error/code") == Some(&json!(code)))
            && stderr.lines().count() == 1
    } else {
        stdout.is_empty() && stderr.starts_with("# Error\n")
    };
    if output.status.code() != Some(exit)
        || !streams
        || !stderr.contains(code)
        || !stderr.contains(fix)
    {
        return Err(format!("status: {}; stdout: {stdout:?}; stderr: {stderr:?}", output.status).into());
    }
    Ok(())
}
