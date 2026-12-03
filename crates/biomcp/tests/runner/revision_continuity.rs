//! Combined source observations through the CLI and typed tools.

use super::response_cases::checked_transcript;
use libtest_mimic::Trial;
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

pub(super) fn trials() -> Vec<Trial> {
    vec![
        super::transcript_trial("drug-approvals/source-revisions-overlapping-pages", || {
            overlapping_pages().map_err(|error| error.to_string().into())
        }),
        super::transcript_trial("disease-orphadata/source-revisions-independent-exports", || {
            independent_exports().map_err(|error| error.to_string().into())
        }),
    ]
}

fn overlapping_pages() -> Check {
    let args = [
        "search", "drug", "--source", "drugsfda", "--applicant", "SANDOZ",
        "--sort", "original-approval", "--limit", "50",
    ];
    let expect = json!({
        "/sources/0/notices/*/message": {"includes": "--sort original-approval: openFDA cannot sort on one submission, so BioMCP read only 514 distinct applications out of 515 reported by openFDA and ordered them by original_approval date, newest first, ties by application number; applications without one come last."},
        "/status": "partial",
        "/page/returned": 50,
        "/result/total": 514
    });
    checked_transcript(
        "drug/sponsor-original-approval",
        |_, record| {
            if let Some(id) = record.pointer_mut("/exchanges/0/body/value/results/0/application_number")
                && *id == "NDA021877"
            {
                *id = json!("NDA021817");
            }
        },
        json!({
            "feature": "drug-approvals",
            "story": "A repeated application at the page boundary leaves the whole-set order partial.",
            "live_check": "Synthetic page overlap in a saved FDA search.",
            "config": {"mcp_tool_mode": "typed", "mcp_typed_output_schema": true},
            "steps": [
                {"run": args, "expect": expect},
                {"mcp_call": {"name": "drug", "arguments": {"action": "search", "search": {
                    "source": "drugsfda", "applicant": "SANDOZ", "sort": "original-approval", "limit": 50
                }}}, "expect": expect}
            ]
        }),
    )?;
    Ok(())
}

fn independent_exports() -> Check {
    let expect = json!({
        "/status": "complete",
        "/result/items/0/attribution": {"omits": ["release", "version"]},
        "/result/items/0/export_attributions/prevalence/release": "2026-06-23 07:57:58",
        "/result/items/0/export_attributions/prevalence/version": "1.3.42 / 4.1.8 [2025-03-03]",
        "/result/items/0/export_attributions/onset_and_inheritance/release": "2026-06-23 07:57:51",
        "/result/items/0/export_attributions/onset_and_inheritance/version": "OTHER-SYNTHETIC-RELEASE",
        "/result/items/0/inheritance": ["Autosomal dominant"]
    });
    checked_transcript(
        "disease/orphadata-synthetic",
        |_, record| {
            if record["url"].as_str().is_some_and(|url| url.ends_with("en_product9_ages.xml"))
                && let Some(Value::String(body)) = record.pointer_mut("/exchanges/0/body/value")
            {
                *body = body.replacen("version=\"1.3.42 / 4.1.8 [2025-03-03]\"", "version=\"OTHER-SYNTHETIC-RELEASE\"", 1);
            }
        },
        json!({
            "feature": "disease-orphadata",
            "story": "A reader can distinguish the releases of the prevalence and age and inheritance exports.",
            "live_check": "Synthetic Orphadata exports with different release versions.",
            "config": {"mcp_tool_mode": "typed", "mcp_typed_output_schema": true},
            "steps": [
                {"run": ["sync", "orphadata"], "expect": {"/status": "complete", "/result/rows": 4}},
                {"run": ["get", "disease", "Orphanet:900001", "prevalence", "--source", "orphadata"], "expect": expect},
                {"mcp_call": {"name": "disease", "arguments": {"action": "get", "get": {
                    "id": "Orphanet:900001", "section": "prevalence", "source": "orphadata"
                }}}, "expect": expect}
            ]
        }),
    )?;
    Ok(())
}
