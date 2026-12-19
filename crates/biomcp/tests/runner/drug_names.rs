//! One CLI trial so a resolver change reports the whole set of disagreements.
//! Each line holds the literal argv (including source, omitted for default),
//! its fixture owner and the identity assertions, independent of the YAML verdict.
use super::{
    Step, assertions, drug_approvals::openfda_names, drug_label, launch, network_stub::Stub,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Checks = BTreeMap<String, Value>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    ticket: u16,
    case: String,
    run: Vec<String>,
    expect: Checks,
    #[serde(default)]
    exit: i32,
    wrong: Option<Wrong>,
    branch: Option<u16>,
    needs_recording: Option<String>,
}

// A known discrepancy excuses only the observed answer, never a broken replay.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wrong {
    reason: String,
    exit: i32,
    observed: Checks,
}

pub(super) fn trial() -> libtest_mimic::Trial {
    super::transcript_trial("drug-name-get/resolution-table", || {
        let mut failures = Vec::new();
        let mut checked = 0;
        for (index, line) in include_str!("drug_names.jsonl").lines().enumerate() {
            let result = serde_json::from_str::<Row>(line)
                .map_err(|e| e.to_string())
                .and_then(|row| {
                    check(&row)
                        .map_err(|e| format!("{} {:?} ({}): {e}", row.ticket, row.run, row.case))
                });
            match result {
                Ok(true) => checked += 1,
                Ok(false) => (),
                Err(error) => failures.push(format!("line {}: {error}", index + 1)),
            }
        }
        if checked == 0 {
            failures.push("no recorded names checked".into());
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(failures.join("\n").into())
        }
    })
}

fn fixture(case: &str) -> Result<(launch::Environment, Stub), String> {
    match case {
        "biologic-suffix" => drug_label::environment(drug_label::biologic_suffix_stub()?),
        "openfda-only" => openfda_names::khondaya_stub(),
        "generic-products" => openfda_names::generic_stub(),
        _ => Err(format!("unknown stub {case}")),
    }
}

fn check(row: &Row) -> Result<bool, String> {
    if row.expect.is_empty() || row.run.is_empty() || row.ticket == 0 {
        return Err("missing command, ticket or expected answer".into());
    }
    if let Some(reason) = &row.needs_recording {
        if reason.trim().is_empty() || !row.case.is_empty() || row.wrong.is_some() {
            return Err("a recording gap needs a reason and no fixture or verdict".into());
        }
        return Ok(false);
    }
    if row.case == "expired-mychem" {
        let (reply, exit) = super::source_age::named_calls::with_expired_mychem(&row.run)?;
        let bytes = serde_json::to_vec(&reply).map_err(|e| e.to_string())?;
        // A stale hit can be partial, an unread miss failed (1087).
        return verdict(row, exit, &bytes);
    }
    if let Some(stub) = row.case.strip_prefix("stub/") {
        let (env, server) = fixture(stub)?;
        let result = compare(row, &env, &[]);
        server.finish()?;
        return result;
    }
    let cases = launch::fixtures().join("cases");
    // Activate the incoming cases together when 1604 lands.
    if row.branch == Some(1604) && !cases.join("drug/fda-crl.yaml").exists() {
        return Ok(false);
    }
    let case = super::read_case(&cases.join(format!("{}.yaml", row.case)))?;
    let env = launch::Environment::new().map_err(|e| e.to_string())?;
    env.case_config(&case).map_err(|e| e.to_string())?;
    if row.run.iter().any(|word| word == "--offline") {
        return compare(row, &env, &[]);
    }
    let replay = super::response_cases::replay(&env, case.replay.as_deref(), case.cache_acquired)?;
    let globals = env.globals(replay.as_deref(), false);
    if replay.is_none() {
        return Err("no offline fixture".into());
    }
    for step in case.steps {
        if let Some(args) = step.run {
            if args == row.run {
                break;
            }
            if args.first().is_some_and(|s| s == "sync") {
                super::trial_get::command(&env, &args, &globals, step.exit)?;
            }
        }
    }
    compare(row, &env, &globals)
}

fn compare(row: &Row, env: &launch::Environment, globals: &[String]) -> Result<bool, String> {
    let args = launch::arguments(&row.run, globals);
    let mut command = env.command(env!("CARGO_BIN_EXE_biomcp"), &args);
    let output = super::execution::output(&mut command, None)?;
    verdict(row, output.status.code(), &output.stdout)
}

fn verdict(row: &Row, actual: Option<i32>, stdout: &[u8]) -> Result<bool, String> {
    let matches = |exit, checks: &Checks| -> Result<(), String> {
        if row.case != "expired-mychem" && actual != Some(exit) {
            return Err(format!("expected exit {exit}, got {actual:?}"));
        }
        let step: Step = serde_json::from_value(json!({"run":row.run,"expect":checks}))
            .map_err(|e| e.to_string())?;
        assertions::check(stdout, &step, &assertions::prepare(&step)?)
    };
    match (matches(row.exit, &row.expect), &row.wrong) {
        (Ok(()), Some(_)) => Err("now correct, remove wrong mark".into()),
        (Err(_), Some(wrong)) if !wrong.reason.trim().is_empty() && !wrong.observed.is_empty() => {
            matches(wrong.exit, &wrong.observed).map(|()| true)
        }
        (result, _) => result.map(|()| true),
    }
}
