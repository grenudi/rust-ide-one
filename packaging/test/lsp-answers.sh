#!/bin/bash
# A language server, as pacman installed it, answers LSP's initialize: `lsp-answers.sh SERVER [ARG...]` sends the one
# request framed as LSP and stops the job unless the answer carries the server's capabilities. How the server ends when
# its input closes without shutdown is its own (nil exits 1 then): the answer is the check.
set -euo pipefail
body='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":null,"capabilities":{}}}'
answer="$(printf 'Content-Length: %s\r\n\r\n%s' "${#body}" "$body" | timeout 30 "$@" 2>/dev/null || true)"
grep -q '"capabilities"' <<<"$answer" || { echo "$1 gave no initialize answer: $answer" >&2; exit 1; }
echo "$1 answers initialize"
