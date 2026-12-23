#!/bin/sh
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
#
# Confere a parte do instalar.sh que não precisa da rede nem do root
# (F-024 AC-1 e F-024 AC-2): a versão fora do formato e a falta do root param o
# script antes de qualquer download. Roda como pessoa comum; a instalação
# de ponta a ponta é conferida no workflow de versões, depois da tag.
set -eu

raiz=$(cd "$(dirname "$0")/../.." && pwd)
falhas=0

# espera CODIGO TRECHO [VAR=VALOR]: roda o script com o ambiente dado e
# confere o código de saída e um trecho da mensagem de erro.
espera() {
    codigo=$1 trecho=$2
    shift 2
    saida=$(env "$@" sh "$raiz/install/instalar.sh" 2>&1 </dev/null) && obtido=0 || obtido=$?
    if [ "$obtido" = "$codigo" ] && printf '%s' "$saida" | grep -qF -- "$trecho"; then
        echo "ok: $* -> $trecho"
    else
        echo "FALHOU: $* saiu com $obtido: $saida"
        falhas=$((falhas + 1))
    fi
}

if [ "$(id -u)" = 0 ]; then
    echo "Rode como pessoa comum: o teste confere a recusa sem root." >&2
    exit 2
fi

espera 1 "BORA_VERSAO precisa ser" BORA_VERSAO=0.1.0
espera 1 "BORA_VERSAO precisa ser" BORA_VERSAO=v0.1.0/../x
espera 1 "BORA_VERSAO precisa ser" "BORA_VERSAO=v0.1.0 x"
espera 1 "BORA_VERSAO precisa ser" BORA_VERSAO=latest
espera 1 "Rode o script com sudo" BORA_VERSAO=v0.1.0-teste.1
espera 1 "Rode o script com sudo" BORA_VERSAO=

# F-024 AC-6: o workflow de versões recusa a tag que não é igual à
# versão do Cargo.toml. Uma pré-versão leva o sufixo no Cargo.toml também,
# para o binário dizer a versão certa e o `bora atualizar` oferecer a
# final a quem tem a de teste (B-019).
versao=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$raiz/Cargo.toml" | head -n 1)
tag() {
    esperado=$1 tag=$2
    sh "$raiz/install/conferir-tag.sh" "$tag" >/dev/null 2>&1 && obtido=0 || obtido=1
    if [ "$obtido" = "$esperado" ]; then
        echo "ok: tag $tag -> $esperado"
    else
        echo "FALHOU: a tag $tag deu $obtido, e devia dar $esperado"
        falhas=$((falhas + 1))
    fi
}
tag 0 "v$versao"
tag 1 "v$versao-teste.1"
tag 1 "$versao"
tag 1 "v${versao}0"
tag 1 "v9$versao"

[ "$falhas" = 0 ] || exit 1
echo "O instalar.sh recusa o que devia, e a tag que não bate com o Cargo.toml também."
