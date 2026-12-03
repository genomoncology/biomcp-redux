biomcp serach gene BRAF 2>&1 | jq
echo "exit code ${PIPESTATUS[0]}"
biomcp discover BRAF 2>&1 | jq
echo "exit code ${PIPESTATUS[0]}"
