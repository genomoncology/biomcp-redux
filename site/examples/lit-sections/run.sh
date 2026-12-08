biomcp get article 33123537 tldr indexing \
  | jq '.result.items[0] | {status,
    tldr: {state: .sections.tldr.state, text: .sections.tldr.data.text},
    indexing: {state: .sections.indexing.state,
      mesh: [.sections.indexing.data.mesh[]?.descriptor][:5]}}'
