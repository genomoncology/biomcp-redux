biomcp search trial --condition melanoma --limit 2 --fields nct_id,title \
  | jq '{status, fields, items: .result.items,
    next_keeps: .next[0].args[0]}'
