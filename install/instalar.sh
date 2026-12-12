#!/bin/sh
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
#
# Instala o bora, a ferramenta de terminal do Linux para todos os rolês
# (F-024). Uso:
#
#   curl -fsSL https://raw.githubusercontent.com/brahm/linux-para-todos-os-roles/main/install/instalar.sh | sudo sh
#
# Para uma versão certa, como a de teste:
#
#   curl -fsSL .../instalar.sh | sudo BORA_VERSAO=v0.1.0-teste.1 sh
#
# Antes de instalar, o script confere a soma SHA-256 do binário e a
# atestação de origem do GitHub, com o cosign numa versão fixa, baixado só
# para isso e apagado no fim (D-036, D-047). Nada entra em /usr/local/bin
# se uma das duas não conferir.

set -eu

repositorio=brahm/linux-para-todos-os-roles
arquivo=bora-x86_64-linux
destino=/usr/local/bin/bora

# O cosign que confere a atestação. Subir a versão é trocar as duas linhas,
# com a soma tirada do cosign_checksums.txt da versão nova.
cosign_versao=v3.1.6
cosign_sha256=318a99ade4156a0c4113aa983b46c0a0830fa7896a096c63121ee47b610a94c6

falha() {
    echo "bora: $*" >&2
    exit 1
}

# Primeiro o que não precisa da rede nem do root, para o erro sair antes
# de qualquer download.
versao=${BORA_VERSAO:-}
if [ -n "$versao" ]; then
    # A versão vai na URL e no nome do workflow conferido: só o formato da
    # tag, sem barra, espaço ou outro caractere que mude o caminho.
    case "$versao" in
        v[0-9]*.[0-9]*.[0-9]*) ;;
        *) falha "BORA_VERSAO precisa ser uma tag como v0.1.0 ou v0.1.0-teste.1, e não '$versao'." ;;
    esac
    case "$versao" in
        *[!A-Za-z0-9.-]*) falha "BORA_VERSAO precisa ser uma tag como v0.1.0 ou v0.1.0-teste.1, e não '$versao'." ;;
    esac
fi

[ "$(uname -s)" = Linux ] || falha "o bora roda só no Linux."
[ "$(uname -m)" = x86_64 ] || falha "por enquanto o bora sai só para x86_64, e esta máquina é $(uname -m)."
for programa in curl sha256sum mktemp install; do
    command -v "$programa" >/dev/null 2>&1 || falha "falta o $programa; instale-o pelo gerenciador de pacotes da distro e rode de novo."
done
[ "$(id -u)" = 0 ] || falha "o bora é instalado em $destino, que só o root escreve. Rode o script com sudo: curl -fsSL ... | sudo sh"

# Tudo o que é baixado fica numa pasta temporária própria, apagada no fim,
# dê certo ou não.
pasta=$(mktemp -d)
trap 'rm -rf "$pasta"' EXIT
trap 'exit 1' INT TERM

baixar() {
    # --proto e --tlsv1.2: só HTTPS, também depois de um redirecionamento.
    curl --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "$2" "$1" || falha "não deu para baixar $1."
}

if [ -z "$versao" ]; then
    # A versão mais nova publicada; o GitHub não conta as pré-versões aqui.
    baixar "https://api.github.com/repos/$repositorio/releases/latest" "$pasta/ultima.json"
    versao=$(sed -n 's/^ *"tag_name": *"\([^"]*\)".*/\1/p' "$pasta/ultima.json" | head -n 1)
    case "$versao" in
        v[0-9]*.[0-9]*.[0-9]*) ;;
        *) falha "não achei a versão mais nova do bora; tente de novo com BORA_VERSAO." ;;
    esac
    case "$versao" in
        *[!A-Za-z0-9.-]*) falha "a versão mais nova veio num formato inesperado: '$versao'." ;;
    esac
fi
echo "Instalando o bora $versao."

base="https://github.com/$repositorio/releases/download/$versao"
baixar "$base/$arquivo" "$pasta/$arquivo"
baixar "$base/SHA256SUMS" "$pasta/SHA256SUMS"
baixar "$base/$arquivo.sigstore.json" "$pasta/$arquivo.sigstore.json"

# A soma: a linha do binário no SHA256SUMS, conferida pelo sha256sum.
grep "  $arquivo\$" "$pasta/SHA256SUMS" >"$pasta/soma" || falha "o SHA256SUMS da versão não tem o $arquivo."
(cd "$pasta" && sha256sum -c --quiet soma) || falha "a soma do binário não confere; nada foi instalado."
echo "A soma SHA-256 confere."

# O cosign, conferido pela soma fixa acima antes de rodar.
baixar "https://github.com/sigstore/cosign/releases/download/$cosign_versao/cosign-linux-amd64" "$pasta/cosign"
echo "$cosign_sha256  $pasta/cosign" | sha256sum -c --quiet - || falha "a soma do cosign não confere; nada foi instalado."
chmod 0700 "$pasta/cosign"

# A atestação: feita pelo workflow de versões deste repositório, para esta
# tag, e assinada pelo GitHub Actions. O HOME vai para a pasta temporária:
# o cosign guarda ali a raiz de confiança do Sigstore, e o root não escreve
# na pasta pessoal de ninguém (D-010), mesmo com um sudo que mantém o HOME.
HOME="$pasta" "$pasta/cosign" verify-blob-attestation \
    --bundle "$pasta/$arquivo.sigstore.json" \
    --type slsaprovenance1 \
    --certificate-oidc-issuer https://token.actions.githubusercontent.com \
    --certificate-identity "https://github.com/$repositorio/.github/workflows/versao.yml@refs/tags/$versao" \
    "$pasta/$arquivo" >/dev/null 2>"$pasta/cosign.log" ||
    { cat "$pasta/cosign.log" >&2; falha "a atestação de origem não confere; nada foi instalado."; }
echo "A atestação de origem confere: o binário saiu do workflow de versões do $repositorio."

# A troca é de uma vez: a cópia nova fica ao lado e o mv a põe no lugar,
# sem deixar um bora pela metade se algo parar no meio.
install -d -m 0755 "$(dirname "$destino")"
install -m 0755 "$pasta/$arquivo" "$destino.novo"
mv -f "$destino.novo" "$destino"

"$destino" versao
echo "Pronto. Rode 'bora ajuda' para ver os comandos."
