#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
#
# Roda dentro da máquina virtual, como a conta de teste, que tem sudo
# (C-011). Instala o mínimo do desktop do perfil, aplica o Pronto para
# estudar, abre cada aplicativo novo numa sessão Wayland sem tela desse
# desktop, confere o leitor de PDF e desfaz. O tests/vm/testar.sh copia
# este script, o bora e o rolê para /tmp/bora-vm.
#
# Nunca rode fora de uma máquina descartável: instala e remove pacotes.
set -euo pipefail

perfil=${1:?diga o perfil}
aqui=/tmp/bora-vm
bora=$aqui/bora
role=$aqui/roles/pronto-para-estudar
falhas=0

falhar() {
    echo "FALHOU: $*" >&2
    exit 1
}

. /etc/os-release
echo "== $PRETTY_NAME, perfil $perfil"

instalar() {
    case "$ID" in
        ubuntu | debian) sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -q "$@" ;;
        fedora) sudo dnf install -y -q "$@" ;;
        arch) sudo pacman -S --noconfirm --needed "$@" ;;
    esac
}
# A lista de pacotes da imagem é velha; no Arch, só se sincroniza junto com
# a atualização inteira.
case "$ID" in
    ubuntu | debian) sudo apt-get update -q ;;
    arch) sudo pacman -Syu --noconfirm ;;
esac

echo "== O desktop do perfil: o compositor e a sessão, que é o que o bora olha"
# O Xwayland também, como numa sessão de verdade: o GIMP 2, o Tk do Thonny
# e outros só falam X11.
case "$ID" in
    fedora) xwayland=xorg-x11-server-Xwayland ;;
    arch) xwayland=xorg-xwayland ;;
    # Os drivers de vídeo por hardware (VA-API e, onde ainda existe, VDPAU)
    # vêm em todo desktop do Ubuntu e do Debian, pelos recomendados do
    # libva2 e do libvdpau1. Sem eles, o Celluloid do Ubuntu 24.04 cai ao
    # procurar a decodificação por GPU. O Ubuntu 26.04 não tem mais o VDPAU.
    *)
        xwayland="xwayland va-driver-all"
        if apt-cache show vdpau-driver-all >/dev/null 2>&1; then
            xwayland+=" vdpau-driver-all"
        fi
        ;;
esac
case "$perfil-$ID" in
    gnome-fedora) instalar gnome-shell gnome-session-wayland-session xdg-utils $xwayland ;;
    gnome-*) instalar gnome-shell gnome-session xdg-utils $xwayland ;;
    plasma-arch) instalar kwin plasma-workspace xdg-utils $xwayland ;;
    plasma-*) instalar kwin-wayland plasma-workspace xdg-utils $xwayland ;;
    outro-*) instalar weston xdg-utils $xwayland ;;
esac

ls /usr/share/applications >/tmp/antes.txt

echo "== Aplicar (C-011 AC-1)"
sudo "$bora" aplicar --sim "$role" | tee /tmp/aplicar.txt
case "$perfil" in
    gnome) grep -q 'desktop: GNOME' /tmp/aplicar.txt || falhar "o bora não escolheu o GNOME" ;;
    plasma) grep -q 'desktop: Plasma' /tmp/aplicar.txt || falhar "o bora não escolheu o Plasma" ;;
esac

ls /usr/share/applications >/tmp/depois.txt
novos=$(comm -13 /tmp/antes.txt /tmp/depois.txt | grep '\.desktop$' || true)
[ -n "$novos" ] || falhar "o rolê não instalou nenhum aplicativo"

echo "== Cada aplicativo novo abre numa sessão Wayland do perfil (C-011 AC-2)"
# O nome de soquete de sempre: o AppArmor do Ubuntu só deixa um aplicativo
# confinado, como o Evince, falar com um wayland-N. O X11 vem do Xwayland
# do compositor, no :0, e o XDG_CURRENT_DESKTOP é o da sessão de verdade,
# que o LibreOffice usa para escolher entre o GTK e o Qt.
export WAYLAND_DISPLAY=wayland-0 DISPLAY=:0
case "$perfil" in
    gnome)
        export XDG_CURRENT_DESKTOP=GNOME
        compositor=(gnome-shell --headless --wayland --virtual-monitor 1280x800 --wayland-display "$WAYLAND_DISPLAY")
        ;;
    plasma)
        export XDG_CURRENT_DESKTOP=KDE
        compositor=(kwin_wayland --virtual --xwayland --width 1280 --height 800 --socket "$WAYLAND_DISPLAY")
        ;;
    outro) compositor=(weston --backend=headless --xwayland --socket="$WAYLAND_DISPLAY") ;;
