#!/usr/bin/env bash
set -euo pipefail

echo "[lint] checking required files"
required=(
  README.md
  CODEX_MASTER_PROMPT.md
  config/endpoints.yaml
  config/strategy.yaml
  config/tokens.allowlist.json
  config/pools.allowlist.json
)

for f in "${required[@]}"; do
  [[ -f "$f" ]] || { echo "missing: $f"; exit 1; }
done

echo "[lint] checking json format"
python3 - <<'PY'
import json
for path in ["config/tokens.allowlist.json", "config/pools.allowlist.json"]:
    with open(path, "r", encoding="utf-8") as f:
        json.load(f)
print("json ok")
PY

echo "[lint] done"
