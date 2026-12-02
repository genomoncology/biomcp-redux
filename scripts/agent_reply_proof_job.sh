#!/usr/bin/env bash
set -euo pipefail

case "${1:-focused}" in
  focused)
    make fmt test-wait-check
    cargo clippy --locked -p biomcp --test cases --test tools -- -D warnings
    ;;
  witness) make fmt ;;
  *) exit 2 ;;
esac

python3 scripts/trials.py mcp-parity/recent/skill-guide \
  --case-file drug/civic-evidence-maximum.yaml --case-file drug/civic-evidence-na.yaml \
  --case-file pathway/validation.yaml --case-file trial/sites/spaced-radius.yaml \
  --case-file disease/curation-title-prefix.yaml \
  --case-file article/search/europepmc-deadline-recovery.yaml \
  --case-file article/fulltext/broken-license.yaml \
  --case-file drug/safety-signals-quarter.yaml --case-file diagnostic/pma-parent-summary.yaml

if [[ "${1:-focused}" == focused ]]; then
  python3 scripts/trials.py \
    --case-file variant/civic-evidence-status.yaml --case-file drug/civic-claim-page-next.yaml \
    --case-file pathway-sections/all.yaml --case-file diagnostic/pma.yaml \
    --case-file drug/fda-safety-signals.yaml --case-file drug/fda-safety-signals-seed.yaml
  cargo test --locked -p biomcp --test ratchets
  make catalog-size schema-release-check docs-check
fi
