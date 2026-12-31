#!/usr/bin/env bash
# Copyright 2026 opendal-contrib authors
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ "$(uname -s)" != "Linux" || "$(uname -m)" != "x86_64" ]]; then
  echo "scripts/test-foundationdb.sh supports Linux x86_64 only" >&2
  exit 1
fi

if [[ -n "${TMPDIR:-}" && "${TMPDIR}" != /* ]]; then
  TMPDIR="$(cd "$TMPDIR" && pwd)"
  export TMPDIR
fi
tmp_dir="$(mktemp -d "${TMPDIR:-/tmp}/opendal-foundationdb-test.XXXXXX")"
tmp_dir="$(cd "$tmp_dir" && pwd)"

# Bound every fdbcli call and the live test process so a lost cluster cannot
# hang cleanup. The live test bound includes normal compilation headroom and
# can be overridden for controlled timeout checks.
fdbcli_timeout="${OPENDAL_FOUNDATIONDB_FDBCLI_TIMEOUT:-5s}"
test_timeout="${OPENDAL_FOUNDATIONDB_TEST_TIMEOUT:-900s}"

fdb_version="7.3.69"
fdb_base_url="https://github.com/apple/foundationdb/releases/download/${fdb_version}"
libfdb_sha256="7ceb4b1ed4a8646fa57a3d3dbc3f009143424648aa525f24f0498f8650f5e8fc"
fdbcli_sha256="c679051460b7c6f630213f443c523b8881403d4d8d9ce397aa584e12fed65888"
fdbserver_sha256="490dd8de050b3883103ae7513deacde332c75e9a5f06e1897360d21f438b1e17"

server_pid=""
cleanup() {
  local status=$?
  trap - EXIT INT TERM HUP
  if [[ -n "$server_pid" ]] && kill -0 "$server_pid" 2>/dev/null; then
    kill "$server_pid" 2>/dev/null || true
    wait "$server_pid" 2>/dev/null || true
  fi
  if [[ $status -ne 0 && -s "$tmp_dir/server.log" ]]; then
    echo "FoundationDB server log:" >&2
    tail -n 100 "$tmp_dir/server.log" >&2 || true
  fi
  rm -rf "$tmp_dir"
  exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP

mkdir -p "$tmp_dir/bin" "$tmp_dir/lib" "$tmp_dir/data" "$tmp_dir/logs"

download() {
  local asset="$1"
  local sha256="$2"
  curl --fail --silent --show-error --location --retry 3 --retry-delay 2 --max-time 180 \
    --output "$tmp_dir/$asset" "${fdb_base_url}/${asset}"
  echo "${sha256}  ${tmp_dir}/${asset}" | sha256sum -c - >/dev/null
}

download libfdb_c.x86_64.so "$libfdb_sha256"
download fdbcli.x86_64 "$fdbcli_sha256"
download fdbserver.x86_64 "$fdbserver_sha256"

mv "$tmp_dir/libfdb_c.x86_64.so" "$tmp_dir/lib/libfdb_c.x86_64.so"
ln -s libfdb_c.x86_64.so "$tmp_dir/lib/libfdb_c.so"
chmod +x "$tmp_dir/fdbcli.x86_64" "$tmp_dir/fdbserver.x86_64"
mv "$tmp_dir/fdbcli.x86_64" "$tmp_dir/bin/fdbcli"
mv "$tmp_dir/fdbserver.x86_64" "$tmp_dir/bin/fdbserver"

export FDB_CLIENT_LIB_PATH="$tmp_dir/lib"
export LIBRARY_PATH="$tmp_dir/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
export LD_LIBRARY_PATH="$tmp_dir/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

port="$(python3 - <<'PY'
import socket

with socket.socket() as sock:
    sock.bind(("127.0.0.1", 0))
    print(sock.getsockname()[1])
PY
)"
cluster_id="$(python3 -c 'import secrets; print(secrets.token_hex(4))')"
printf 'opendal:%s@127.0.0.1:%s\n' "$cluster_id" "$port" >"$tmp_dir/fdb.cluster"

run_fdbcli() {
  timeout --kill-after=2s "$fdbcli_timeout" \
    "$tmp_dir/bin/fdbcli" -C "$tmp_dir/fdb.cluster" "$@"
}

"$tmp_dir/bin/fdbserver" \
  -p "127.0.0.1:${port}" \
  -d "$tmp_dir/data" \
  -L "$tmp_dir/logs" \
  -C "$tmp_dir/fdb.cluster" >"$tmp_dir/server.log" 2>&1 &
server_pid=$!

configured=0
output=""
status=0
deadline=$((SECONDS + 30))
while (( SECONDS < deadline )); do
  if ! kill -0 "$server_pid" 2>/dev/null; then
    echo "FoundationDB server exited before configuration on loopback port ${port}" >&2
    exit 1
  fi
  set +e
  output="$(run_fdbcli --exec "configure new single memory" 2>&1)"
  status=$?
  set -e
  if [[ $status -eq 0 && "$output" == *"Database created"* ]]; then
    configured=1
    break
  fi
  if [[ "$output" == *"already configured"* ]]; then
    configured=1
    break
  fi
  sleep 0.2
done
if [[ $configured -ne 1 ]]; then
  echo "FoundationDB did not accept configuration on loopback port ${port} (status ${status}): $output" >&2
  exit 1
fi

available=0
deadline=$((SECONDS + 30))
while (( SECONDS < deadline )); do
  if ! kill -0 "$server_pid" 2>/dev/null; then
    echo "FoundationDB server exited before becoming available" >&2
    exit 1
  fi
  set +e
  run_fdbcli --exec "status json" >"$tmp_dir/status.json" 2>"$tmp_dir/status.err"
  status=$?
  set -e
  if [[ $status -eq 0 ]] && python3 - "$tmp_dir/status.json" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    status = json.load(file)
available = status.get("client", {}).get("database_status", {}).get("available")
raise SystemExit(0 if available is True else 1)
PY
  then
    available=1
    break
  fi
  sleep 0.2
done
if [[ $available -ne 1 ]]; then
  echo "FoundationDB did not become available on loopback port ${port} (status ${status})" >&2
  if [[ -s "$tmp_dir/status.err" ]]; then
    tail -n 50 "$tmp_dir/status.err" >&2
  fi
  exit 1
fi

export OPENDAL_FOUNDATIONDB_CONFIG_PATH="$tmp_dir/fdb.cluster"
export OPENDAL_FOUNDATIONDB_ROOT="opendal-live"
cd "$repo_root"
timeout --kill-after=10s "$test_timeout" \
  cargo test --test live -- --ignored --nocapture
