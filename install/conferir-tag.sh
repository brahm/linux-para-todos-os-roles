#!/bin/sh
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
#
# Confere que a tag de uma versão é igual à versão do Cargo.toml, com o v
# na frente (F-024 AC-6), para o `bora versao` dizer o mesmo que a página
# da versão. Uma pré-versão leva o sufixo no Cargo.toml também
# (`version = "0.2.0-teste.1"` para a tag v0.2.0-teste.1): sem ele, o
# binário de teste se diria a versão final, e o `bora atualizar` nunca a
# ofereceria a quem tem a de teste (B-019). O workflow de versões roda
# este script antes de compilar.
#
#   sh install/conferir-tag.sh TAG
set -eu

tag=${1:?uso: conferir-tag.sh TAG}
cargo=$(dirname "$0")/../Cargo.toml
versao=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$cargo" | head -n 1)
[ -n "$versao" ] || { echo "Não achei a versão no $cargo." >&2; exit 1; }
case "$tag" in
    "v$versao") ;;
    *) echo "A tag $tag não é v$versao, a versão do Cargo.toml." >&2; exit 1 ;;
esac
