#!/bin/sh
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
#
# Aplica, confere e desfaz de verdade um rolê de teste dentro de um
# contêiner descartável de uma distro do MVP (C-010, D-032), como root.
# Roda o bora já compilado, montado em /bora, e o repositório em /repo;
# o tests/conteiner/todas.sh monta os dois e chama este script em cada
# imagem.
#
# Nunca rode este script fora de um contêiner: ele instala e remove
# pacotes e escreve em /etc.
set -eu

bora=/bora/bora
roles=/repo/tests/conteiner/roles

falhar() {
    echo "FALHOU: $*" >&2
    exit 1
}

# Olha o arquivo, e não o command -v: o shell guarda o caminho de um
# programa que já achou, e diria que o tree continua lá depois de removido.
tem_tree() {
    [ -e /usr/bin/tree ]
}

. /etc/os-release
echo "== $PRETTY_NAME"

# Uma imagem de cada distro é onde a leitura do dpkg, do rpm e do pacman
# roda contra o banco de verdade. O SUDO_UID é o que o sudo deixa.
echo "== O inventário lê os pacotes desta distro (F-042 AC-1) e fica com quem chamou o sudo (F-045 AC-2)"
case "$ID" in
    ubuntu | debian) banco=dpkg ;;
    fedora) banco=rpm ;;
    arch) banco=pacman ;;
    *) falhar "distro sem banco de pacotes conhecido: $ID" ;;
esac
pessoa=$(id -u nobody)
SUDO_UID=$pessoa "$bora" inventario --gravar /var/tmp/maquina.json
[ "$(stat -c %u:%g:%a /var/tmp/maquina.json)" = "$pessoa:$(id -g nobody):600" ] ||
    falhar "o dono ou o modo do inventário está errado: $(stat -c %u:%g:%a /var/tmp/maquina.json)"
grep -q "\"banco\": \"$banco\"" /var/tmp/maquina.json || falhar "o inventário não traz o banco $banco"
grep -A1 '"nome": "bash"' /var/tmp/maquina.json | grep -Eq '"versao": "[0-9]' ||
    falhar "o inventário não traz a versão do bash"
rm /var/tmp/maquina.json

echo "== O rolê gravado por uma resposta também fica com quem chamou o sudo (F-050 AC-10)"
pasta=$(mktemp -d)
{ echo '````toml'; cat "$roles/conteiner/role.toml"; echo '````'; } >"$pasta/resposta.txt"
(cd "$pasta" && echo s | SUDO_UID=$pessoa "$bora" criar --resposta resposta.txt)
for gravado in "$pasta/conteiner" "$pasta/conteiner/role.toml"; do
    [ "$(stat -c %u:%g "$gravado")" = "$pessoa:$(id -g nobody)" ] ||
        falhar "o dono de $gravado está errado: $(stat -c %u:%g "$gravado")"
done
rm -r "$pasta"

echo "== Como root, o servidor MCP e o agente recusam (F-060 AC-17)"
for pedido in "mcp" "criar algo --agente claude-code"; do
    # shellcheck disable=SC2086  # as palavras são os argumentos
    if "$bora" $pedido </dev/null >/tmp/root.txt 2>&1; then
        falhar "o bora $pedido rodou como root"
    fi
    grep -q "não roda como root" /tmp/root.txt || falhar "a recusa do bora $pedido não diz o motivo"
done

# A imagem do Arch vem sem a base de pacotes sincronizada, e no Arch só se
# sincroniza junto com a atualização inteira. Uma máquina de verdade já
# tem a base.
if [ "$ID" = arch ]; then
    pacman -Syu --noconfirm >/dev/null
fi

tem_tree && falhar "a imagem já tem o tree, e o teste não diria nada"

echo "== Um nome de pacote inexato é recusado antes de instalar (B-012)"
if "$bora" aplicar --sim "$roles/nome-inexato"; then
    falhar "o bora aplicou um pacote que não existe com o nome exato"
fi
tem_tree && falhar "o nome inexato instalou o tree"

echo "== Aplicar"
"$bora" aplicar --sim "$roles/conteiner"
tem_tree || falhar "o tree não foi instalado"
[ -f /etc/bora-teste.conf ] || falhar "o arquivo não foi escrito"
[ -d /var/tmp/bora-teste ] || falhar "o comando não rodou"
[ -e /etc/bora-teste-gnome.conf ] && falhar "o passo do GNOME valeu sem GNOME"

echo "== Conferir"
"$bora" conferir "$roles/conteiner"

echo "== Desfazer"
"$bora" desfazer --sim
tem_tree && falhar "o tree continua instalado"
[ -e /etc/bora-teste.conf ] && falhar "o arquivo continua lá"
[ -e /var/tmp/bora-teste ] && falhar "a pasta continua lá"

echo "== Conferir depois de desfazer"
if "$bora" conferir "$roles/conteiner"; then
    falhar "o conferir disse que o rolê desfeito está aplicado"
fi

echo "== Nada mais a desfazer"
"$bora" desfazer --sim

echo "== Numa distro não validada, só o rolê adaptado passa, com a marca (F-050 AC-15), e a promoção a tira (F-055)"
pasta=$(mktemp -d)
sed '/^distros = \[/,/^\]/c\distros = [{ id = "outra-distro" }]' "$roles/conteiner/role.toml" >"$pasta/original.toml"
if "$bora" aplicar --sim "$pasta/original.toml"; then
    falhar "o bora aplicou um rolê não validado nem adaptado para esta distro"
