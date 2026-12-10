#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
#
# Roda tests/conteiner/testar.sh num contêiner de cada distro do MVP
# (C-010, D-032), com o bora de target/release. Precisa do docker e de um
# `cargo build --release` antes. Segue para a próxima imagem quando uma
# falha, e sai com 1 se alguma falhou.
#
#   cargo build --release && tests/conteiner/todas.sh [IMAGEM...]

set -uo pipefail
cd "$(dirname "$0")/../.."

imagens=("$@")
if [ ${#imagens[@]} -eq 0 ]; then
    imagens=(ubuntu:24.04 ubuntu:26.04 debian:13 fedora:45 archlinux:latest)
fi

# Os nomes de pacote do Pronto para estudar de cada distro, que o
# testar.sh confere sem instalar (R-001).
nomes=$(mktemp -d)
trap 'rm -rf "$nomes"' EXIT
python3 tests/conteiner/nomes.py roles/pronto-para-estudar/role.toml "$nomes" || exit 1
chmod -R a+rX "$nomes"

falharam=()
for imagem in "${imagens[@]}"; do
    printf '\n==> %s\n' "$imagem"
    if ! docker run --rm \
        -v "$PWD:/repo:ro" -v "$PWD/target/release:/bora:ro" -v "$nomes:/nomes:ro" \
        "$imagem" /repo/tests/conteiner/testar.sh; then
        falharam+=("$imagem")
    fi
done

if [ ${#falharam[@]} -gt 0 ]; then
    printf '\nFalharam: %s\n' "${falharam[*]}"
    exit 1
fi
printf '\nTodas as distros passaram.\n'
