#!/bin/sh
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
#
# Confere que a tag de uma versão começa pela versão do Cargo.toml (F-024
# AC-6), para o `bora versao` dizer o mesmo que a página da versão. O
# workflow de versões roda este script antes de compilar.
#
#   sh install/conferir-tag.sh TAG
set -eu

tag=${1:?uso: conferir-tag.sh TAG}
cargo=$(dirname "$0")/../Cargo.toml
versao=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$cargo" | head -n 1)
[ -n "$versao" ] || { echo "Não achei a versão no $cargo." >&2; exit 1; }
case "$tag" in
    "v$versao" | "v$versao"-*) ;;
    *) echo "A tag $tag não começa por v$versao, a versão do Cargo.toml." >&2; exit 1 ;;
esac
