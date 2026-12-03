echo '{"formatt": "md"}' > typo.json
biomcp key list --config typo.json 2>&1 | jq
echo "exit code ${PIPESTATUS[0]}"
rm typo.json
