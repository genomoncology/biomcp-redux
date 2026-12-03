#!/bin/sh
# Capture and replay the public MyChem name lookups on this checkout.
set -eu
export RUSTUP_TOOLCHAIN=1.95.0
export CARGO_BUILD_JOBS="${PM_JOB_CORES:-4}"
if [ "${1:-live}" = focused ]; then
    make fmt test-wait-check
    cargo clippy --locked -p biomcp-adapters -p biomcp-query -- -D warnings
    cargo test --locked -p biomcp --test cases -- /drug/ --test-threads "$CARGO_BUILD_JOBS"
fi
cargo build --locked -q -p biomcp --bin biomcp
binary="${CARGO_TARGET_DIR:-target}/debug/biomcp"
capture="$(mktemp -d /tmp/biomcp-mychem-names.XXXXXX)"
printf 'MyChem capture: %s\n' "$capture"
export XDG_CACHE_HOME="$capture/cache"
export XDG_CONFIG_HOME="$capture/config"
export XDG_DATA_HOME="$capture/data"
mkdir "$XDG_CONFIG_HOME"
printf '{}\n' > "$XDG_CONFIG_HOME/empty.json"
for drug in aspirin metformin; do
    for mode in record replay; do
        "$binary" --config "$XDG_CONFIG_HOME/empty.json" "--$mode" "$capture/$drug" get drug "$drug" > "$capture/$drug-$mode.json"
        jq -c --arg drug "$drug" --arg mode "$mode" '{drug: $drug, mode: $mode, status, sources: [.sources[] | {source, state, count, retrieved_count, notices}], id: .result.header.id, resolution: .result.header.name_resolution}' "$capture/$drug-$mode.json"
    done
    printf '%s MyChem discovery requests: ' "$drug"
    find "$capture/$drug/mychem" -type f -exec jq -r 'select(.url | contains("/query?")) | .exchanges[] | .status' {} + | wc -l
done
