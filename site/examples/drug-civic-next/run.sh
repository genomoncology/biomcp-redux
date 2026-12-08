biomcp get drug vemurafenib civic \
  | jq '{status, evidence: .result.civic.data.evidence.page.total,
    next: [.next[]? | .args | join(" ")][:3]}'