esac
# O compositor e os aplicativos usam o barramento de sessão da conta, que
# o systemd abre no login por SSH. A imagem do Debian vem sem ele (sem o
# dbus-user-session), e então o teste abre um.
: "${XDG_RUNTIME_DIR:?o login não abriu uma sessão do systemd}"
if [ -S "$XDG_RUNTIME_DIR/bus" ]; then
    export DBUS_SESSION_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/bus
else
    DBUS_SESSION_BUS_ADDRESS=$(dbus-daemon --session --fork --print-address=1)
    export DBUS_SESSION_BUS_ADDRESS
fi
"${compositor[@]}" >/tmp/compositor.log 2>&1 &
compositor_pid=$!
for _ in $(seq 60); do
    [ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ] && break
    sleep 1
done
[ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ] || { tail -30 /tmp/compositor.log; falhar "o compositor não abriu"; }
for _ in $(seq 30); do
    [ -S /tmp/.X11-unix/X0 ] && break
    sleep 1
done
[ -S /tmp/.X11-unix/X0 ] || { tail -30 /tmp/compositor.log; falhar "o compositor não abriu o Xwayland no :0"; }
# O Mutter e o KWin protegem o Xwayland com um arquivo de autorização, que
# numa sessão de verdade chega aos aplicativos pelo XAUTHORITY.
for _ in $(seq 10); do
    autorizacao=$(ls -t "$XDG_RUNTIME_DIR"/.mutter-Xwaylandauth.* "$XDG_RUNTIME_DIR"/xauth_* 2>/dev/null | head -1 || true)
    [ -n "$autorizacao" ] && break
    sleep 1
done
[ -n "$autorizacao" ] && export XAUTHORITY=$autorizacao

# C-011 AC-5: cada aplicativo sai no log como "abriu" ou "CAIU", com o fim
# da saída de erro de quem caiu.
for arquivo in $novos; do
    caminho=/usr/share/applications/$arquivo
    # Um .desktop escondido é de uso interno, e não um aplicativo do menu.
    grep -qx 'NoDisplay=true' "$caminho" && continue
    comando=$(sed -n 's/^Exec=//p' "$caminho" | head -1 | sed 's/ %[A-Za-z]//g')
    setsid sh -c "exec $comando" >"/tmp/app-$arquivo.log" 2>&1 &
    pid=$!
    sleep 20
    # Um aplicativo que se registra no D-Bus pode passar o pedido para a
    # instância que o barramento abriu e sair: vale se o nome dele tem dono.
    nome=${arquivo%.desktop}
    if kill -0 "$pid" 2>/dev/null; then
        echo "abriu: $arquivo"
        kill -- "-$pid" 2>/dev/null || true
    elif busctl --address="$DBUS_SESSION_BUS_ADDRESS" status "$nome" >/dev/null 2>&1; then
        echo "abriu pelo D-Bus: $arquivo"
        pkill -f "$nome" 2>/dev/null || true
    else
        wait "$pid" && codigo=0 || codigo=$?
        echo "CAIU: $arquivo (saiu com $codigo): $(tail -5 "/tmp/app-$arquivo.log" | tr '\n' ' ')"
        falhas=$((falhas + 1))
    fi
done
kill "$compositor_pid" 2>/dev/null || true

echo "== O PDF abre no leitor do rolê (C-011 AC-3)"
leitor=$(sed -n 's/^application\/pdf=//p' /etc/xdg/mimeapps.list)
# Fora da sessão de teste, que já fechou: com o DISPLAY de um Xwayland que
# não existe mais, o xdg-mime fica esperando para sempre.
padrao=$(env -u XDG_CURRENT_DESKTOP -u DISPLAY -u WAYLAND_DISPLAY timeout 60 xdg-mime query default application/pdf)
echo "mimeapps.list: $leitor; xdg-mime: $padrao"
[ "$padrao" = "$leitor" ] || falhar "o xdg-mime diz $padrao, e o rolê escreveu $leitor"
[ -f "/usr/share/applications/$leitor" ] || falhar "$leitor não foi instalado"

echo "== Conferir e desfazer (C-011 AC-4)"
sudo "$bora" conferir "$role" </dev/null
sudo "$bora" desfazer --sim
[ -e /etc/xdg/mimeapps.list ] && falhar "o mimeapps.list continua lá"
[ -e "/usr/share/applications/$leitor" ] && falhar "o leitor $leitor continua instalado"

[ "$falhas" -eq 0 ] || falhar "$falhas aplicativos não ficaram abertos"
echo "== Tudo certo em $PRETTY_NAME, perfil $perfil"
