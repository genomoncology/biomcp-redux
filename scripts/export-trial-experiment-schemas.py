"""Run the experiment's focused adapter tests and return the generated schema diff."""
import base64
import gzip
import subprocess
import textwrap

subprocess.run(["cargo", "test", "--locked", "-p", "biomcp-adapters", "-p", "biomcp-types",
                "--test", "ctgov_refusals", "--test", "nci_trial_protocol",
                "--test", "custom_refusals", "--test", "adverse_event_contracts"], check=True)
subprocess.run(["make", "schema-generate"], check=True)
patch = subprocess.check_output(["git", "diff", "--binary", "--", "crates/biomcp-types/schemas"])
encoded = base64.b64encode(gzip.compress(patch, mtime=0)).decode()
for line in textwrap.wrap(encoded, 1000):
    print("SCHEMA_PATCH " + line)
print("Exported generated schema diff.")
subprocess.run(["cargo", "check", "--locked", "-p", "biomcp-query"], check=True)
subprocess.run(["cargo", "test", "--locked", "-p", "biomcp-adapters", "--lib", "dropped_fields"], check=True)
