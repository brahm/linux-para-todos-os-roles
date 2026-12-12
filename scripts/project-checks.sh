#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

# As conferências do projeto: o bora (formatação, clippy, testes e a
# documentação sem avisos), os workflows, os scripts do projeto, o script
# de instalação e o site, um passo cada. O scripts/check-all.sh roda este
# arquivo primeiro, e o .github/workflows/project.yml roda as mesmas no CI.
# Este arquivo é do projeto: uma atualização do Project Kit não o troca.

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# Rodando sozinho, sem o check-all.sh, que define o step.
type step >/dev/null 2>&1 || step() { printf '\n==> %s\n' "$1"; }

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
