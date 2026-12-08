biomcp get article 33123537 tldr indexing \
  | jq '.result.items[0] | {status,
    title: .answer.card.title,
    sections: (.answer | del(.card, .resolution)
      | map_values(tostring | .[0:240]))}'
