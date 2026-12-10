#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

# Liga no GitHub o que só o dono do repositório pode ligar (C-005, C-006):
# guarda o token da revisão automática e cria a regra da main, que passa a
# aceitar só pull requests com as conferências deste projeto passando
# (D-018).
#
# Uso: scripts/configurar-github.sh [opções do scripts/setup-github.sh]
#
# Rode no seu computador, na raiz do projeto, com o GitHub CLI (gh) já
# autenticado. O trabalho é todo do scripts/setup-github.sh, do Project
# Kit; este script só entrega a ele os nomes das conferências exigidas,
# para a lista morar num lugar só. Um teste confere que cada nome daqui
# existe num workflow (scripts/testes/test_configurar_github.py).
#
# O token é digitado no terminal, sem aparecer, e vai direto para o
# GitHub: nunca passa por uma conversa nem por um arquivo. Para ver o que
# seria feito sem mudar nada, acrescente --dry-run.

set -euo pipefail
cd "$(dirname "$0")/.."

exec scripts/setup-github.sh \
    --check 'Review' \
    --check 'Backlog, dashboard, pages, records and licences' \
    --check 'bora: formatação, clippy e testes' \
    --check 'Workflows: YAML válido e actions fixadas por SHA' \
    --check 'Site: montagem e links' \
    --check 'Contêiner: as distros do MVP' \
    "$@"
