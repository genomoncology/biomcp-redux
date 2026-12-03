biomcp --help | jq '{status, schema}'
echo "exit code ${PIPESTATUS[0]}"
biomcp -h | jq .status
biomcp | jq .status
biomcp help get gene | jq '{status, command: .result.commands[0].command}'
