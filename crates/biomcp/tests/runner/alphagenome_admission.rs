//! Prove that score fields and refused tensor positions reach CLI and typed MCP.
use super::{SECTION, changed_messages, configured_environment, fixture, invoke, page_args};
use crate::runner::{launch::Environment, mcp};
use serde_json::{Value, json};

pub(super) fn check() -> Result<(), String> {
    for (mode, field, omitted) in [
        ("", "", ""),
        ("variant", "variant", ""),
        ("track", "tracks.0.name", ""),
        ("gene", "genes.0.gene_id", ""),
        ("endedness", "tracks.0.endedness", "track/endedness"),
        (
            "ontology",
            "tracks.0.ontology_term.ontology_type",
            "track/ontology_term",
        ),
        (
            "biosample",
            "tracks.0.biosample.type",
            "track/biosample/type",
        ),
        ("gene-strand", "genes.0.strand", "gene/strand"),
    ] {
        let fixture = fixture(changed_messages(mode), 200)?;
        let env = configured_environment(&fixture, true)?;
        let args = [
            "get",
            "variant",
            "CA123643",
            "alphagenome",
            "--section-limit",
            "1",
        ]
        .map(str::to_owned);
        let reply = invoke(&env, &args, 0)?;
        let status = if !field.is_empty() && omitted.is_empty() {
            "partial"
        } else {
            "complete"
        };
        score_status(&env, &reply, mode, status)?;
        if field.is_empty() {
            fixture.finish().map_err(|e| e.to_string())?;
            continue;
        }
        let scorer = format!("{SECTION}/data/scorers/0");
        check_row(&reply, &scorer, mode, field, omitted)?;
        let next = invoke(&env, &page_args(&reply)?, 0)?;
        let expected_returned = usize::from(!matches!(mode, "gene" | "variant"));
        if next.pointer(&format!("{scorer}/page/offset")) != Some(&json!(1))
            || next.pointer(&format!("{scorer}/page/returned")) != Some(&json!(expected_returned))
            || next.pointer(&format!("{SECTION}/data/scorers/1/rows/0/gene/gene_id"))
                != Some(&json!("ENSG00000100000"))
        {
            return Err(format!(
                "{mode} shifted native positions or refused a valid sibling"
            ));
        }
        fixture.finish().map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn check_row(
    reply: &Value,
    scorer: &str,
    mode: &str,
    field: &str,
    omitted: &str,
) -> Result<(), String> {
    let expected = format!("scorers.0.{field}");
    let problems = reply
        .get("problems")
        .and_then(Value::as_array)
        .ok_or("missing field problem")?;
    if problems.len() != 1
        || problems.first().and_then(|problem| problem.get("field")) != Some(&json!(expected))
    {
        return Err(format!(
            "{mode} lost its single scoped field problem: {problems:?}"
        ));
    }
    if omitted.is_empty() {
        if reply.pointer(&format!("{scorer}/page/returned")) != Some(&json!(0))
            || reply.pointer(&format!("{scorer}/rows")).is_some()
        {
            return Err(format!("{mode} admitted a scalar with invalid identity"));
        }
    } else if reply.pointer(&format!("{scorer}/rows/0/tensor_index")) != Some(&json!([0, 0, 0]))
        || reply
            .pointer(&format!("{scorer}/rows/0/{omitted}"))
            .is_some()
    {
        return Err(format!(
            "{mode} lost its scalar or retained the invalid field"
        ));
    }
    Ok(())
}

fn score_status(
    env: &Environment,
    reply: &Value,
    mode: &str,
    expected: &str,
) -> Result<(), String> {
    let request = mcp::request(
        json!(1),
        "tools/call",
        json!({
            "name":"variant","arguments":{"action":"get","get":{
                "id":"CA123643","section":["alphagenome"],"section_limit":1
            }}
        }),
    );
    let frames = mcp::exchange(env, &[request])?;
    let result = frames
        .first()
        .and_then(|frame| frame.get("result"))
        .ok_or("missing typed AlphaGenome result")?;
    let typed = mcp::one_value(result)?;
    for response in [reply, &typed] {
        let status = response.get("status").and_then(Value::as_str);
        if status != Some(expected) {
            return Err(format!("{mode} reported status {status:?}"));
        }
    }
    Ok(())
}
