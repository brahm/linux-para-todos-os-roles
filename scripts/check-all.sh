#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

# Runs every check of the CI on the working tree, in the same order, and
# stops at the first that fails. Run it once before opening or updating a
# pull request. The checks of the project (the bora, the workflows and
# the site) come first, then those of the Project Kit.

set -euo pipefail
cd "$(dirname "$0")/.."

step() {
    current=$1
    printf '\n==> %s\n' "$1"
}

# The result is left for the state report and the review gate, with the
# fingerprint of the change (scripts/review.py checked).
current='-'
record() {
    local code=$?
    python3 scripts/review.py checked "$([ "$code" = 0 ] && echo pass || echo fail)" --step "$current" \
        >/dev/null 2>&1 || true
}
trap record EXIT

# --- As conferências do projeto: o bora, os workflows e o site.
step 'bora: formatação'
cargo fmt --all --check

step 'bora: clippy'
cargo clippy --all-targets --locked -- --deny warnings

step 'bora: testes'
cargo test --locked

step 'bora: documentação do código'
RUSTDOCFLAGS='--deny warnings' cargo doc --no-deps --locked

step 'Workflows: YAML válido e actions fixadas por SHA'
python3 scripts/conferir-workflows.py

step 'Testes dos scripts do projeto'
python3 -m unittest discover -s scripts/testes

step 'Script de instalação'
if [ "$(id -u)" = 0 ]; then
    printf '(como root: pulando; o teste confere a recusa sem root, e o CI o roda)\n'
else
    tests/instalar/testar.sh
fi

step 'Site: montagem e links'
site/montar.sh

# Os testes em contêiner baixam imagens, instalam pacotes de verdade e
# levam minutos: só rodam quando pedidos, com BORA_CONTEINER=1 e o docker
# na máquina. O CI sempre os roda.
if [ "${BORA_CONTEINER:-}" = 1 ]; then
    step 'Contêiner: as distros do MVP'
    cargo build --release --locked
    tests/conteiner/todas.sh
else
    printf '\n(sem BORA_CONTEINER=1: pulando os testes em contêiner; o CI os roda)\n'
fi

# --- As conferências do Project Kit.
step 'Backlog register'
python3 scripts/check-backlog.py

step 'Dashboard sources'
python3 scripts/dashboard.py --check

step 'Security register'
python3 scripts/security.py check

step 'Second Brain: notes and their index'
python3 scripts/brain.py check

step 'Pages: links, ids and the decision log'
python3 scripts/check-docs.py

step 'Evidence of the items done'
python3 scripts/check-evidence.py

# Fails while the dashboard was not recorded, or the change has no line in
# HISTORY.md and no entry in the project log. Run this script once the
# records are written.
step 'Records of the set of tasks'
python3 scripts/check-records.py

if command -v reuse >/dev/null; then
    step 'REUSE compliance'
    reuse lint
else
    printf '\n(reuse is not installed: skipping the licence check; the CI runs it)\n'
fi

printf '\nAll checks passed.\n'
