#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
#
# Sobe a imagem de nuvem oficial de uma distro numa máquina virtual (QEMU
# com KVM), entra por SSH e roda tests/vm/dentro.sh, que instala o desktop
# do perfil, aplica o Pronto para estudar e abre cada aplicativo (C-011).
# Precisa de /dev/kvm, do qemu-system-x86_64, do qemu-img, do cloud-localds
# e de um `cargo build --release` antes.
#
#   tests/vm/testar.sh DISTRO PERFIL
#
# DISTRO: ubuntu-24.04, ubuntu-26.04, debian-13, fedora-45 ou arch.
# PERFIL: gnome, plasma ou outro.
set -euo pipefail
cd "$(dirname "$0")/../.."

distro=${1:?diga a distro}
perfil=${2:?diga o perfil}
case "$perfil" in gnome | plasma | outro) ;; *) echo "perfil desconhecido: $perfil" >&2; exit 2 ;; esac
pasta=$(mktemp -d)
porta=2222

falhar() {
    echo "FALHOU: $*" >&2
    exit 1
}

# O endereço da imagem, o arquivo e a lista de somas que a distro publica
# ao lado dela. A imagem só é usada se a soma estiver na lista.
case "$distro" in
    ubuntu-24.04 | ubuntu-26.04)
        nome=$([ "$distro" = ubuntu-24.04 ] && echo noble || echo resolute)
        base=https://cloud-images.ubuntu.com/$nome/current
        arquivo=$nome-server-cloudimg-amd64.img
        somas=SHA256SUMS
        ;;
    debian-13)
        base=https://cloud.debian.org/images/cloud/trixie/latest
        arquivo=debian-13-genericcloud-amd64.qcow2
        somas=SHA512SUMS
        ;;
    fedora-45)
        base=https://download.fedoraproject.org/pub/fedora/linux/releases/45/Cloud/x86_64/images
        indice=$(curl -fsSL --proto =https "$base/")
        arquivo=$(grep -o 'Fedora-Cloud-Base-Generic-45-[0-9.]*\.x86_64\.qcow2' <<<"$indice" | head -1)
        somas=$(grep -o 'Fedora-Cloud-45-[0-9.]*-x86_64-CHECKSUM' <<<"$indice" | head -1)
        [ -n "$arquivo" ] && [ -n "$somas" ] || falhar "não achei a imagem do Fedora 45 em $base"
        ;;
    arch)
        base=https://geo.mirror.pkgbuild.com/images/latest
        arquivo=Arch-Linux-x86_64-cloudimg.qcow2
        somas=$arquivo.SHA256
        ;;
    *) falhar "distro desconhecida: $distro" ;;
esac

echo "== Baixando $arquivo"
curl -fsSL --proto =https -o "$pasta/imagem" "$base/$arquivo"
curl -fsSL --proto =https -o "$pasta/somas" "$base/$somas"
case "$somas" in *512*) soma=$(sha512sum "$pasta/imagem") ;; *) soma=$(sha256sum "$pasta/imagem") ;; esac
soma=${soma%% *}
grep -F "$soma" "$pasta/somas" | grep -qF "$arquivo" || falhar "a soma de $arquivo não está em $somas"

# Um disco novo por cima da imagem, que fica intacta, com espaço para o
# desktop e os aplicativos.
qemu-img create -q -f qcow2 -F qcow2 -b "$pasta/imagem" "$pasta/disco.qcow2" 40G

# A conta de teste entra só com esta chave, que morre com a pasta.
ssh-keygen -q -t ed25519 -N '' -f "$pasta/chave"
cat >"$pasta/user-data" <<FIM
#cloud-config
users:
  - name: teste
    sudo: ALL=(ALL) NOPASSWD:ALL
    shell: /bin/bash
    ssh_authorized_keys:
      - $(cat "$pasta/chave.pub")
ssh_pwauth: false
FIM
printf 'instance-id: bora-vm\nlocal-hostname: bora-vm\n' >"$pasta/meta-data"
cloud-localds "$pasta/semente.iso" "$pasta/user-data" "$pasta/meta-data"

echo "== Subindo a máquina virtual"
qemu-system-x86_64 -enable-kvm -cpu host -m 6144 -smp 4 \
    -drive file="$pasta/disco.qcow2",if=virtio \
    -drive file="$pasta/semente.iso",if=virtio,format=raw \
    -nic user,model=virtio-net-pci,hostfwd=tcp:127.0.0.1:$porta-:22 \
    -display none -serial file:"$pasta/console.log" \
    -daemonize -pidfile "$pasta/qemu.pid"
trap 'kill "$(cat "$pasta/qemu.pid")" 2>/dev/null || true; rm -rf "$pasta"' EXIT

ssh_vm=(ssh -q -i "$pasta/chave" -p "$porta" -o StrictHostKeyChecking=no
    -o UserKnownHostsFile=/dev/null -o ConnectTimeout=5 teste@127.0.0.1)
ssh_vm() { "${ssh_vm[@]}" "$@"; }
for _ in $(seq 120); do
    ssh_vm true 2>/dev/null && break
    sleep 5
done
ssh_vm true || { tail -40 "$pasta/console.log"; falhar "a máquina não abriu o SSH em 10 minutos"; }
ssh_vm cloud-init status --wait >/dev/null || true

echo "== Copiando o bora, o rolê e os scripts"
ssh_vm mkdir -p /tmp/bora-vm
tar -C . -cf - roles/pronto-para-estudar tests/vm/dentro.sh |
    ssh_vm tar -C /tmp/bora-vm -xf -
ssh_vm 'cat > /tmp/bora-vm/bora && chmod 755 /tmp/bora-vm/bora' <target/release/bora

echo "== Rodando o teste dentro da máquina"
# Um teste que trava falha com o fim do console, em vez de esperar o fim
# do tempo do job.
if ! timeout 60m "${ssh_vm[@]}" bash /tmp/bora-vm/tests/vm/dentro.sh "$perfil"; then
    tail -20 "$pasta/console.log"
    falhar "o teste dentro da máquina falhou ou passou de 60 minutos"
fi
