<!--
SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
SPDX-License-Identifier: 0BSD
-->

# C-011: o rolê numa máquina virtual com desktop

## Objetivo

O contêiner (C-010) prova que o rolê instala, confere e desfaz, mas não tem
systemd, sessão gráfica nem desktop. A máquina virtual de cada distro prova
o resto: o `bora` acha o desktop de verdade, cada aplicativo instalado abre
numa sessão Wayland desse desktop, e o PDF abre no leitor escolhido. Roda
antes de uma versão, como [verification.md](../verification.md) pede.

## Como roda

- `tests/vm/testar.sh IMAGEM PERFIL` sobe a imagem de nuvem oficial da
  distro com o QEMU e o KVM, entra por SSH e roda `tests/vm/dentro.sh`.
- A imagem vem do site da distro por HTTPS e só é usada se a soma bater
  com a lista de somas publicada ao lado dela.
- Dentro da máquina, como root, instala o mínimo do desktop do perfil: o
  GNOME Shell e a sessão do GNOME, o KWin e o Plasma, ou o Weston no
  perfil sem preferência. As sessões instaladas são o que o `bora` olha
  (D-049).
- O workflow `.github/workflows/maquina-virtual.yml` roda uma máquina por
  distro, com o mesmo perfil do contêiner: GNOME no Ubuntu 24.04 e no
  Fedora, Plasma no Ubuntu 26.04 e no Arch, sem preferência no Debian. Ele
  roda quando alguém o chama e quando mudam `tests/vm/`, `roles/` ou o
  código do `bora`. Não
  é um check obrigatório de todo pull request, porque leva bem mais que o
  contêiner.

## Critérios de aceitação

- AC-1. `bora aplicar --sim` do Pronto para estudar termina sem erro, e o
  `bora` escolhe o desktop do perfil sozinho.
- AC-2. Numa sessão Wayland do compositor do perfil (GNOME Shell e KWin
  sem tela, Weston sem tela), cada aplicativo que o rolê instalou, pelo
  arquivo `.desktop` novo em `/usr/share/applications`, abre e continua
  aberto depois de 20 segundos.
- AC-3. Para a conta da pessoa, `xdg-mime query default application/pdf`
  diz o leitor do perfil.
- AC-4. `bora conferir` diz que está tudo aplicado, e depois de
  `bora desfazer --sim` o leitor de PDF e o `/etc/xdg/mimeapps.list` não
  existem mais.
- AC-5. O log do workflow diz, de cada aplicativo, se abriu ou caiu, com
  o fim da saída de erro de quem caiu.

## Fora deste item

- Tirar foto da tela de cada aplicativo e olhar se ele aparece certo.
- Os três perfis em todas as distros.
- A sessão inteira com o gerenciador de login: o compositor sem tela é o
  mesmo programa da sessão de verdade, sem o login.

## O que foi assumido

- O workflow fica fora dos checks obrigatórios e roda antes de uma versão
  e quando os scripts mudam, pelo tempo que leva.
- "Abre e continua aberto" basta como prova de que o aplicativo funciona
  no desktop; olhar a tela fica para quando houver um caso que peça.

## Perguntas para o Brahm

Nenhuma.
