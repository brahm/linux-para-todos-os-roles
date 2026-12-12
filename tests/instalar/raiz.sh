#!/bin/sh
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
#
# Confere, como root e com a rede, o que o instalar.sh faz quando uma
# conferência falha e quando tudo confere (F-024 AC-3 a AC-5). Usa a
# versão v0.1.0 de verdade e um curl falso na frente do PATH,
# que estraga um download de cada vez. A instalação que dá certo é também
# a prova da versão publicada (F-030) e do workflow que a publica com a
# soma e a atestação de origem (C-020).
#
# Instala o bora em /usr/local/bin: roda só numa máquina descartável, como
# o runner do CI, e só com BORA_TESTE_RAIZ=1.
set -eu

[ "${BORA_TESTE_RAIZ:-}" = 1 ] || {
    echo "Este teste instala o bora em /usr/local/bin: rode só numa máquina descartável, com BORA_TESTE_RAIZ=1." >&2
    exit 2
}
[ "$(id -u)" = 0 ] || { echo "Rode como root." >&2; exit 2; }

raiz=$(cd "$(dirname "$0")/../.." && pwd)
script=$raiz/install/instalar.sh
destino=/usr/local/bin/bora
versao=v0.1.0
curl_real=$(command -v curl)
falsos=$(mktemp -d)
trap 'rm -rf "$falsos"' EXIT
falhas=0

# O curl falso: passa tudo ao curl de verdade e, conforme o MODO, estraga
# um arquivo depois de baixado. O cosign baixado fica guardado para os
# outros casos não baixarem 147 MB de novo.
cat >"$falsos/curl" <<FIM
#!/bin/sh
set -eu
saida= endereco=
anterior=
for arg in "\$@"; do
    [ "\$anterior" = -o ] && saida=\$arg
    anterior=\$arg
    endereco=\$arg
done
# A tag pedida no teste da atestação não existe: os arquivos vêm da que existe.
real=\$(printf '%s' "\$endereco" | sed 's|/download/v0.1.0-outra/|/download/$versao/|')
case "\$real" in
    */cosign-linux-amd64)
        [ -f "$falsos/cosign" ] || "$curl_real" --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "$falsos/cosign" "\$real"
        cp "$falsos/cosign" "\$saida" ;;
    *) "$curl_real" --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "\$saida" "\$real" ;;
esac
case "\${MODO:-}:\$real" in
    soma:*/SHA256SUMS) echo "0000000000000000000000000000000000000000000000000000000000000000  bora-x86_64-linux" >"\$saida" ;;
    cosign:*/cosign-linux-amd64) echo "não é o cosign" >"\$saida" ;;
esac
FIM
chmod 0755 "$falsos/curl"

# caso NOME CODIGO TRECHO [VAR=VALOR...]: roda o script com uma pasta
# temporária vazia e confere o código, a mensagem e que a pasta ficou vazia.
caso() {
    nome=$1 codigo=$2 trecho=$3
    shift 3
    temporaria=$(mktemp -d)
    saida=$(env PATH="$falsos:$PATH" TMPDIR="$temporaria" "$@" sh "$script" 2>&1 </dev/null) && obtido=0 || obtido=$?
    sobra=$(ls -A "$temporaria")
    rmdir "$temporaria" 2>/dev/null || rm -rf "$temporaria"
    if [ "$obtido" = "$codigo" ] && printf '%s' "$saida" | grep -qF -- "$trecho" && [ -z "$sobra" ]; then
        echo "ok: $nome"
    else
        echo "FALHOU: $nome saiu com $obtido, sobrou '$sobra': $saida"
        falhas=$((falhas + 1))
    fi
}

[ -e "$destino" ] && { echo "Já existe um $destino: este teste precisa de uma máquina sem o bora." >&2; exit 2; }

# F-024 AC-5: tudo confere, o binário entra de uma vez e o script mostra a
# versão. Vem primeiro: se ele passa, a rede e a raiz de confiança do
# Sigstore funcionam, e as recusas abaixo são das conferências.
caso "instalação" 0 "bora 0.1.0" BORA_VERSAO=$versao
[ -x "$destino" ] || { echo "FALHOU: o $destino não foi instalado"; falhas=$((falhas + 1)); }
[ -e "$destino.novo" ] && { echo "FALHOU: sobrou o $destino.novo"; falhas=$((falhas + 1)); }

# Daqui em diante, nada pode tocar no /usr/local/bin: um marcador no lugar
# do bora mostra se algum caso o trocou.
echo marcador >"$destino"

# F-024 AC-3: a soma que não confere para antes do cosign.
caso "soma errada" 1 "a soma do binário não confere" MODO=soma BORA_VERSAO=$versao
# F-024 AC-4: o cosign que não tem a soma fixa não roda, e a pasta temporária some.
caso "cosign errado" 1 "a soma do cosign não confere" MODO=cosign BORA_VERSAO=$versao
# F-024 AC-3: a atestação é da tag v0.1.0, e não da tag pedida.
caso "atestação de outra tag" 1 "a atestação de origem não confere" BORA_VERSAO=v0.1.0-outra
[ "$(cat "$destino")" = marcador ] || { echo "FALHOU: um caso com erro trocou o $destino"; falhas=$((falhas + 1)); }
[ -e "$destino.novo" ] && { echo "FALHOU: um caso com erro deixou o $destino.novo"; falhas=$((falhas + 1)); }
rm -f "$destino"

[ "$falhas" = 0 ] || exit 1
echo "O instalar.sh para em cada conferência que falha e instala quando tudo confere."