fi
(cd "$pasta" && echo s | "$bora" ajustar ./original.toml --resposta original.toml)
"$bora" aplicar --sim "$pasta/conteiner" | tee "$pasta/aplicar.txt"
grep -q "NÃO VALIDADO" "$pasta/aplicar.txt" || falhar "o aplicar não mostrou a marca"
printf 'Fulana\ns\n' | SUDO_UID=$pessoa "$bora" promover "$pasta/../$(basename "$pasta")/conteiner"
grep -q '^responsavel = "Fulana"$' "$pasta/conteiner/role.toml" || falhar "o rolê ficou sem o responsável"
if grep -q "adaptado_para\|outra-distro" "$pasta/conteiner/role.toml"; then
    falhar "a promoção deixou a marca ou uma distro em que o rolê não rodou"
fi
[ "$(stat -c %u "$pasta/conteiner/role.toml")" = "$pessoa" ] || falhar "o rolê promovido trocou de dono"
"$bora" desfazer --sim
rm -r "$pasta"

echo "== Um rolê do catálogo pelo id (F-020 AC-2), com o curl instalado pelo bora se faltar (F-020 AC-8)"
# As imagens do Ubuntu e do Debian vêm sem curl e sem os certificados.
"$bora" ver pronto-para-estudar </dev/null >/tmp/ver.txt 2>&1 || {
    cat /tmp/ver.txt
    falhar "o bora não leu o rolê do catálogo"
}
grep -qx "Pronto para estudar" /tmp/ver.txt || falhar "o rolê do catálogo veio sem o nome"

echo "== Os nomes de pacote do Pronto para estudar existem nesta distro (R-001 AC-2)"
# O todas.sh escreve em /nomes a lista de cada distro, com nomes.py. Só
# confere o nome exato, como o bora faz antes de instalar; não instala.
# O Arch não tem versão no rolê, mas a imagem traz um VERSION_ID.
nomes=/nomes/$ID-${VERSION_ID:-}.txt
[ -f "$nomes" ] || nomes=/nomes/$ID.txt
[ -f "$nomes" ] || falhar "não achei a lista de nomes de $ID em /nomes"
case "$ID" in
    ubuntu | debian)
        ficha() { apt-cache show --no-all-versions "$1" 2>/dev/null | grep -Fqx "Package: $1"; }
        procurar() { apt-cache search --names-only "$1" | cut -d' ' -f1; }
        ;;
    fedora)
        ficha() { dnf info --quiet "$1" 2>/dev/null | grep -Eqx "Name +: $1"; }
        procurar() { dnf repoquery --quiet --qf '%{name}\n' "*$1*" 2>/dev/null; }
        ;;
    arch)
        ficha() { pacman -Si "$1" 2>/dev/null | grep -Eqx "Name +: $1"; }
        procurar() { pacman -Ssq "$1"; }
        ;;
    *) falhar "distro sem gerenciador conhecido: $ID" ;;
esac
# Os nomes parecidos com um que falta: os que contêm o nome inteiro ou um
# pedaço dele com quatro letras ou mais. Ajudam a achar o nome certo sem
# acesso aos repositórios da distro.
parecidos() {
    for pedaco in "$1" $(echo "$1" | tr '_.-' '   '); do
        # O || true: sem achar nada, a busca sai com erro, e o set -e pararia.
        [ ${#pedaco} -lt 4 ] || procurar "$pedaco" 2>/dev/null || true
    done | awk '!visto[$0]++' | head -60 | tr '\n' ' '
}
faltam=""
while read -r nome; do
    if ! ficha "$nome" </dev/null; then
        faltam="$faltam $nome"
        echo "falta $nome; parecidos: $(parecidos "$nome" </dev/null)"
    fi
done <"$nomes"
[ -z "$faltam" ] || falhar "estes pacotes não existem em $PRETTY_NAME:$faltam"

# O rolê inteiro, com o perfil de desktop que o todas.sh escolheu para esta
# imagem (R-002 a R-006). O contêiner não tem desktop: a sessão finge um,
# que é como o bora o acha (D-049).
perfil=${BORA_PERFIL:-}
if [ -n "$perfil" ]; then
    echo "== O Pronto para estudar inteiro, com o perfil $perfil (R-001 AC-1)"
    case "$perfil" in
        gnome | plasma)
            mkdir -p /usr/share/wayland-sessions
            echo '[Desktop Entry]' >"/usr/share/wayland-sessions/$perfil.desktop"
            ;;
    esac
    [ -e /etc/xdg/mimeapps.list ] && falhar "a imagem já tem /etc/xdg/mimeapps.list"
    "$bora" aplicar --sim /repo/roles/pronto-para-estudar

    echo "== O PDF abre num leitor que foi instalado (R-001 AC-3)"
    leitor=$(sed -n 's/^application\/pdf=//p' /etc/xdg/mimeapps.list)
    [ -n "$leitor" ] || falhar "o mimeapps.list não diz o leitor de PDF"
    [ -f "/usr/share/applications/$leitor" ] || falhar "$leitor não existe em /usr/share/applications"

    echo "== Conferir sem terminal usa o desktop do aplicar (B-014, R-001 AC-5)"
    "$bora" conferir /repo/roles/pronto-para-estudar </dev/null

    echo "== Desfazer o Pronto para estudar (R-001 AC-4)"
    "$bora" desfazer --sim
    [ -e /etc/xdg/mimeapps.list ] && falhar "o mimeapps.list continua lá"
    [ -f "/usr/share/applications/$leitor" ] && falhar "o leitor $leitor continua instalado"
    if "$bora" conferir /repo/roles/pronto-para-estudar </dev/null; then
        falhar "o conferir disse que o rolê desfeito está aplicado"
    fi
fi

echo "== Tudo certo em $PRETTY_NAME"
