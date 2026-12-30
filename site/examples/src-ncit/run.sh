biomcp search drug --target SOS1 \
  | jq '{status, page: .result.drugs.page,
    drugs: [.result.drugs.items[]
      | {name, other_names, target, url}]}'
