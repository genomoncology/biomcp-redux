biomcp get protein P15056 interactions --section-limit 3 \
  | jq '{status, sources: [.sources[] | {source, state}],
    result: (.result | tostring | .[0:900])}'
