<!--
SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
SPDX-License-Identifier: 0BSD
-->

# R-001 a R-006: o rolê Pronto para estudar

## Objetivo

O primeiro rolê do catálogo (D-001) deixa um computador com Linux pronto
para qualquer curso da escola ou da faculdade, sem focar numa matéria. O
manifesto é [roles/pronto-para-estudar/role.toml](../../roles/pronto-para-estudar/role.toml).

## As regras do Brahm (D-050)

- O rolê supõe que a máquina já tem um ambiente gráfico, e não instala um.
- Só os repositórios oficiais de cada distro: sem Flatpak, sem Snap e sem
  fonte de terceiros no MVP.
- Uma função só entra se as quatro distros (Ubuntu, Debian, Fedora e Arch)
  têm um aplicativo para ela nos repositórios oficiais. Se uma não tem, a
  função inteira fica fora do MVP.
- Com GNOME ou Plasma na máquina, o `bora` pergunta se a pessoa prefere
  aplicativos feitos para ele (D-049): no GNOME, GTK4 e libadwaita; no
  Plasma, Qt6. Sem preferência, ou com outro desktop ou um gerenciador de
  janelas (niri, Hyprland), ficam os mais populares de cada função.
- Além de instalar, só uma configuração: o PDF abre no leitor instalado.
- Requisitos: 4 GB de memória e 10 GB de disco livres. O `role.toml` pede
  3584 MiB, porque o kernel e o vídeo reservam uma parte da memória
  instalada, e a máquina de 4 GB mostra menos de 4096.
- Validado no Ubuntu 26.04 e 24.04, no Debian 13, no Fedora 45 e no Arch.

## Os aplicativos

| Função | GNOME | Plasma | Sem preferência |
| --- | --- | --- | --- |
| Navegador | Firefox (no Ubuntu, o que já vem; no Debian, o ESR) | igual | igual |
| Escritório, em português, com corretor (sem corretor no Arch) | LibreOffice com a cara do GTK | LibreOffice com a cara do Qt | LibreOffice |
| Fontes compatíveis com as do Office | Liberation, Carlito, Caladea | igual | igual |
| PDF | Papers (Evince no Ubuntu 24.04) | Okular | Okular |
| Anotação à mão e em cima do PDF | Xournal++ | igual | igual |
| Notas | Gnote | Marknote (KJots no Ubuntu 24.04) | Gnote |
| Flashcards | Parley | Parley | Parley |
| Tarefas | Endeavour (GNOME To Do no Fedora) | KOrganizer | Endeavour |
| Mapa mental | Minder (VYM no Fedora) | VYM | VYM |
| Calculadora | Calculadora do GNOME | Qalculate! em Qt (KCalc no Ubuntu 24.04) e KAlgebra | Qalculate! |
| Gráficos de funções | KmPlot | KmPlot | KmPlot |
| Wikipédia sem internet | Kiwix | igual | igual |
| Planetário | Stellarium | igual | igual |
| Mapas e globo | Mapas do GNOME | Marble | Marble |
| Imagem e vetor | GIMP e Inkscape | igual | igual |
| Python para quem começa | Thonny (Geany no Arch) | igual | igual |
| Vídeo | Celluloid (VLC no Ubuntu 24.04, D-054) | Haruna | VLC |

Por que alguns são iguais nos três casos: não existe nos repositórios uma
alternativa à altura feita para cada desktop. O Parley e o KmPlot são do
KDE e entram também no GNOME porque não há aplicativo de flashcards nem de
gráficos de funções em GTK4 fora do Flathub. Notas e tarefas, sem
preferência, usam os do GNOME porque os mais populares (Joplin e Planify)
não estão nos repositórios. O Iotas e o Errands, mais novos, ficaram de
fora porque o Fedora não os tem. O Arch não tem o Thonny, e o Geany roda
Python com uma tecla.

Ficam fora do MVP, pela regra das quatro distros: referências
bibliográficas (Zotero; JabRef e KBibTeX não estão em todas), anatomia
(Z-Anatomy), circuitos (SimulIDE só no Debian e no Ubuntu) e geometria
dinâmica (GeoGebra). Voltam quando o Flatpak entrar, numa fase depois do
MVP.

## Critérios de aceitação

- AC-1. `bora aplicar pronto-para-estudar` instala os aplicativos da
  tabela para a distro e o desktop escolhido, e só eles.
- AC-2. Todo nome de pacote do rolê existe com o nome exato nos
  repositórios de cada distro em que o passo vale. O CI confere isso num
  contêiner de cada distro, sem instalar (`tests/conteiner/nomes.py`).
- AC-3. Depois de aplicar, um PDF abre no leitor da tabela para toda conta
  que ainda não escolheu outro (`/etc/xdg/mimeapps.list`).
- AC-4. `bora desfazer` remove só os pacotes que o rolê instalou e devolve
  o `/etc/xdg/mimeapps.list` como era.
- AC-5. `bora conferir pronto-para-estudar` diz que está tudo aplicado logo
  depois de aplicar, com a mesma resposta sobre o desktop.

## Como é conferido

- AC-2: o job "Contêiner: as distros do MVP" do CI, nas cinco imagens.
- AC-1, AC-3, AC-4 e AC-5: o mesmo job aplica, confere e desfaz o rolê
  inteiro uma vez em cada imagem, com um perfil de desktop por imagem
  (GNOME no Ubuntu 24.04 e no Fedora, Plasma no Ubuntu 26.04 e no Arch,
  sem preferência no Debian). O desktop é fingido por um arquivo de
  sessão, e o teste confere que o leitor de PDF do `mimeapps.list` foi
  instalado e saiu no desfazer. Em 2026-12-11 passaram aqui o Ubuntu 24.04
  e o 26.04; os outros, no CI.
- Na máquina virtual de cada distro (C-011), com o mesmo perfil, cada
  aplicativo novo abriu numa sessão Wayland do desktop e o PDF abre no
  leitor do perfil. Com recomendados, as cinco passaram em 2026-12-11.
  Sem eles (D-051), passam o Ubuntu 26.04, o Debian, o Fedora e o Arch;
  no Ubuntu 24.04 o Celluloid caía às vezes numa sessão sem GPU (B-015),
  e o rolê passou a instalar o VLC ali (D-054, #16).

## O que foi assumido

- O corretor ortográfico pt-BR fica no rolê onde a distro o tem, e o Arch
  fica sem ele, porque só o AUR o tem. Ele é parte do escritório, e não uma
  função à parte; a regra das quatro distros (D-050) tiraria o corretor de
  todas. O Brahm confirmou em 2026-12-10 ("manter onde existe").
- As escolhas da tabela que o Brahm não nomeou, com o motivo de cada uma
  acima (D-050 traz a regra; a lista é desta página).

## Perguntas para o Brahm

Nenhuma.
