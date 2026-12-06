#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
exec build/test-venv/bin/python -u tools/native_preview/server.py "$@"
