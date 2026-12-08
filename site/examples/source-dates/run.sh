biomcp get gene BRAF clingen \
  | jq '[.sources[] | {source, state, copies,
    dates: [.notices[]? | select(.data_date) | .message]}]'
