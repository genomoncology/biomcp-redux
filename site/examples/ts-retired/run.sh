biomcp search trial --mutation "BRAF V600E" 2>&1 | jq
echo "exit code ${PIPESTATUS[0]}"
