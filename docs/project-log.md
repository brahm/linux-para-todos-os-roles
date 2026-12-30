# Diário do projeto

A história do Linux para todos os rolês desde o primeiro dia, escrita para
ser lida sozinha: o que foi feito, cada decisão com o motivo, e ao que
cada decisão levou. É a forma longa de [decisions.md](decisions.md), que
guarda uma linha por decisão, e a fonte para textos sobre o projeto.

Este documento é vivo: Quem fecha um conjunto de tarefas acrescenta
uma entrada na [linha do tempo](#linha-do-tempo) e, quando uma decisão foi
tomada ou substituída, nas
[decisões](#decisões-com-os-motivos-e-as-consequências). Veja
[Como manter este diário](#como-manter-este-diário).

As datas são as do Brahm (America/Sao_Paulo).

## O projeto em um parágrafo

O Linux para todos os rolês é um catálogo de rolês e o `bora`, a
ferramenta de terminal que os usa. Um rolê é um roteiro reversível que
deixa um computador com Linux pronto para um uso, e sabe aplicar, conferir
e desfazer. Quem decide, supervisiona e aprova é o Brahm. Um modelo de IA
planeja e escreve o código, os testes e a documentação, seguindo as regras
do [Project Kit](kit.md). Em 2026-12-02 o projeto está na fase P0: tem o
plano, o esqueleto do `bora` e o site mínimo, e ainda não aplica nenhum
rolê.

## Por que o projeto existe

Nas palavras do briefing do Brahm, de 2026-12-02: o objetivo é uma
ferramenta "que aplica e/ou ajusta e aplica receitas e roteiros
reversíveis (aplicar, conferir e desfazer) chamados 'rolês', para
configurar e instalar aplicativos e serviços em computadores, servidores e
laptops com Linux, deixando-os prontos para executar uma função como
estudar, trabalhar, programar, jogar, executar um serviço, montar um
homelab". O site deve explicar cada rolê "muito bem", para a pessoa "ter
todas as informações de que precisa para aprender e conseguir fazer
sozinha".

## Linha do tempo

### 2026-12-02: o projeto começa, do plano ao esqueleto

- O Brahm apagou o repositório antigo, que tinha o `bora` até a versão
  0.6.0, e criou um novo com o mesmo nome. O projeto recomeça do zero,
  agora com o Project Kit desde o primeiro commit (D-017, D-020).
- A `main` nasceu com o Project Kit 1.17.1 preenchido. Todo o resto chegou
  pelo pull request #1.
- O plano foi escrito a partir do briefing: os [objetivos](goals.md), 29
  [decisões](decisions.md) (20 do briefing, uma do Brahm durante o
  trabalho e 8 assumidas, esperando por ele), o [inventário](inventory/README.md) com 63 itens em quatro
  trilhas, o [roteiro](roadmap.md) em dez fases, com cerca de 41 dias de
  trabalho, e a [arquitetura](architecture.md) com o diagrama.
- O esqueleto do `bora` 0.1.0 entrou: os comandos `ajuda`, `versao` e
  `inventario`, 18 testes, nenhuma dependência (F-001, F-002).
- O site mínimo entrou, com a marca: uma página inicial, a página de erro
  e o painel em `/painel/`, publicados por um único workflow (S-001,
  S-002, D-022).
- A marca foi lida na pasta local do projeto, no computador do Brahm, e
  copiada para `marca/` (C-008, D-027).
- O CI passou a conferir o `bora`, o YAML de todos os workflows, a fixação
  das actions por SHA e a montagem do site (C-002, C-003, C-004).
- O Brahm pediu que o painel mostre o custo das sessões (D-029).
- Três tropeços viraram lições: o trabalho começou sobre uma cópia antiga
  do repositório (L-001), a `actions/checkout@v5` do kit não baixa um
  repositório SHA-256 (L-002), e o instalador do kit deixou de fora os
  textos de duas licenças (L-003).
- Ficou por fazer: conferir o site no ar depois do primeiro merge (B-001),
  e criar a regra da `main` e guardar o token da revisão automática, que
  são passos do Brahm (B-002). Os dois voltam no fim de P0.

### 2026-12-02: o primeiro merge, a regra da `main` e o site no ar

- O Brahm revisou e aprovou o pull request #1, e ele entrou na `main`. As
  conferências rodaram na `main` e passaram.
- O Brahm ligou o Pages em "GitHub Actions". A primeira publicação
  passou, e o site e o painel respondem em
  `https://brahm.github.io/linux-para-todos-os-roles/` (S-001, S-002,
  B-001).
- O Brahm clonou o repositório e rodou o `scripts/configurar-github.sh`.
  A regra da `main` está ativa: pull request obrigatório, as cinco
  conferências exigidas, nada de apagar a branch nem de reescrever o
  histórico (C-005).
- A regra pede a revisão do dono do código para mudanças em `.github/` e
  nos arquivos da revisão. Como os pull requests do agente saem na conta
  do Brahm, e o GitHub não deixa o autor aprovar o próprio pull request,
  esses pull requests devem depender da exceção de administrador da
  regra. Isso é o que a regra mostra; o agente não conseguiu ler o
  registro do GitHub que confirmaria. A nota [GitHub](brain/github.md)
  guarda o detalhe.
- Ficou por fazer: ver a revisão automática rodar com o token (C-006,
  B-002). O Brahm rodou o script que o guarda, e o agente não lê
  segredos, então a conferência é o resultado do workflow `Review` no
  pull request #2, o que traz estes registros.

### 2026-12-02: o Brahm ajusta o roteiro

- O Brahm leu o roteiro e pediu quatro mudanças: o esquema do rolê em P1
  (D-031), o MVP em quatro distros (D-032), o script de instalação e a
  autoatualização em P2 (D-033), e animações e troca de tema no site de
  P8 (D-034).
- O inventário ganhou nove linhas: F-018, F-024, F-025, F-026, F-054,
  R-005, R-006, S-024 e S-025. Foi de 63 para 72 itens, 71 deles no
  escopo.
- A arquitetura ganhou uma parte planejada, a `atualizacao`, e o script
  de instalação fora do binário.
- A estimativa foi de 41 para 49 dias, entre 36 e 72.
- A decisão assumida D-023 foi substituída pela D-032.
- Quatro pontos que o pedido não fechou foram assumidos pelo agente
  (D-035 a D-038) e esperam a confirmação do Brahm.
- A auditoria de segurança do fechamento da P0 parou depois do
  reconhecimento: os quatro agentes da busca rodaram ao mesmo tempo,
  esgotaram o limite de cinco horas do plano do Brahm, e o trabalho
  ficou parado por duas horas (L-005). Ela continua quando o Brahm
  disser, com um agente por vez.
- Ficou por fazer: trazer o Project Kit 1.18.0 para o projeto (B-004).
  Foi para a P1.
### 2026-12-02: a revisão de bugs de todo o código

- O Brahm pediu uma revisão de bugs de todo o código: o `bora`, o site, o
  painel, os scripts e os workflows. Nenhum bug crítico ou alto apareceu.
- Quatro bugs baixos foram corrigidos no pull request #3, cada um com um
  teste que falhou antes quando havia como testar: as aspas do
  `os-release`, as âncoras entre páginas do site, o cancelamento das
  conferências da `main` e o filtro de robôs da conferência dos registros.
- Ficou por fazer: a instalação do `ocr` pelo npm roda no mesmo job que
  depois recebe os segredos da revisão automática, sem soma de
  verificação. Mexer nisso muda o workflow do Project Kit e a escolha do
  `ocr`, e é decisão do Brahm (B-003, para a fase P3).

### 2026-12-02: a fase P0 fecha, com a auditoria de segurança

- A auditoria de segurança do fechamento rodou com o perfil `quick`, no
  repositório inteiro, um agente por vez depois da pausa do limite do
  plano (L-005): 20 agentes no total, 20 unidades de cobertura cobertas.
- Nenhuma vulnerabilidade confirmada. Nove pistas dependem de um fato
  que o código não mostra, quase todas de saber se alguém além do Brahm
  tem escrita no repositório (achados 1 a 9 do registro de segurança). Duas foram descartadas.
- As pistas viraram linhas do backlog: B-005, B-006, B-008 e B-009 para
  a P1, B-007 para a P3, e o achado 1 é a B-003, que já estava na P3.
- Lido pela API: as cinco conferências exigidas da regra da `main` não
  dizem de onde vêm (achado 7), e a exceção de administrador vale para a
  regra inteira (achado 6).
- O relatório completo fica fora do repositório, como a página de
  [segurança](security/README.md) manda, e foi entregue ao Brahm.
- A fase P0 foi marcada como concluída. Levou um dia, como estimado, e a
  estimativa total não muda.

### 2026-12-03: o Brahm responde as pistas da auditoria

- O Brahm confirmou que só ele tem escrita no repositório, e que o
  ambiente `github-pages` só aceita publicação da `main`.
- Com isso caíram os achados 2, 3, 4, 5, 7 e 9 do registro de segurança.
  Os quatro primeiros e o 7 dependiam de outra pessoa com escrita, e o 9
  da configuração do ambiente. As correções da B-005 e da B-007 ficam como
  endurecimento, para quando entrar um segundo colaborador. A B-009 está
  feita.
- Continuam a conferir os achados 1 (o pacote npm da revisão, B-003), 6
  (a exceção de administrador e a credencial das sessões de agente,
  B-006) e 8 (as regras de permissão do agente, B-008).
- O Brahm confirmou as decisões que estavam assumidas: D-021, D-022, D-024
  a D-028 e D-035 a D-038. Elas passam a valer como as dele.

### 2026-12-09: a fase P1 começa com o motor de rolês

- O `bora` ganhou o motor: o formato do rolê em TOML, com o esquema em
  JSON Schema gerado do código (F-010, F-011, F-018); aplicar, conferir e
  desfazer, com o registro em `/var/lib/bora` (F-012 a F-014); a escrita
  que recusa link simbólico em qualquer trecho do caminho (F-015); os
  menus de terminal (F-016); e o inventário básico, agora com a
  arquitetura da máquina, o `ID_LIKE` e o disco livre (F-017). O achado 2
  da auditoria de 2026-12-02 (a arquitetura era a do binário) foi
  corrigido junto.
- Comandos novos: `menu`, `aplicar`, `conferir`, `desfazer` e `esquema`.
- As especificações estão em [specs](specs/README.md): o
  [formato](specs/F-010-formato-do-role.md) e o
  [motor](specs/F-012-motor-do-role.md).
- Conferido à mão num Ubuntu 24.04: um rolê de teste foi aplicado,
  conferido e desfeito de verdade, com um pacote, um arquivo na pasta
  pessoal e um comando, e um link na pasta pessoal foi recusado.
- Decisões assumidas: D-039 a D-042, abaixo. O Brahm confirmou as
  quatro no mesmo dia, e elas passam a valer como as dele.
- Ficou para depois: as linhas B-004, B-005, B-006 e B-008 do backlog,
  que voltaram para a P1 e mexem nos scripts do Project Kit, vão num pull
  request próprio, antes de a fase fechar.

### 2026-12-09: o Project Kit vai para a 1.23.2, e três pontos da auditoria fecham

Um pull request separado do motor (#5) fecha três linhas do backlog da P1
e traz o kit da 1.17.1 para a 1.23.2 (B-004), pela skill
`update-from-template`. Cada arquivo do kit foi juntado em três vias: a
versão 1.17.1 do template, a do projeto e a nova. O que o projeto tinha
ajustado ficou: os nomes, a licença 0BSD, o painel publicado pelo
`site.yml` (D-022) e não pelo `dashboard.yml`, que o projeto não usa.

- B-005: o painel novo da 1.19.0 escapa todo texto lido do repositório.
  O teste de `scripts/testes/test_painel.py` gera o painel com um item
  hostil no inventário e falha se a marcação passar.
- B-008: as regras de permissão do agente liberam só as formas de
  `dashboard.py`, `review.py` e `security.py` que não escolhem um caminho
  de saída. As outras pedem aprovação. O achado 8 do registro de segurança ficou corrigido.
- B-006: `scripts/configurar-github.sh` cria duas regras na `main`. A
  primeira continua com a exceção de administrador para o pull request;
  a segunda só exige as cinco conferências, cada uma presa ao GitHub
  Actions, e não tem exceção. A linha continua aberta até o Brahm rodar o
  script depois do merge, e o achado 6 junto com ela.

O painel passa a usar as fontes do sistema (`web_fonts = false`), porque
a marca pede a Inter ou a fonte do sistema (D-009) e assim a página não
chama o Google Fonts. As lições L-001 a L-006 continuam propostas ao
template: o `brahm/project-kit` só pode ser lido desta sessão.

### 2026-12-09: a fase P1 fecha, com as duas auditorias

Os PRs #4 e #5 entraram na `main`, e o Brahm rodou
`scripts/configurar-github.sh` no Mac (com a conta `brahm`; a
`wagnerbrahm` só tinha leitura e o GitHub respondeu 404). A regra das
conferências agora existe sem exceção, o que fecha a B-006 e o achado 6.

O fechamento (#7) rodou as duas auditorias, um agente por vez (L-005):

- **Auditoria do repositório** ([2026-12-09](audits/2026-12-09.md)): um
  alto, dois médios e oito baixos. O alto era um passo que nunca desfaz e
  travava o desfazer para sempre (um arquivo trocado por link, como o
  GNU stow faz). Ele, os médios e cinco baixos foram corrigidos com
  testes. As escolhas sobre pacotes no desfazer foram para a B-010, que
  pede uma decisão do Brahm, e dois baixos para a B-011, as duas na P2.
- **Auditoria de segurança rápida**, sobre o que mudou desde a P0: um
  alto confirmado por um agente que não o achou (S-010). Num shell de
  root sem sudo, o `conferir` rodava os comandos do rolê como root, sem
  revisão. Agora eles rodam como `nobody`, com teste. Um baixo (S-011,
  B-012 na P2): um nome de pacote com `.` vira expressão regular no
  `apt-get`. Sete candidatos foram descartados.

A P1 levou 1 dia dos 5 estimados. A estimativa total caiu de 49 para 45
dias; as outras fases ficam como estavam até fecharem.
### 2026-12-09: o manual do bora e o site depois da P1

O Brahm pediu o README, a documentação e a página inicial atualizados
com o que a P1 entregou, um manual com a instalação em cada distro
suportada e o uso do `bora` e dos rolês, e o painel em dia.

- O site ganhou `site/manual.html` (S-012, puxado da P2 a pedido do
  Brahm): instalar no Ubuntu, no Debian, no Fedora e no Arch compilando o
  código, a situação de cada distro, os comandos, o formato do rolê com
  um exemplo, aplicar, conferir e desfazer, o menu, o registro, o que o
  `bora` recusa, os erros comuns, atualizar e remover.
- Os exemplos de saída do manual vieram de uma execução de verdade num
  Ubuntu 24.04: o rolê de exemplo do manual (um pacote e um arquivo) foi
  conferido, aplicado, conferido de novo e desfeito, duas vezes.
- A página inicial diz o que o `bora` já faz, mostra um `aplicar` no
  lugar do inventário, marca P0 e P1 como feitas e aponta para o manual.
  O README diz o mesmo e liga o manual.
- Decisão assumida: D-043, abaixo. O Brahm confirmou no mesmo dia, e ela
  passa a valer como dele.
- Ficou para depois: no manual, a instalação pelo script do `curl` e a
  atualização pelo próprio `bora` entram com F-024 e F-026, na P2; por
  isso a S-012 fica `Partial`. Debian, Fedora e Arch continuam sem teste
  numa máquina de verdade até a validação do primeiro rolê (P2), e o
  manual diz isso.

### 2026-12-09: um teste que falhava às vezes na `main`

Depois do merge do #7, o CI da `main` falhou num teste que tinha passado
no pull request (#8). A causa estava nos testes, que rodam em paralelo.
Um teste novo do #7 cria processos com outra conta, e entre o fork e o
exec o filho guarda uma cópia da trava do registro. O teste que solta a
trava e aplica de novo achava a trava ainda presa. Rodando os três testes
juntos, falhavam 10 em 300 vezes. Os testes que criam processos e os que
pegam a trava de novo agora esperam a vez uns dos outros, e falharam 0
em 500. O `bora` não é afetado, porque roda numa linha só.

### 2026-12-09: a fase P2 começa pelo que sobrou da P1 e pelos contêineres

O Brahm pediu para começar a P2. O plano tem cinco pull requests: o que
sobrou da P1 com os testes em contêiner; o catálogo; o rolê Pronto para
estudar nas quatro distros; a instalação pelo `curl` e a atualização; e
o site. As perguntas sobre o conteúdo do rolê (R-001) e as decisões
novas que o resto da fase pede foram ao Brahm no começo.

O primeiro (#9):

- B-012 e S-011: antes de gravar um passo de pacotes, cada nome que
  falta precisa ter uma ficha com o nome exato (`apt-cache show`, `dnf
  info`, `pacman -Si`), e depois do install cada nome precisa estar
  instalado. Um nome recusado não entra no registro.
- B-011: um arquivo que já existia com setuid, setgid ou sticky não é
  trocado, e o registro guarda o número de cada passo que sobra, para o
  desfazer repetido falar do mesmo passo.
- C-010, em parte: o job `conteiner` do `checks.yml` roda
  `tests/conteiner/testar.sh` no Ubuntu 24.04 e 26.04, no Debian 13, no
  Fedora 45 e no Arch. Ele aplica, confere e desfaz um rolê com um passo
  de cada tipo e confere que `tre.e`, que o `apt-get` leria como
  expressão regular e instalaria o `tree`, é recusado. Na sessão, os dois
  Ubuntu passaram; as outras imagens não alcançam os espelhos da distro
  daqui e são conferidas pelo CI. O Pronto para estudar entra no mesmo
  job quando existir (R-002 a R-006). O job é um só, e não uma matriz,
  para a regra da `main` exigir um nome só: `scripts/configurar-github.sh`
  já o lista, e a regra passa a exigi-lo quando o Brahm rodar o script de
  novo. Na máquina, `BORA_CONTEINER=1 scripts/check-all.sh` roda os
  mesmos testes.
- Ficou para depois: o atalho do `pacman -S` sem sincronizar continua.
  A imagem do Arch roda `pacman -Syu` antes do teste; a escolha para uma
  máquina de verdade sai com a validação do rolê no Arch (R-006).

### 2026-12-10: o catálogo de rolês

O Brahm confirmou D-045 a D-048 e respondeu as perguntas do rolê. O
segundo pull request da P2 (#10) traz o catálogo:

- `src/catalogo.rs` baixa `roles/lista.toml` e o rolê pedido pelo `curl`
  e confere a soma SHA-256 antes de interpretar (F-020 a F-023). A regra
  está em [F-020](specs/F-020-catalogo.md).
- Comandos novos: `bora lista` e `bora ver ID`. `aplicar`, `conferir` e
  `menu` aceitam o id de um rolê do catálogo. Um argumento com barra
  continua sendo uma pasta.
- Sem o `curl`, o `bora` rodando como root o instala, como o Brahm pediu
  na D-045. O `curl` roda sem ler o `~/.curlrc`, que com sudo pode ser o
  de outra conta.
- `roles/lista.toml` é gerada dos rolês da pasta pelo teste `r004`, que
  falha quando ela está velha (R-004, `Partial` até o primeiro rolê).
- Os testes do executor falhavam 7 em 300 vezes também na `main`. O #8
  pôs na vez dos processos só alguns testes que pegam a trava de novo, e
  quase todos os do executor aplicam e desfazem. Agora a pasta de cada um
  deles guarda a vez, e falharam 0 em 300.
- O conteúdo do rolê mudou com as respostas do Brahm: aplicativos
  diferentes para GNOME, para Plasma e para quem não quer integração.
  Isso pede uma condição por passo no formato (D-049), que entra neste
  mesmo pull request.
- O rolê Pronto para estudar entra no catálogo, com a escolha de cada
  aplicativo em [R-001](specs/R-001-pronto-para-estudar.md). O Brahm
  decidiu que só entra o que está nos repositórios oficiais das quatro
  distros (D-050): referências, anatomia, circuitos e geometria dinâmica
  ficaram fora do MVP.
- O teste em contêiner confere, sem instalar, que cada nome de pacote do
  rolê existe na distro (`tests/conteiner/nomes.py`). Os nomes do Debian,
  do Fedora e do Arch só foram conferidos por ele, no CI.
- Ficou para depois: aplicar o rolê inteiro numa máquina com desktop, em
  cada distro (C-011 e R-002 a R-006, ainda nesta fase).

### 2026-12-11: o Pronto para estudar inteiro em cada distro

O Brahm pediu para seguir com a P2 depois do #10. Este pull request (#11):

- Faz o registro guardar o desktop escolhido no `aplicar`, e o `conferir`
  o usa quando a aplicação que o desfazer voltaria é do mesmo rolê
  (B-014). Sem isso, o `conferir` sem terminal olhava os aplicativos de
  outro perfil.
- Põe o rolê inteiro no teste em contêiner: aplica, confere sem terminal
  e desfaz, com um perfil de desktop por imagem, e confere que o leitor
  de PDF do `mimeapps.list` existe e sai no desfazer (C-010, R-002 a
  R-006). Um perfil por imagem, e não os três em todas, porque cada
  aplicação leva de quatro a cinco minutos.
- Ficou para depois: a máquina virtual com uma sessão gráfica de verdade
  (C-011), antes da versão de teste.

### 2026-12-11: a máquina virtual de cada distro

O Brahm pediu para seguir para a C-011 depois do #11. Este pull request
(#12) traz a especificação [C-011](specs/C-011-maquina-virtual.md) e o
workflow `maquina-virtual.yml`: a imagem de nuvem oficial de cada distro,
conferida pela soma, sobe no QEMU com KVM; dentro dela, o teste instala o
compositor e a sessão do perfil, aplica o rolê, abre cada aplicativo novo
numa sessão Wayland sem tela e desfaz.

- Assumido: o workflow fica fora dos checks obrigatórios e roda quando
  chamado e quando mudam os scripts ou os rolês, pelo tempo que leva.
- Assumido: "abre e continua aberto por 20 segundos" prova que o
  aplicativo funciona; foto da tela fica de fora.
- As cinco máquinas passaram depois de três ajustes na sessão de teste,
  e não no rolê: o Xwayland com a autorização dele (o GIMP 2, o Tk do
  Thonny e os apps Qt 5 do Ubuntu 24.04 falam X11), o nome de soquete
  `wayland-0` (o AppArmor do Ubuntu barra o Evince em outro nome) e um
  barramento de sessão no Debian, cuja imagem vem sem ele.
- Achado: os pacotes recomendados trazem aplicativos que o rolê não pediu
  (as Configurações e o KDE Connect no Debian sem preferência, o leitor
  de documentação do TeX, o visualizador do ImageMagick, o mpv e
  ferramentas de GPS no Arch). Foi ao Brahm como decisão.

### D-051: sem os pacotes recomendados (2026-12-11)

Decisão: Do Brahm, no cartão de decisão: o `bora` instala sem os
recomendados (`--no-install-recommends` no apt,
`install_weak_deps=False` no dnf).

Por quê: A máquina virtual mostrou que os recomendados trazem
aplicativos que a revisão não mostra, pesam no disco e enchem o menu.

Consequências: Um aplicativo que precise de um recomendado para
funcionar aparece na máquina virtual, e o pacote entra no rolê pelo nome.

Resultado: Com a D-051, Debian, Fedora, Arch e Ubuntu 26.04 passaram
na máquina virtual, e os aplicativos que a revisão não mostrava sumiram do
Debian. No Ubuntu 24.04 o Celluloid caiu ao abrir. Os drivers do Mesa e os de
VA-API e VDPAU no desktop do teste não resolveram. O gdb mostrou a queda
dentro da libva-wayland (vaInitialize), chamada pela libmpv ao criar o
contexto de vídeo numa sessão Wayland sem GPU. Num contêiner o Celluloid
cai igual com e sem os recomendados, então a D-051 não parece ser a causa.
O teste continua instalando os drivers de vídeo, como um desktop de
verdade, e o caso ficou na B-015, para a P2.

### 2026-12-12: o script de instalação e o workflow de versões

O Brahm fez o merge do #12 com a B-015 aberta para a P2. Este pull request
(#13) traz a especificação [F-024](specs/F-024-instalacao.md), o
`instalar.sh` e o workflow `versao.yml`. O script confere a soma SHA-256
do binário e a atestação de origem do GitHub com o `cosign` 3.1.6, fixado
pela soma e apagado no fim (D-036, D-047), e só então troca o
`/usr/local/bin/bora` de uma vez.

- Assumido (D-052): o workflow de versões nasce agora, porque a versão de
  teste da D-036 precisa dele; a C-020 fica parcial até a P3.
- O binário sai estático para x86_64 (musl); a compilação foi conferida
  nesta sessão.
- Ficou para a tag de teste: a instalação completa, que só roda
  com uma versão publicada. O Brahm empurra a tag `v0.1.0-teste.1` depois
  do merge (D-048).
- O `cosign` tem uns 140 MB. É o custo da D-047 a cada instalação.
- D-053, do Brahm no cartão de decisão: no Arch o `bora` não sincroniza
  nem atualiza o sistema. Sincronizar sem atualizar tudo quebra o Arch, e
  o `-Syu` mudaria o sistema inteiro, que o desfazer não volta. Quando o
  `pacman -S` falha, o erro pede o `sudo pacman -Syu`. Com isso saiu o
  atalho do executor que esperava o Arch ser validado.

### 2026-12-12: o bora se atualiza

O Brahm fez o merge do #13. Este pull request (#14) traz a parte
`atualizacao` e o comando `bora atualizar` ([F-025 e
F-026](specs/F-025-atualizacao.md)). Ele faz as mesmas conferências do
`instalar.sh`: a soma do binário e a atestação de origem, com o mesmo
`cosign` fixado pela soma.

- Assumido: uma versão pedida pelo nome é instalada mesmo quando não é
  mais nova, para voltar a uma versão anterior ou testar uma pré-versão.
- Assumido: o que a atualização baixa fica em `/var/lib/bora/atualizacao`,
  só do root, e não em `/tmp`, onde outra conta poderia criar a pasta
  antes.
- Assumido: a fronteira 5 da arquitetura passa a dizer que o `cosign`,
  rodado pela `atualizacao`, busca sozinho a raiz de confiança do Sigstore,
  como a D-047 já previa.
- Ficou para a tag de teste: a troca completa, no `versao.yml`.
- Em 2026-12-12 o Brahm empurrou a tag `v0.1.0-teste.1`. O workflow
  publicou a pré-versão; numa máquina limpa, o `instalar.sh` conferiu a
  soma e a atestação e instalou, e o `bora atualizar` trocou o binário
  pela mesma versão. F-024 e F-026 passam a Done.

### 2026-12-12: o catálogo e a página do rolê no site

O Brahm fez o merge do #14 e empurrou a tag `v0.1.0-teste.1`, que passou
completa (veja a entrada do #14). Este pull request (#15) traz
o catálogo de rolês no site (S-010), a página do Pronto para estudar
(S-011) e o manual atualizado (S-012), com a instalação pelo script, o
`bora atualizar` e as distros validadas.

- Assumido: as páginas são HTML escrito à mão, como as outras do site.
  Com um rolê só, gerar o catálogo da `lista.toml` seria código sem uso;
  quando o catálogo crescer, vale gerar.
- A página do rolê traz os comandos da versão "sem preferência" para
  fazer na mão, nas quatro distros (D-008).

### 2026-12-12: o VLC no lugar do Celluloid no Ubuntu 24.04

O Brahm fez o merge do #15. A rodada do #15 mostrou que a queda do
Celluloid no Ubuntu 24.04 é intermitente: ali as cinco máquinas passaram
sem mudança na sessão nem no rolê. O gdb já tinha mostrado a queda dentro
da libva-wayland, numa sessão sem placa de vídeo. O Brahm decidiu trocar
o player (D-054), e este pull request (#16) põe o VLC no passo do GNOME do
Ubuntu 24.04. O VLC já era o player da versão sem preferência, e abre nas
máquinas virtuais. A B-015 fecha com isto.

- Achado: o Brahm instalou a `v0.1.0-teste.1` pelo `instalar.sh` na
  máquina dele, a defiant, e funcionou: a primeira instalação fora do CI.

### 2026-12-12: a fase P2 fecha, com as duas auditorias

O Brahm fez o merge do #16, e a P2 ficou com os 18 itens prontos e nada
no backlog. O fechamento (#17) rodou as duas auditorias, um agente por
vez (L-005):

- **Auditoria do repositório** ([2026-12-12](audits/2026-12-12.md)): um
  alto, três médios e nove baixos. O alto: o `curl` tinha um tempo total
  de 60 segundos, e o `cosign` da atualização tem 147 MB, então o `sudo
  bora atualizar` falhava em qualquer conexão abaixo de uns 20 Mbit/s.
  Agora só um download parado é interrompido. Os médios e cinco baixos
  também foram corrigidos, com testes. O teste novo do catálogo no
  contêiner achou mais um bug: o `curl` que o `bora` instala no Debian e
  no Ubuntu vinha sem os certificados, por causa da D-051, e não baixava
  nada. Agora o `ca-certificates` vem junto. Um baixo não se sustentou, e
  dois ficaram como estão, anotados no relatório.
- **Auditoria de segurança rápida**, sobre o que mudou desde a P1: quatro
  partes olhadas por quatro agentes, nenhum achado. O crítico final
  apontou três partes que a rodada rápida não olhou (o conteúdo do
  catálogo, os scripts de teste do contêiner e a dependência `sha2`); a
  auditoria padrão da P3, do repositório inteiro, cobre as três. As
  notas de endurecimento (o `-q` no `curl` do `instalar.sh`, o ambiente
  limpo para o `cosign`, uma regra no GitHub que limite quem cria tags
  `v*`) ficam para a auditoria da P3 pesar.

A P2 levou 4 dias dos 10 estimados. A estimativa total caiu de 45 para
39 dias; as outras fases ficam como estavam até fecharem.

O Project Kit está na 1.28.3, e o projeto na 1.23.2. Trazer as mudanças
é um trabalho do tamanho de um pull request, e foi para o começo da P3
(B-016), antes da auditoria padrão, que deve rodar com as regras novas.

Depois de ler a explicação da D-052, o Brahm pediu o script numa pasta
`install` (D-055): ele passou para `install/instalar.sh`, no mesmo pull
request.

### 2026-12-12: o kit de agentes na 1.28.3

O kit veio da 1.23.2 para a 1.28.3 (B-016), juntado em três vias como na
atualização anterior: a 1.23.2 do template, a do projeto e a nova. Ficou
o que o projeto tinha ajustado: os nomes, a licença 0BSD, as regras de
permissão estreitas da B-008, o painel publicado pelo `site.yml` e os
passos em português do `checks.yml` e do `check-all.sh`.

Entraram o `scripts/kit.py` (os comandos `defer`, `decide`, `lesson` e
`done`, que escrevem as linhas dos registros), o
`scripts/check-evidence.py` com a lista `docs/inventory/legacy.txt` dos
21 itens prontos antes dele, o resultado do `check-all.sh` guardado para
o relatório de estado e para a trava do pull request, o hook de parada
que pede os registros quando a mudança não tem, a coluna `kit` das
sessões e as seis skills que passam a usar o `kit.py`. As permissões do
`kit.py` seguem a B-008: só as formas que não escolhem um caminho de
saída rodam sem pedir.

A revisão proporcional da 1.27.0 entrou só pela metade. O `review.py
classify` e a conferência do CI vieram, mas o `ci_review` fica `false`,
embora o `review.yml` rode nos pull requests: com `true`, uma mudança
pequena de código iria ao pull request sem revisão local, e a D-030 pede
a revisão de toda tarefa. Pelo mesmo motivo ficaram de fora o texto novo
da regra de fim de tarefa do `AGENTS.md`, o das skills `open-code-review`
e `close-task-set` e o trecho do `setup-github.sh` que liga o
`ci_review`. Fica a pergunta para o Brahm.

A conferência de evidências achou um buraco de verdade: F-020, F-024,
C-011 e R-001 têm um teste que cita o item, mas nenhum teste cita os
critérios das suas especificações (`F-020 AC-1` e assim por diante), e o
`check-all.sh` para nela. Os testes que faltavam vieram no mesmo pull
request (a entrada seguinte).

### 2026-12-12: a P3 começa pelo backlog

O Brahm pediu para começar a P3. Antes da auditoria padrão, o primeiro
pull request (#18) fecha o que a fase herdou:

- B-016: o kit de agentes na 1.28.3 (a entrada acima).
- **A conferência nova de evidências** pede que cada critério de aceite
  de um item pronto seja citado num teste. Quatro itens da P2 falhavam.
  O modo automático bloqueou uma mudança no script da conferência, e o
  Brahm escolheu escrever os testes que faltavam. Vieram o
  `tests/catalogo.rs` (o F-020 pelo binário, com um `curl` falso que
  serve a pasta e anota os argumentos), o `tests/instalar/raiz.sh` (o
  instalador como root no CI: a soma errada, o `cosign` errado e a
  atestação de outra tag param sem tocar no `/usr/local/bin`) e o
  `install/conferir-tag.sh`, que tira do `versao.yml` a conferência da
  tag para ela ter teste. Os testes da máquina virtual e do contêiner
  passaram a citar os critérios do C-011 e do R-001.
- B-017: os três ramos do `cli.rs` têm teste. O root e as sessões de
  desktop entram como parâmetro no `aplicar`, e a recusa de arquitetura
  e o aviso do `conferir` viraram funções pequenas.
- B-007: a revisão automática lê as regras da branch base (copiadas
  em `.review/base/`), e não as do pull request, e roda o Python com
  `-I`. O `python3 -c` rodava com a pasta do pull request no caminho dos
  módulos. Quando ela passa sem revisar, o resumo da verificação diz.
- B-003 (D-056): o Brahm escolheu tirar o `ocr`. O passo do npm saiu
  do job que depois recebe o token da revisão, e os arquivos são
  escolhidos pelo git.

### 2026-12-12: a auditoria de segurança padrão da P3

O Brahm aprovou o merge do #18 e a auditoria padrão do repositório
inteiro começou em seguida (85ea87c). Os agentes rodaram um de cada vez
(L-005): um reconhecimento, nove caçadores em duas ondas, três críticos de
cobertura, três validadores e três verificadores, 19 ao todo. As 24
unidades de cobertura fecharam, e o crítico final não pediu mais nada. O
relatório completo está numa página privada, linkada no `audits.tsv`.

Nenhum achado confirmado. Ficaram três pistas, cada uma dependendo de um
fato fora do código:

- `S-013`: os comandos de conferir de um rolê rodavam com o usuário
  trocado, mas no terminal do bora root. Onde o kernel deixa usar o
  TIOCSTI, eles podiam digitar no bora ou no shell root. Agora rodam numa
  sessão nova pelo `setsid` do util-linux, porque o `unsafe` proibido
  deixa de fora o `setsid()` no próprio processo. Tem teste.
- `S-012`: a revisão automática julgava o pull request contra a base
  escolhida por quem o abriu, e trocar a base para a main não roda a
  revisão de novo. Agora ela falha quando a base não é a main.
- `S-014`: qualquer tag `v*` publica uma versão atestada que o `bora
  atualizar` aceita, e o repositório não tem regra para tags. Mudar o
  workflow não resolve, porque ele roda a partir do commit da tag. Hoje só
  o Brahm escreve no repositório; a correção é uma regra de tags no
  GitHub. O acesso deste ambiente não deixa criar regras, então o Brahm
  criou a "Tags de versão: só o dono": criar, mudar e apagar uma tag
  `v*` só para o admin (B-018).

As 32 notas de endurecimento (sem fronteira atravessada) ficam no
relatório; nenhuma virou trabalho nesta fase.

### 2026-12-12: a 0.1.0 publicada e a P3 fechada

Com o #19 na main, o Brahm criou a tag `v0.1.0`. O workflow de versões
publicou o binário, a SHA256SUMS e a atestação, e o job seguinte instalou
pelo script e rodou a versão. Na defiant, o `sudo bora atualizar` disse
que já estava na mais nova, porque a versão de teste se apresenta como
0.1.0. Pedida pelo nome (`sudo bora atualizar v0.1.0`), a troca baixou,
conferiu a soma e a atestação e instalou. Com isso a F-030, a C-020 e a
C-021 estão prontas.

A auditoria do repositório do fechamento (`docs/audits/2026-12-12-p3.md`)
não achou nada crítico ou alto. Ficaram três médios:

- **A versão de teste diz ser a 0.1.0**, então o `atualizar` não oferece
  a final a quem a tem: B-019, na P4.
- **O `check-evidence.py` não vê os testes de unidade em `src/`**, o que
  deixa itens testados como legacy: B-020, na P4, com a correção levada
  ao template.
- **O `raiz.sh` dependia da versão de teste**, e um check obrigatório
  travaria se ela sumisse. Passou a usar a `v0.1.0` neste pull request.

A P3 levou um dia, contra os dois da estimativa. A estimativa total fica
em 39 dias. Não há decisão assumida esperando o Brahm nem lição aberta.
O kit foi atualizado no começo da fase (1.28.3).

Daqui para a frente, cada entrada da linha do tempo é o título e a
descrição de um pull request, como entraram na `main` com squash, da
mais nova para a mais velha. O `scripts/records.py` as escreve entre as
marcas abaixo; o que está acima delas foi escrito à mão até o #20.

<!-- records: begin, after 3ce3078 -->
<!-- Built by scripts/records.py from the commits of main: edit the pull request, not these lines. -->

### 2026-12-24

#### Testa e cobra os critérios do inventário (B-024) (#29)

_Requested by **Brahm** · [project
thread](https://claude.ai/code/project/chan_017KDnqTgmv8XSoC71hRScsQ?thread=cmsg_017KDnqTgmv8XSoC71hRScsQR6ebyt3cAmNYsNRurHjoKB)_

##### O que muda

O inventário ganha os testes que faltavam, e a conferência de evidências
passa a cobrar os critérios dele. O comportamento do `bora` não muda.

- O `check-evidence.py` cobra o critério escrito com o id do item
(`F-041 AC-1`), em qualquer página de `docs/specs`. Antes, os 16
critérios do inventário passavam sem ninguém conferir.
- Testes novos: os discos virtuais e os vazios ficam de fora, as placas
de vídeo, as interfaces de rede, a máquina sem systemd, a máquina sem o
comando `ip`, e cada leitura que falha vira aviso.
- O teste em contêiner grava o inventário como root com `SUDO_UID` e
confere o dono, o modo `0600` e a lista de pacotes do dpkg, do rpm e do
pacman.
- Para os testes entrarem, as funções de leitura recebem a pasta e o
programa como parâmetro.
- O critério "Todos" da especificação virou o F-045 AC-4.

##### Itens do inventário e decisões

B-024, dos itens F-040 a F-046. A P5 fica em andamento no painel.
Nenhuma decisão nova.

##### Decisões assumidas

Nenhuma.

##### Como foi testado

- O teste novo do `check-evidence.py` falhou antes da correção e passa
depois dela.
- O `scripts/check-all.sh` passou, menos a conferência de licenças, que
o CI roda (o `reuse` não está instalado na sessão).
- A parte nova do teste em contêiner passou em Ubuntu 24.04 e 26.04,
Debian 13, Fedora 45 e Arch. O resto desse teste parou por falta de rede
nos contêineres da sessão, e o CI o roda inteiro.
- A revisão de código leu 15 de 15 arquivos, sem achados. A de segurança
não encontrou fronteira de confiança alterada. As duas foram feitas por
quem escreveu a mudança.

##### Risco do merge

Baixo. A leitura dos serviços com um systemd de verdade continua coberta
só por saídas copiadas do `systemctl`.

##### Ficou por fazer

Levar a lição L-015 ao template do Project Kit, junto com a L-013 e a
L-014.

##### Registros atualizados

`docs/backlog/deferred.tsv`, `docs/dashboard/phases.tsv`,
`docs/dashboard/reviews.tsv`, `docs/lessons.md` (L-015), a especificação
do F-040, `HISTORY.md` e `docs/project-log.md`.

---
_Generated by [Claude Code](https://claude.ai/code)_

---------

#### Confirma as decisões D-057, D-058 e D-059 (#27)

_Requested by **Brahm** · [project
thread](https://claude.ai/code/project/chan_017KDnqTgmv8XSoC71hRScsQ?thread=cmsg_017KDnqTgmv8XSoC71hRScsQR6ebyt3cAmNYsNRurHjoKB)_

##### O que muda

O Brahm confirmou em 2026-12-23 as três decisões que o agente tinha
assumido: a D-057, a D-058 e a D-059. Elas passam a `Current` no
registro de decisões. O `HISTORY.md` e o diário recebem a entrada do
#26.

##### Itens do inventário e decisões

D-057 (o perfil `guided` do kit), D-058 (os três modos do `bora
inventario`) e D-059 (o que vai no resumo para a IA).

##### Decisões assumidas

Nenhuma.

##### Como foi testado

`scripts/check-all.sh` passou, menos a conferência de licenças, que o CI
roda. Revisão: 3 de 3 arquivos, sem achados. A mudança só toca
registros, e nenhuma fronteira de segurança.

##### Risco do merge

Um revert desfaz tudo. Nenhum código muda.

##### Ficou por fazer

Nada.

##### Registros atualizados

- [x] `docs/decisions.md`
- [x] O título e esta descrição

---
_Generated by [Claude Code](https://claude.ai/code)_

---------

#### Fecha a P4, o inventário completo, com as auditorias da fase (#26)

_Requested by **Brahm** · [project
thread](https://claude.ai/code/project/chan_017KDnqTgmv8XSoC71hRScsQ?thread=cmsg_017KDnqTgmv8XSoC71hRScsQR6ebyt3cAmNYsNRurHjoKB)_

##### O que muda

A P4, o inventário completo, fecha. As duas auditorias rodaram e nenhuma
achou nada que bloqueie a fase. O backlog da P4 está em zero, a fase
está marcada como feita em 2026-12-23, e a estimativa total caiu de 39
para 38 dias: a P4 levou 2 dos 3 dias previstos.

- A auditoria do código
([docs/audits/2026-12-23-p4.md](https://github.com/brahm/linux-para-todos-os-roles/blob/main/docs/audits/2026-12-23-p4.md))
achou 2 médios e 6 baixos. O médio dos critérios que a conferência de
evidências não enxerga virou a B-024, para a P5. O outro médio, um teste
do resumo que falhava numa máquina com o `systemd-machined` ou o
`dnsmasq` ativos, foi corrigido aqui (B-025): o teste confere as chaves
do JSON, e não o texto.
- A auditoria de segurança, rápida e só no que mudou desde a P3, não
confirmou nenhum achado. Ela rejeitou três candidatos e deixou quatro
notas de endurecimento. As funções da auditoria rodaram uma depois da
outra (L-005), no mesmo agente, sem isolamento entre elas.
- O `records.py` passa a escrever os links relativos da descrição a
partir da raiz do repositório. O link do #25 para a especificação
quebrava a conferência de links do diário (L-014).

##### Itens do inventário e decisões

Fecha a fase P4 (F-040 a F-046), a B-025 e a auditoria de segurança da
fase. Nenhuma decisão nova.

##### Decisões assumidas

Nenhuma nova. As assumidas que esperam a confirmação do Brahm são a
D-057, a D-058 e a D-059.

##### Como foi testado

- `scripts/check-all.sh` passou inteiro.
- `python3 scripts/check-backlog.py --phase P4` e `python3
scripts/security.py check --phase P4` passaram.
- O teste novo do `records.py` falhou antes da correção.
- Revisão de código: 10 de 10 arquivos, com um achado baixo dispensado.

##### Risco do merge

Um revert desfaz tudo. Só mudam registros, um teste e o `records.py`.

##### Ficou por fazer

- B-024 (P5): escrever os critérios do F-040 a F-046 de um jeito que o
`check-evidence.py` enxergue, e testar os que faltam.
- Os seis achados baixos da auditoria do código ficaram no relatório,
sem linha no backlog.
- As lições L-013 e L-014 esperam ser levadas ao template do kit.

##### Registros atualizados

- [x] `docs/dashboard/phases.tsv`, `docs/roadmap.md` e
`docs/dashboard/forecast.tsv`
- [x] `docs/backlog/deferred.tsv` (e `scripts/check-backlog.py` passa)
- [x] `docs/security/audits.tsv`
- [x] `docs/lessons.md`, com a L-014

---
_Generated by [Claude Code](https://claude.ai/code)_

---------

### 2026-12-23

#### Constrói o inventário completo do bora, com o arquivo e o resumo para a IA (#25)

_Requested by **Brahm** · [project
thread](https://claude.ai/code/project/chan_017KDnqTgmv8XSoC71hRScsQ?thread=cmsg_017KDnqTgmv8XSoC71hRScsQR6ebyt3cAmNYsNRurHjoKB)_

##### O que muda

O `bora inventario` passa a levantar a máquina inteira: o sistema, o
hardware, os pacotes, os serviços e a rede. `bora inventario --gravar
ARQUIVO` grava tudo em JSON, com `formato` 1, e `bora inventario
--resumo` mostra o resumo sem dados sensíveis que a P5 vai pôr no prompt
de ajuste. Um `os-release` que não é UTF-8 não derruba mais o inventário
(achado 3 da auditoria de 2026-12-02).

Junto vão os dois bugs da fase. B-019: a tag de uma versão tem que ser
igual à versão do `Cargo.toml`, e uma pré-versão leva o sufixo no
`Cargo.toml` também, para o binário de teste não se dizer a versão
final. B-023: o `review.py` e o `update-kit.py` pedem o id de arquivo ao
`git hash-object`, no formato do repositório (SHA-256 aqui), em vez de
calcular SHA-1 à mão.

O código novo fica em `src/inventario/`, um arquivo por parte (hardware,
sistema, pacotes, serviços, rede e resumo). Cada leitura do sistema tem
a interpretação numa função que recebe o texto, testada com cópias das
saídas de verdade. Uma parte que não pode ser lida, como os serviços num
contêiner sem systemd, vira aviso, e o resto sai.

##### Itens do inventário e decisões

F-040 a F-046, especificados em
[docs/specs/F-040-inventario-completo.md](/docs/specs/F-040-inventario-completo.md).
B-019 e B-023 fechadas. Segue a D-003, a D-010 (a escrita do arquivo
passa pela `arquivos`, que recusa link simbólico), a D-048 e a D-050.

##### Decisões assumidas

- D-058 (assumida): os três modos do `bora inventario`; o arquivo em
JSON com modo `0600` e, com `sudo`, dono igual a quem chamou; os pacotes
dos bancos presentes (`dpkg`, `rpm`, `pacman`), sem Flatpak nem Snap;
uma parte ilegível vira aviso.
- D-059 (assumida): o resumo leva distro, hardware sem modelo de disco,
sessões, início, UEFI, idioma, contagem de pacotes, serviços ativos e
com falha sem a instância, e a contagem de interfaces. Ficam fora o nome
da máquina, MAC, IP, gateway, DNS, fuso, os nomes das interfaces e a
lista de pacotes.

##### Como foi testado

- `scripts/check-all.sh` passou inteiro: 130 testes de unidade, 15 de
linha de comando e 28 dos scripts.
- `tests/instalar/testar.sh` rodado como pessoa comum: a tag
`v0.1.0-teste.1` agora é recusada com o `Cargo.toml` em `0.1.0`. O teste
falhou antes da correção.
- Os três testes novos da B-023 falharam antes da correção e conferem o
id contra o próprio git num repositório SHA-256.
- O teste do achado 3 não compilava antes (a função não existia); agora
lê um `os-release` em Latin-1.
- `f046_o_resumo_nao_leva_dado_sensivel` monta um inventário cheio de
dados sensíveis e confere que nenhum aparece no resumo.
- O `bora inventario` rodou neste contêiner (Ubuntu 24.04, sem systemd e
sem o comando `ip`) e saiu com os dois avisos esperados. Não rodou numa
máquina com systemd, nem no Fedora ou no Arch: a leitura do `rpm`, do
`pacman` e do `systemctl` está conferida só pelas cópias das saídas nos
testes. Os testes em contêiner do CI rodam o `bora`, mas não o
`inventario`.
- Revisão de código: 26 de 26 arquivos. Um achado médio e um baixo,
corrigidos no segundo commit: o `--gravar` apagava qualquer arquivo com
o nome dado (agora só troca um inventário antigo) e a rota padrão era a
primeira da lista, e não a de menor métrica. Um baixo dispensado: o
resumo leva os nomes dos serviços, que a pessoa pode ter criado; na P5 o
resumo deve ser mostrado antes de ir para a IA.
- Revisão de segurança: as fronteiras tocadas são a escrita como root
(pela `arquivos`), o resumo que vai para a IA (fronteira 8) e os
comandos que o inventário roda (nomes fixos, sem argumento vindo de
fora). Nenhum achado. A segunda leitura foi minha, e não de um agente
independente.

##### Risco do merge

Um revert desfaz tudo. A saída do `bora inventario` muda, e um script
que lesse as cinco linhas antigas veria mais linhas. A próxima
pré-versão precisa da versão com sufixo no `Cargo.toml` antes da tag;
sem isso, o workflow de versões recusa a tag.

##### Ficou por fazer

- A correção da B-023 ainda não foi levada ao template do kit, que fica
fora deste repositório. Ela está registrada como lição proposta (L-013).
- A P4 fica `in-progress`: todos os itens estão feitos, e o fechamento
da fase (auditoria do código e a revisão do backlog) é o próximo passo.
- O exemplo do `bora inventario` no manual é ilustrativo, de um notebook
com Ubuntu; pode dar lugar à saída de uma máquina de verdade.

##### Registros atualizados

- [x] Linhas do inventário e `docs/dashboard/phases.tsv`
- [x] `docs/backlog/deferred.tsv` (e `scripts/check-backlog.py` passa)
- [x] O título, uma mudança em palavras simples
- [x] Esta descrição
- [x] `docs/decisions.md`, com a D-058 e a D-059
- [x] `docs/lessons.md`, com a L-013

---
_Generated by [Claude Code](https://claude.ai/code)_

---------

### 2026-12-14

#### Atualiza o Project Kit para a 2.0.10 (#24)

_Requested by **Brahm** · [project
thread](https://claude.ai/code/project/chan_017KDnqTgmv8XSoC71hRScsQ?thread=cmsg_017KDnqTgmv8XSoC71hRScsQLURXAACtEXdcNweWgqubPe)_

##### O que muda

O projeto passa do Project Kit 2.0.9 para o 2.0.10, a versão mais nova
do [brahm/project-kit](https://github.com/brahm/project-kit). A 2.0.10
só muda texto: o kit diz que é o ponto de partida do projeto, e que
trazer uma versão nova é escolha do Brahm. O `close-phase` deixa de
pedir a atualização no fim de cada fase e só avisa em uma linha que há
versão nova; o `docs/guided.md` e a skill `update-from-template` dizem o
mesmo.

A junção do `update-kit.py` não teve conflito. O parágrafo novo do
`docs/kit.md` deixou a página com 31% de frases longas, acima do limite
da conferência da prosa, e dividi em frases curtas o parágrafo do
projeto sobre o `ci_review`. O `HISTORY.md` e o diário trazem a entrada
do #23.

##### Itens do inventário e decisões

C-001 (o Project Kit no projeto). Segue a D-030. Nenhuma decisão nova.

##### Decisões assumidas

Nenhuma.

##### Como foi testado

- `scripts/check-all.sh` passou inteiro.
- Revisão de código registrada: 1 achado baixo, corrigido (a frase longa
do `docs/kit.md`). Sem mudança de código nem de segurança: só texto de
skills e páginas.

##### Risco do merge

Um revert desfaz tudo. Nada muda em código, workflow ou permissão.

##### Ficou por fazer

- B-023 continua na P4, para o template.
- O `docs/kit.md` da 2.0.10 falha a conferência da prosa do próprio kit
(31% de frases longas). Vale levar ao template junto com a B-023.

---
_Generated by [Claude Code](https://claude.ai/code)_

---------

### 2026-12-13

#### Atualiza o Project Kit para a 2.0.9 (#23)

_Requested by **Brahm** · [project thread](https://claude.ai/code/project/chan_017KDnqTgmv8XSoC71hRScsQ?thread=cmsg_017KDnqTgmv8XSoC71hRScsQLURXAACtEXdcNweWgqubPe)_

##### O que muda

O projeto passa do Project Kit 2.0.1 para o 2.0.9, a versão mais nova do [brahm/project-kit](https://github.com/brahm/project-kit). Desta vez o `update-kit.py` do kit juntou tudo em três vias e marcou sete conflitos, resolvidos à mão.

O que a 2.0.8 e a 2.0.9 trazem e o projeto já fazia por conta própria:

- O `review.yml` do kit agora tem o endurecimento que o projeto tinha: recusa a base que não é a `main`, lê as regras do ramo de base, roda o Python com `-I` e não instala o `ocr` pelo npm. O arquivo fica com o texto do kit, mudando só a `actions/checkout` para a v7.0.1.
- Todas as actions do kit vêm fixadas por SHA, e o `security.py check` falha numa action fixada por tag.
- O `kit.py decide` acha as tabelas traduzidas pelas marcas `` e ``, que o `decisions.md` ganhou. A correção local do #22 saiu.
- O `records.py` escreve os títulos em português.
- A conferência da prosa só cobra os sinais nas linhas que a mudança toca.
- O `check-evidence.py` só conta um módulo de teste do Rust escrito no próprio arquivo, como a correção do #22, e o arquivo volta ao texto do kit (2.0.9).
- O `setup-github.sh` põe os checks exigidos numa regra própria, sem exceção, como o projeto já fazia (2.0.9).

O que ficou do projeto, contra o texto do kit:

- No `checks.yml`, os passos do projeto: o REUSE pela action fixada por SHA, e não por `pip install` sem soma; a `classify` sem `--ci-review` (D-030).
- No `setup-github.sh`, o texto do kit com duas mudanças: os checks exigidos só valem vindos do GitHub Actions (`integration_id` 15368), e não há o `ci_review_on` (D-030).

O `docs/kit.toml` ganhou o endereço do painel, e a nota `docs/brain/kit.md` foi reescrita: diz o que o kit já resolve e o que ainda precisa ser guardado a cada atualização.

##### Itens do inventário e decisões

C-001 (o Project Kit no projeto). Segue a D-010, a D-022, a D-030 e a D-056. Nenhuma decisão nova.

##### Decisões assumidas

Nenhuma.

##### Como foi testado

- `scripts/check-all.sh` passou inteiro, com o REUSE (reuse 6.3.0).
- `scripts/testes/test_scripts_do_kit.py` passou com o `check-evidence.py` da 2.0.9. Com o da 2.0.8, o teste do `mod testes;` falhava.
- Revisão de código registrada: 4 achados, todos corrigidos. Os arquivos iguais ao modelo do kit foram comparados byte a byte com ele e rodados pelo check-all, sem leitura linha a linha.
- Não rodei o `setup-github.sh` de verdade: o `gh` desta sessão não passa na conferência de login dele. Conferi a sintaxe e a leitura dos jobs do `project.yml`.

##### Risco do merge

Um revert desfaz tudo. O risco está no CI: a revisão automática muda de texto e de versão da action.

##### Ficou por fazer

- B-023, na P4: o `review.py` e o `update-kit.py` do kit calculam o id de arquivo com SHA-1, e este repositório usa SHA-256. A revisão automática achou; o efeito é do lado seguro (revisa mais), e com o `ci_review` em `false` o `kit-files.tsv` nem atua aqui. A correção é do template.

#### Corrige três conferências do kit para o projeto e guarda os ajustes do kit fora do docs/kit.md (#22)

_Requested by **Brahm** · [project
thread](https://claude.ai/code/project/chan_01VP2BhCP1Gi7JimwRgnLNqE?thread=cmsg_01VP2BhCP1Gi7JimwRgnLNqENqEsaNNBB1cXBh691NtMMD)_

##### O que muda

Este pull request vem depois do #21 e corrige o que a atualização para o
kit 2.0.1 deixou de errado e é do projeto.

- O `scripts/check-evidence.py` passa a ver os testes de unidade do
Rust, no `mod testes` de cada arquivo de `src/` (B-020). R-003, R-004 e
R-005 saíram do `docs/inventory/legacy.txt`, porque agora têm evidência.
- O `scripts/kit.py decide` acha as tabelas Em vigor e Substituídas do
`docs/decisions.md` pela ordem, quando os títulos não estão em inglês
(B-021). Antes, o comando saía sem escrever nada.
- O texto de teste com SPDX em `src/catalogo.rs` fica entre
`REUSE-IgnoreStart` e `REUSE-IgnoreEnd`, e a reuse 6.3.0 passa (B-022).
- O `CONTRIBUTING.md` ganha a âncora `comments`. O link da regra 9 do
kit cai na seção Comentários. O `writing-style.md` e o `review.md`
voltam ao texto do kit, e a linha do bloco `project` que explicava o
link saiu. A lista de rótulos em negrito da seção "O que uma mudança
precisa ter" virou texto corrido, porque a conferência da prosa passou a
ler a página.
- A lista do que juntar à mão a cada atualização do kit saiu do fim do
`docs/kit.md` para a nota `docs/brain/kit.md`. O `docs/kit.md` é do kit,
e a atualização seguinte apagaria a lista com o resto do texto.
- As lições L-007 a L-012 ficam como `proposed`, para o template.

O `check-evidence.py` e o `kit.py` são do kit. Os dois ajustes estão na
nota `docs/brain/kit.md` até o template trazer a correção.

##### Itens do inventário e decisões

C-001 (o Project Kit no projeto). Segue a D-010, a D-019, a D-021 e a
D-030. Nenhuma decisão nova.

##### Como foi testado

- `scripts/testes/test_scripts_do_kit.py`: o teste do `mod testes` e os
dois do `kit.py decide` falhavam antes das correções. Um terceiro teste
confere que `mod testes;` (o módulo em outro arquivo) não faz o resto do
arquivo contar como teste.
- `scripts/testes/test_ancoras.py` confere a âncora de todo link entre
as páginas. Falhava antes em `AGENTS.md: CONTRIBUTING.md#comments`.
- `reuse lint` com a reuse 6.3.0: falhava antes com uma expressão SPDX
inválida, e agora passa.
- `scripts/check-all.sh` passou inteiro, com a reuse 6.3.0. Não rodei os
testes em contêiner (`BORA_CONTEINER=1`).
- Revisão de código registrada em `docs/dashboard/reviews.tsv`: 15
arquivos, 2 achados, 1 corrigido e 1 descartado com o motivo. O
`security-review` não achou nada: as mudanças leem arquivos do
repositório e escrevem registros locais, sem cruzar uma fronteira de
confiança.

##### Ficou por fazer

- O `setup-github.sh`, rodado de novo sem `--check`, ainda tiraria da
regra da `main` os jobs do `project.yml`. A correção vem do template.
- A junção em três vias entrou no kit 2.0.3, e o endurecimento do CI no
2.0.7. O projeto os recebe na próxima atualização do kit.

##### Registros

- [x] `docs/backlog/deferred.tsv`: B-020, B-021 e B-022 feitas
- [x] `docs/lessons.md`: L-007 a L-012, `proposed`
- [x] `docs/dashboard/reviews.tsv`
- [ ] Inventário e fases: sem mudança de estado

---
_Generated by [Claude Code](https://claude.ai/code)_

---------

#### Atualiza o Project Kit para a 2.0.1 (#21)

_Requested by **Brahm** · [project thread](https://claude.ai/code/project/chan_017KDnqTgmv8XSoC71hRScsQ?thread=cmsg_017KDnqTgmv8XSoC71hRScsQLURXAACtEXdcNweWgqubPe)_

##### O que muda

O projeto passa do Project Kit 1.28.3 para o 2.0.1, a versão mais nova do [brahm/project-kit](https://github.com/brahm/project-kit). A troca foi feita pela migração do próprio kit (`tools/migrate-1x.py`) e revisada à mão. Os arquivos do kit que o projeto tinha ajustado foram juntados com `git merge-file`, com o modelo 1.28.3 como base, para não perder o que era do projeto.

O que a 2.0 traz para cá:

- O `AGENTS.md` novo, mais curto, com as regras do projeto num bloco que as próximas atualizações não tocam.
- O `docs/kit.toml`, com os valores do projeto e o perfil `guided` (os passos de `docs/guided.md` em toda tarefa).
- O `HISTORY.md` e a linha do tempo do diário passam a sair do título e da descrição de cada pull request, pelo `scripts/records.py`, depois do merge com squash. O que veio até o #20 fica como foi escrito.
- A conferência da prosa (`scripts/check-prose.py`) nas páginas que a mudança toca, no texto do pull request e nas mensagens dos commits. O diário e o `engineering.md` perderam os rótulos em negrito que ela recusa.
- As skills `defer-work`, `record-decision` e `capture-lesson` viram comandos do `scripts/kit.py`; `humanizer` vira `fix-prose`; `interview-owner` e `report-to-owner` viram `interview-maker` e `report-to-maker`.

O que foi mantido do projeto, contra a cópia do kit:

- As actions fixadas por SHA (D-010) no `checks.yml` e no `review.yml`.
- No `review.yml`, a conferência do ramo de base (S-012), as regras lidas do ramo de base (B-007), o `python3 -I` e nada de `ocr` pelo npm (D-056).
- As duas regras da main do `setup-github.sh` e a revisão de toda tarefa (D-030) no `open-code-review` e no `close-task-set`.
- As permissões mais estreitas do `.claude/settings.json` e as páginas de `docs` escritas em português.
- O `dashboard.yml` do kit saiu de novo (D-022).

As conferências do bora, dos workflows e do site foram para `scripts/project-checks.sh` e `.github/workflows/project.yml`, que o kit não troca. Os jobs têm os mesmos nomes, então as conferências exigidas na main continuam as mesmas. O `site.yml` agora baixa o histórico inteiro, porque o painel lê os dias do git.

##### Itens do inventário e decisões

C-001 (o Project Kit no projeto). Segue a D-010, a D-017, a D-021, a D-022, a D-030 e a D-056.

##### Decisões assumidas

D-057 (assumida): o perfil `guided`, e o histórico e o diário montados a partir dos pull requests, com os títulos de seção que o kit escreve em inglês.

##### Como foi testado

- `scripts/check-all.sh` passou: formatação, clippy, testes e documentação do bora, os workflows, os scripts do projeto, o instalador, o site, o backlog, o painel, o registro de segurança, o segundo cérebro, as páginas, a prosa, as evidências e o REUSE (reuse 5.0.2, a mesma série do CI).
- `scripts/conferir-workflows.py`: os sete workflows com YAML válido e as actions fixadas por SHA.
- Revisão de código registrada em `docs/dashboard/reviews.tsv`: 8 achados, 7 corrigidos e 1 na B-021. Os arquivos copiados sem mudança do modelo 2.0.1 foram comparados byte a byte com ele e rodados pelo check-all, sem leitura linha a linha.
- Não rodei os testes em contêiner (`BORA_CONTEINER=1`); o CI roda.

##### Risco do merge

Um revert desfaz tudo. O que pode quebrar é o CI: os jobs mudaram de arquivo, e a conferência da prosa é nova. Na próxima atualização do kit, o `update-kit.py` vai copiar de novo o texto do modelo sobre os arquivos que o projeto ajustou; o `docs/kit.md` lista o que juntar à mão.

##### Ficou por fazer

- B-020 continua na P4: a 2.0.1 não resolve. O `check-evidence.py` ainda só vê testes em pastas `tests/` ou em arquivos com nome de teste, e não os `mod testes` de `src/`.
- B-021, na P4: o `kit.py decide` não acha as tabelas do `decisions.md`, que se chamam Em vigor e Substituídas. Já era assim na 1.28.3.
- B-022, na P4: a reuse 6.x recusa o texto de teste de `src/catalogo.rs`; a 5.x do CI aceita.
- Para o histórico sair do pull request, o merge com squash precisa usar o título e a descrição: em Settings, General, Pull Requests, "Default commit message" igual a "Pull request title and description". Hoje está em "Default message".

##### Registros

- [x] Inventário e `docs/dashboard/phases.tsv` (sem mudança de estado)
- [x] `docs/backlog/deferred.tsv`, com a B-021 e a B-022
- [x] O título vira a linha do `HISTORY.md`
- [x] Esta descrição vira a entrada do diário
- [x] `docs/decisions.md`, com a D-057
- [ ] `docs/lessons.md`: sem correção do Brahm

---
_Generated by [Claude Code](https://claude.ai/code)_

<!-- records: end -->

## Decisões, com os motivos e as consequências

### As decisões do briefing (D-001 a D-020, 2026-12-02)

Todas vêm do briefing do Brahm e estão em vigor. Os motivos, nas palavras
dele onde elas existem:

- O alvo e o MVP (D-001, D-002): O `bora` aplica, ou ajusta e aplica,
  rolês reversíveis. O primeiro rolê, "Pronto para estudar", é o MVP.
  O que veio depois: o roteiro põe o motor das três operações (P1)
  antes do primeiro rolê (P2).
- O inventário (D-003): O `bora` "faz e registra o inventário completo
  do computador". O que veio depois: o MVP usa só uma fatia dele, e o
  inventário completo ficou para P4, antes do ajuste com IA, que é quem
  precisa dele.
- O catálogo (D-004): O `bora` baixa a lista do repositório oficial,
  mostra as descrições e baixa o rolê pedido.
- O ajuste com IA (D-005, D-006): Quando o rolê não foi validado para
  a máquina, o `bora` gera um prompt, e a resposta ajusta o rolê
  localmente. O prompt chega à IA pelo MCP do próprio `bora` ou por
  copiar e colar. O que veio depois: as fases P5 e P6, e a decisão
  assumida D-025 sobre como tratar a resposta.
- O site (D-007, D-008, D-009): No GitHub Pages, mantido pelo GitHub
  Actions, com "linguagem clara, objetiva e didática, sempre com bom
  humor", seguindo a marca da pasta local do projeto.
- Segurança desde o início (D-010): "Nada de root escrevendo na pasta
  pessoal sem checar links simbólicos, agentes de IA rodando numa caixa de
  areia, actions fixadas por SHA e releases com atestação de origem."
  O que veio depois: as fronteiras 4 e 6 da arquitetura, a conferência
  das actions no CI e as duas fases de auditoria (D-024).
- A licença (D-011): 0BSD.
- As regras permanentes (D-012 a D-019): Versões em 0.x até o Brahm
  decidir; nada de interface gráfica; o README só com o projeto, o status,
  como compilar e como contribuir; código comentado; o diagrama de
  arquitetura em documento próprio; o Project Kit desde o primeiro commit;
  o CI validando o YAML dos workflows e a `main` só pelo CI; tudo em
  português do Brasil. O que veio depois: elas estão no começo do
  [AGENTS.md](../AGENTS.md), para todo agente ler antes de mudar algo.
- A `main` nasce com o kit (D-020): O repositório novo estava vazio, e
  um pull request precisa de uma base. O Brahm aprovou criar a `main` com
  o primeiro commit do kit e mandar todo o resto por pull request.

### D-031 a D-034: os ajustes do Brahm no roteiro (2026-12-02)

Decisão: O Brahm leu o roteiro e escreveu, fase por fase:

- P1: "adicionar a esta fase as definições do esquema de um rolê para que
  eles sejam criados e ou adaptados pelo próprio bora" (D-031).
- P2: "Pronto para estudar, no Ubuntu LTS mais novo, no Debian estável,
  Fedora mais novo e Arch Linux" (D-032), com "script de instalação
  usando curl e parâmetro para verificar atualizações e se auto
  atualizar" (D-033).
- P8: "site completo, com animações e versão clara e escura automática,
  mas que lembre da opção do usuário ao selecionar o respectivo ícone SVG
  presente no menu para indicar a versão do tema" (D-034).

As outras fases ficaram como estavam.

Por quê: Os pedidos vieram sem os motivos.

O que veio depois: Nove linhas novas no inventário. P1 passou a ter 9
linhas e 5 dias, P2 tem 18 e 10, P5 tem 5 e 6, P8 tem 6 e 6. A D-032
substituiu a D-023. A arquitetura ganhou a parte `atualizacao` e o script
de instalação. O texto do roteiro na página inicial do site acompanhou.

Consequências: A estimativa foi de 41 para 49 dias. O formato do rolê
precisa servir para o apt, o dnf e o pacman desde a primeira versão, o
que pesa na especificação de P1. O CI de P2 testa o rolê em quatro
distros. Em P8 o site ganha o primeiro script, e a política de segurança
de conteúdo das páginas muda para aceitar esse arquivo. O parâmetro de
atualização foi lido como um parâmetro do `bora`, e não do script de
instalação: essa leitura é do agente, e o Brahm pode corrigir.

### D-035: o MVP continua em x86_64 (2026-12-02, assumida)

Decisão: As quatro distros do MVP são validadas em computadores
x86_64.

Por quê: A D-023, que foi substituída, dizia x86_64, e o pedido do
Brahm trocou as distros sem falar da arquitetura. Manter o que já valia
é a leitura que muda menos.

O que veio depois: A página de [verificação](verification.md) cita as
duas decisões, a D-032 para as distros e esta para a arquitetura.

Consequências: Um computador ARM fica fora do MVP. Entra por uma
decisão nova, e o achado 2 da [auditoria de
2026-12-02](audits/2026-12-02.md) precisa estar resolvido antes disso.

### D-036: instalar e atualizar só com a origem conferida (2026-12-02, assumida)

Decisão: O script de instalação e a autoatualização só instalam o
binário depois de conferir a soma de verificação e a atestação de origem
da versão. Os dois são construídos e testados em P2, com uma versão de
teste, e conferidos com a versão publicada em P3.

Por quê: O Brahm pediu os dois em P2, e a primeira versão pública só
sai em P3, depois da auditoria (D-024). Um instalador que baixa e roda um
binário sem conferir de onde ele veio desfaz a atestação de origem que o
briefing pede (D-010).

O que veio depois: As linhas F-024 e F-026 dizem o que conferem, e a
F-030 lembra de testar os dois com a versão publicada. A fronteira 5 da
arquitetura passou a citar a atestação.

Consequências: Em P2 o projeto precisa publicar uma versão de teste
com atestação, ou simular uma, para testar os dois. Como isso vai ser
feito é assunto da especificação de P2. Conferir a atestação exige uma
ferramenta na máquina de quem instala, e qual ferramenta é outra pergunta
da mesma especificação.

### D-037: criar um rolê com o `bora` entra em P5 (2026-12-02, assumida)

Decisão: P1 entrega o esquema do rolê. Criar um rolê novo com o
`bora` entra em P5, junto com o ajuste.

Por quê: O Brahm pediu o esquema em P1 "para que" os rolês sejam
criados e adaptados pelo `bora`, e não disse em que fase a criação
entra. Criar e ajustar usam o mesmo esquema e a mesma validação, e
adaptar já é o assunto de P5.

O que veio depois: A linha F-054, em P5, e o item 5 do alvo em
[goals.md](goals.md).

Consequências: O primeiro rolê, em P2, é escrito à mão pelo esquema.
Se o Brahm quiser a criação antes disso, a F-054 muda de fase e P1 ou P2
crescem.

### D-038: a autoatualização é uma parte nova, `atualizacao` (2026-12-02, assumida)

Decisão: A autoatualização é uma parte nova do `bora`, a
`atualizacao`, que baixa pela parte `catalogo` e escreve pela parte
`arquivos`.

Por quê: A fronteira 5 da arquitetura diz que só o `catalogo` fala
com a rede. Pôr a atualização dentro dele juntaria dois trabalhos numa
parte só, e deixá-la baixar por conta própria quebraria a fronteira, o
que seria uma decisão do Brahm.

O que veio depois: A caixa tracejada no diagrama de
[architecture.md](architecture.md) e a linha da tabela de partes.

Consequências: O `catalogo` passa a baixar dois tipos de coisa, rolês
e versões do `bora`, e a especificação de P2 precisa separar bem os dois.

### D-039: o manifesto em TOML e o esquema gerado do código (2026-12-09, assumida)

Decisão: O manifesto do rolê é um arquivo TOML. O esquema é JSON
Schema, gerado dos mesmos tipos em Rust que leem o manifesto. Para isso o
`bora` ganha as primeiras dependências: serde, toml, schemars,
serde_json e rustix.

Por quê: O Brahm pediu um esquema que o próprio `bora` lê (D-031) e
não disse o formato. O TOML é o formato de configuração do mundo Rust,
aceita comentário e texto de várias linhas, e uma pessoa escreve à mão
sem tropeçar em indentação. O JSON Schema é o padrão que os modelos de IA
e o MCP já entendem, o que a P5 e a P6 vão usar. Gerar o esquema dos
tipos deixa uma fonte só: o esquema e a validação não têm como divergir,
e um teste confere a cópia publicada. Escrever um leitor de TOML ou um
gerador de esquema à mão seria mais código e mais risco do que as
dependências, todas mantidas e com licença MIT ou Apache-2.0. O rustix
dá, sem `unsafe`, as chamadas do sistema que a proteção contra links
simbólicos precisa (abrir cada trecho a partir da pasta anterior, com
`O_NOFOLLOW`).

O que veio depois: `src/role.rs`, [a especificação do
formato](specs/F-010-formato-do-role.md) e
[o esquema](specs/esquema-do-role.json). O `Cargo.toml` diz o motivo de
cada dependência.

Consequências: O `bora` passa de zero para cerca de trinta pacotes no
`Cargo.lock`, quase todos do serde e do toml. Cada atualização deles é
uma mudança própria, com os testes. Um formato novo do manifesto muda o
`formato` e precisa ler o anterior.

### D-040: passos de três tipos, que sabem desfazer (2026-12-09, assumida)

Decisão: Um rolê é feito de passos de três tipos: pacotes, arquivo e
comando. Cada tipo sabe aplicar, conferir e desfazer. O comando é uma
lista com o programa e os argumentos, nunca uma linha de shell, e traz o
próprio comando de conferir e o de desfazer.

Por quê: D-002 pede três operações, e o desfazer é o que mais pode dar
errado. Com pacotes e arquivos o `bora` sabe sozinho o que desfazer:
remove só o que instalou e devolve o arquivo que guardou. O comando cobre
o resto (ligar um serviço, por exemplo) sem um tipo novo para cada caso.
Sem shell, o que a pessoa revisa é exatamente o que roda.

O que veio depois: `src/executor.rs` e
[a especificação do motor](specs/F-012-motor-do-role.md).

Consequências: Um tipo novo, como um serviço do systemd, entra quando o
terceiro rolê precisar do mesmo comando. O passo de comando confia no
autor do rolê para o desfazer certo.

### D-041: rolê não validado para a distro é recusado até a P5 (2026-12-09, assumida)

Decisão: Até o ajuste com IA existir, o `bora` recusa aplicar um rolê
numa distro que não está na lista das validadas.

Por quê: A arquitetura manda o rolê não validado para o ajuste (D-005),
que só chega na P5. Aplicar mesmo assim seria rodar como root um roteiro
que ninguém testou naquela distro.

Consequências: Na P1 e na P2, quem usa outra distro recebe a
mensagem com as distros validadas. A P5 troca a recusa pelo ajuste.

### D-055: o script de instalação em `install/` (2026-12-12)

Decisão: O Brahm pediu o script numa pasta chamada `install`, e ele
passou a `install/instalar.sh`. A D-052, assumida, o punha na raiz para a
linha do `curl` ficar curta; a parte dela sobre o workflow de versões
nascer na P2 continua.

Consequências: O endereço do `curl` ganhou `install/` no site, no
manual, na especificação F-024 e nas notas de cada versão publicada. O
endereço antigo deixa de existir quando o #17 entrar na `main`; até
agora só a versão de teste foi instalada por ele.

### D-050: o que entra no Pronto para estudar (2026-12-10)

Decisão: Do Brahm, em 2026-12-10: o rolê supõe um ambiente gráfico já
instalado; só os repositórios oficiais, sem Flatpak no MVP; se uma função
não está nos repositórios das quatro distros, a função inteira fica fora
do MVP; a única configuração é o PDF abrir no leitor; 4 GB de memória.

Por quê: Um rolê que só funciona em parte das distros quebra a
promessa de validar cada uma (D-032), e o Flatpak traz outra fonte de
pacotes para conferir e desfazer.

Consequências: Zotero, Z-Anatomy, SimulIDE, GeoGebra, Joplin e Planify
ficam fora. Voltam quando o Flatpak entrar. A lista de cada desktop está em
[R-001](specs/R-001-pronto-para-estudar.md), e o CI confere os nomes.

### D-049: passos por desktop e por distro (2026-12-10, confirmada)

Decisão: Um passo pode ter `quando = { desktop = [...], distros =
[...] }`. O `bora` acha o GNOME ou o Plasma pelas sessões instaladas,
pergunta se a pessoa prefere os aplicativos feitos para ele, e o rolê
perde os passos que não valem antes da revisão.

Por quê: O Brahm pediu que o Pronto para estudar pergunte se a pessoa
prefere aplicativos que se integram ao desktop, com GTK4 e libadwaita no
GNOME, Qt6 no Plasma e os mais populares nos outros casos. A condição por
distro cobre o que muda entre versões, como o Papers, que não existe no
Ubuntu 24.04, e o Firefox, que no Debian se chama `firefox-esr`. Tirar
os passos antes da revisão deixa o executor e o registro como estavam.

Consequências: O esquema ganhou `Quando` e `Desktop`. O `conferir`
pergunta o desktop de novo, e sem terminal a resposta é não; o atalho
está marcado no código.

Confirmação: O Brahm confirmou em 2026-12-10: "no mvp d-049 vale".
Para quando a regra não servir (outro desktop, outra distro), ele quer
que o `bora` gere um prompt ou fale com um agente, e que o modelo devolva
o rolê adaptado no formato do rolê. Isso é o ajuste com IA, já planejado
em F-050 a F-053 (P5) e F-061 (P6), com a resposta tratada como dado não
confiável (D-025).

### D-045 a D-048: a rede, o catálogo, o binário e a versão de teste (2026-12-10)

Decisões: O agente as propôs no começo da P2, e o Brahm confirmou as
quatro em 2026-12-10. Na D-045 ele acrescentou: "bora precisa verificar
se o curl está instalado antes e instalar se precisar, e em seguida
segue executando o comando".

Por quê: O `curl` já está em quase toda distro e é o que o script de
instalação usa; uma biblioteca de rede e TLS em Rust traria dezenas de
dependências para um binário que roda como root (D-045). A lista no
próprio repositório passa pelo mesmo CI e pela mesma revisão que o
código (D-026, D-046). Um binário estático roda igual nas quatro
distros, e o `cosign` confere a atestação do GitHub sem pedir login
(D-047). A tag da versão de teste é um passo que só o Brahm dá (D-048).

Consequências: O `bora` ganhou a dependência `sha2`, para a soma
dos rolês e do binário. Sem `curl` e sem root, o `bora` pede para rodar
com `sudo`. O `cosign` vira mais uma coisa baixada na instalação, com a
versão e a soma fixas no script.

### D-044: o pacote de que outro depende fica, com aviso (2026-12-09)

Decisão: O Brahm decidiu: no desfazer, um pacote do qual outro
pacote passou a depender fica instalado, com um aviso, e a pendência fica
gravada no registro da aplicação. Ele acrescentou que, mais adiante, o
`bora` pode limpar os pacotes órfãos em lote, quando a pessoa pedir.

Por quê: A auditoria do fechamento da P1 mostrou que esse pacote
fazia o passo falhar sempre e travava o desfazer desta aplicação e das
mais antigas, com a edição do registro à mão como única saída.

Consequências: O desfazer trata o pacote como já trata um arquivo que
mudou depois do rolê (D-042). O pacman ganhou o mesmo ensaio do apt e do
dnf (`pacman -Rsp`), para separar "alguém depende" de outra falha. A
limpeza de órfãos em lote virou a B-013, na P9; ela também resolve a
diferença do apt, que não remove as dependências que o rolê trouxe.

### D-043: o manual ensina a compilar até existir o script (2026-12-09, assumida)

Decisão: Até o script de instalação existir (F-024, P2), o manual
ensina a instalar o `bora` compilando o código: as ferramentas de
compilação da distro, o Rust pelo rustup e o binário copiado para
`/usr/local/bin` com `install -m 0755`. O manual diz que só o Ubuntu
24.04 foi testado numa máquina de verdade.

Por quê: Não existe versão publicada (F-030, P3), então compilar é o
único caminho. O rustup lê a versão do Rust no `rust-toolchain.toml`, que
os pacotes de Rust das distros não garantem. `/usr/local/bin` é onde o
Linux põe o que a pessoa instala à mão, fora do gerenciador de pacotes.

Consequências: No Fedora o `sudo` não procura em `/usr/local/bin`, e
o manual ensina `sudo /usr/local/bin/bora`. Quando o script chegar, a
seção de instalação muda para ele, e a de compilar vai para quem
contribui.

### D-042: links, registro e arquivos mudados (2026-12-09, assumida)

Decisão: O `bora` recusa link simbólico em toda leitura e escrita que
faz em nome de um rolê, e não só dentro da pasta pessoal (D-010). O
registro das aplicações fica em `/var/lib/bora`, só para o root. O
desfazer deixa como está um arquivo que mudou depois do rolê, e avisa onde
ficou a cópia do original.

Por quê: Uma regra só é mais fácil de conferir do que duas, e nenhum
caminho de sistema que um rolê escreve precisa passar por um link.
`/var/lib` é onde o Linux guarda o estado de um programa, e o registro
guarda cópias de arquivos da pessoa, por isso fica fechado. Apagar um
arquivo que alguém editou depois perderia o trabalho dela.

Consequências: Uma distro com um link num trecho do sistema, como o
`/home` do Fedora Silverblue, é recusada; o código marca isso como atalho
deliberado. O registro cresce uma pasta por aplicação.

### D-030: toda tarefa termina com uma revisão em busca de bugs (2026-12-02)

Decisão: O Brahm pediu: "faça um code review em busca de bugs em cada
tarefa, as verificações de segurança e testes devem permanecer".

Por quê: O pedido veio sem o motivo. Ele chegou quando a fase P0
estava para fechar, com o primeiro código do `bora` já na `main`.

O que veio depois: A regra entrou nas regras permanentes do
[AGENTS.md](../AGENTS.md) e nos [objetivos](goals.md). O kit já pedia a
revisão do agente antes de cada pull request; agora ela roda no fim de
cada tarefa, no que a tarefa mudou, e o pull request continua tendo a
dele. A leitura de "cada tarefa" como cada item de trabalho, e não cada
pull request, é do agente, e o Brahm pode corrigir.

Consequências: Um pull request com várias tarefas passa por mais de
uma revisão, o que custa tempo e tokens a mais. As conferências de
segurança (`security-review` em cada conjunto de tarefas, auditoria no
fim de cada fase) e os testes não mudam.

### D-029: o painel mostra o custo das sessões (2026-12-02)

Decisão: O Brahm pediu `show_cost = true` no `config.toml` do painel.
A seção "Como o agente trabalhou" passa a mostrar quanto os tokens de cada
sessão custariam a preço de API.

Por quê: O pedido veio sem o motivo. O kit esconde esse valor por
padrão porque um plano Pro ou Max não o cobra.

O que veio depois: O valor só aparece para as sessões registradas em
`docs/dashboard/sessions.tsv`. O registro é feito por um gancho do Claude
Code no fim de cada turno. Numa sessão em nuvem esse gancho não rodou, e a
linha da primeira sessão foi gravada à mão, com `scripts/sessions.py
record`.

### D-021: os arquivos do kit ficam em inglês (2026-12-02, assumida)

Decisão: As páginas, as skills e os scripts que vêm do Project Kit
ficam em inglês. Tudo o que é do projeto é em português do Brasil.

Por quê: O kit é escrito em inglês de propósito e se atualiza por
cópia (`update-from-template`). Traduzir os arquivos dele faria cada
atualização virar um conflito. O que o Brahm e os visitantes leem (os
objetivos, as decisões, o roteiro, o diário, o README, o site, o código e
os comentários) está em português.

O que veio depois: Algumas páginas misturam os dois idiomas: os
títulos que os scripts leem, as palavras de status e os prefixos do
HISTORY.md ficam em inglês. Consequência a observar: se o Brahm
quiser tudo em português, a tradução do kit é um trabalho à parte, e vale
mais fazê-la no próprio kit.

### D-022: um único workflow publica o site e o painel (2026-12-02, assumida)

Decisão: O site mora em `site/` e a documentação do projeto em
`docs/`. O `site.yml` monta o site, gera o painel em `/painel/` e publica
os dois. O `dashboard.yml` do kit saiu.

Por quê: O GitHub Pages guarda uma publicação só. Com dois workflows
publicando, cada um apagaria o que o outro pôs lá. E `docs/` já é a pasta
dos registros do kit.

O que veio depois: O painel passou a ser publicado a cada commit da
`main`, e não só quando as fontes dele mudam.

### D-023: o MVP é validado primeiro no Ubuntu LTS e no Debian estável (2026-12-02, assumida, substituída pela D-032)

Decisão: O primeiro rolê é validado nessas duas distros, em x86_64.
As outras entram em P9.

Por quê: O briefing fala em rolês validados "para aquela configuração
de máquina e/ou distro", mas não diz por qual começar. As duas são as mais
comuns para quem está começando a estudar, têm versões estáveis para
testar no CI e são da mesma família, o que mantém o primeiro rolê pequeno.

O que veio depois: Os casos de teste do inventário usam o `os-release`
das duas. Quais famílias vêm depois é uma pergunta em aberto para o Brahm
(R-015).

### D-024: duas fases de auditoria de segurança (2026-12-02, assumida)

Decisão: Uma auditoria padrão antes da primeira versão pública (P3) e
outra antes de uma versão liberar o ajuste com IA e o MCP (P7).

Por quê: São as duas vezes em que o risco muda de tamanho: quando o
`bora` passa a rodar como root na máquina de quem baixar, e quando ele
passa a ler texto escrito por um modelo de IA.

O que veio depois: O roteiro ganhou três dias de estimativa para as
duas fases, e nenhuma versão sai sem a auditoria da fase registrada.

### D-025: a resposta de uma IA é dado não confiável (2026-12-02, assumida)

Decisão: O `bora` valida a resposta contra o formato pedido e nunca
executa um rolê ajustado sem mostrar a diferença para o original e
receber a confirmação da pessoa.

Por quê: Um rolê roda com privilégios. Um modelo pode errar, e um
texto malicioso no caminho pode fazê-lo devolver um comando perigoso. O
briefing pede segurança desde o início, e este é o ponto do projeto em que
texto de fora mais perto chega de virar comando.

O que veio depois: A fronteira 6 da arquitetura e as linhas F-051 e
F-053 do inventário.

### D-026: o repositório oficial dos rolês é este (2026-12-02, assumida)

Decisão: Os rolês ficam numa pasta própria deste repositório, e o
`bora` baixa de lá a lista e cada rolê.

Por quê: O briefing fala em "repositório oficial" sem dizer qual. Com
tudo num repositório só, um rolê, o teste dele e a página dele no site
mudam no mesmo pull request, passando pelas mesmas conferências.

O que veio depois: A linha R-004 do inventário. Separar o catálogo
num repositório próprio continua possível, e seria uma decisão nova.

### D-027: a marca fica em `marca/` (2026-12-02, assumida)

Decisão: A pasta `marca/` da pasta local do projeto foi copiada para
o repositório, sem mudanças, e o site usa cópias das imagens.

Por quê: D-009 manda o site seguir a marca, e a marca só existia no
computador do Brahm. No repositório, o site, o README e qualquer
contribuidor usam a mesma fonte, e o CI consegue montar o site.

O que veio depois: A cópia foi conferida por tamanho e por sha256
contra a pasta do Brahm. Uma linha do `marca/README.md` mudou: a que
dizia que o site mora em `docs/`, e ele mora em `site/` (D-022).

### D-028: o `bora` recomeça em 0.1.0 (2026-12-02, assumida)

Decisão: A primeira versão deste repositório é a 0.1.0. As tags do
repositório antigo, de `v0.1.0` a `v0.6.0`, não vêm para cá.

Por quê: O código é novo e ainda não faz o que a 0.6.0 antiga fazia.
Continuar a numeração de onde parou daria a entender o contrário.

Consequência a observar: Quem tiver instalado uma versão antiga vai
ver números repetidos com outro conteúdo. Se isso incomodar, a saída é o
Brahm escolher outro número de partida antes da primeira versão pública
(F-030).

### D-062 e D-063: a marca do rolê adaptado (2026-12-24)

Decisão: O `bora` recusa um rolê numa distro em que ele não foi validado.
O rolê que a pessoa adaptou com uma IA é a exceção: ele ganha a marca de
adaptado e não validado, e só com ela roda ali. A D-062 é do Brahm e
substitui a D-041, que recusava só até o ajuste existir.

Por quê: Antes, a IA punha a distro na lista das validadas, e o rolê
ajustado passava por testado sem ninguém ter testado.

Consequências: O manifesto ganhou o campo `adaptado_para`, que só o `bora`
escreve. A D-063, assumida, fecha o que faltava dizer. O rolê marcado não
roda nem nas distros do original, porque mudou. O rolê criado com uma IA
ganha a mesma marca. O catálogo não aceita rolê marcado.

### D-064 e D-065: promover o rolê que funcionou (2026-12-24)

Decisão: Quem rodou um rolê adaptado e não teve problema pode promovê-lo a
compatível com a distro em que ele rodou, e fica marcado como responsável.
A D-064 é do Brahm.

Por quê: Quem testou numa máquina de verdade é quem pode dizer que
funciona, e quem recebe o arquivo sabe a quem perguntar.

Consequências: Entrou o item F-055, com o `bora promover`. A D-065,
assumida, diz como: com `sudo`, porque só o root lê o registro; com uma
aplicação completa do mesmo rolê e todos os passos conferindo; e com o
nome que a pessoa escolher, porque ele fica escrito no arquivo. O rolê
promovido cita só a distro em que rodou.

### D-066 a D-069: o MCP e os agentes locais (2026-12-30)

Decisão: O agente de IA local conversa com o `bora` de dois jeitos. Pelo
servidor MCP, quando a conversa começa no agente. E por uma chamada
direta, em que o `bora` roda o agente numa caixa de areia e lê a resposta.
A D-066 é do Brahm e amplia a D-006, que só falava do MCP.

Por quê: A D-010 pede os agentes numa caixa de areia, e o `bora` só
consegue garantir isso para o programa que ele mesmo abre. O Claude
Desktop não tem um comando que receba o prompt, e continua pelo MCP.

Consequências: Entraram as partes `mcp` e `agente`. As outras três são
assumidas. A D-067 limita o servidor: ele entrega prompts e guarda
respostas, e quem confirma é a pessoa, no terminal. A D-068 escolhe o
bubblewrap, que os agentes de código já usam no Linux e que não pede root.
No Ubuntu ele depende de um perfil do AppArmor, e a mensagem de erro
ensina a ligar. A D-069 deixa a configuração de cada agente com a pessoa:
o `bora` só mostra o comando.

A observar: As opções da linha de comando dos agentes mudam com
frequência, e cada mudança pode quebrar o `--agente`. A caixa não filtra a
rede, porque o agente precisa dela para falar com o modelo.

### D-058: os três modos do `bora inventario` (2026-12-22, confirmada em 2026-12-23)

Decisão: `bora inventario` mostra o inventário completo em texto,
`bora inventario --gravar ARQUIVO` grava em JSON, com `formato` 1 e modo
`0600`, e `bora inventario --resumo` mostra o resumo que vai para a IA. Os
pacotes vêm dos bancos presentes na máquina (`dpkg`, `rpm`, `pacman`),
sem Flatpak nem Snap. Uma parte que não pode ser lida vira aviso.

Por quê: A D-003 pede que o `bora` faça e registre o inventário, e não
dizia onde nem como. Gravar onde a pessoa pedir evita uma pasta escondida
que ninguém acha. O JSON já é o formato do registro das aplicações. Com
`sudo`, o arquivo fica com quem chamou, e a escrita passa pela
`arquivos`, que recusa link simbólico. Perguntar aos bancos presentes
mantém o `inventario` sem depender do `role`, como pede a arquitetura.
Flatpak e Snap ficam fora porque o MVP instala só dos repositórios
oficiais (D-050).

Consequência a observar: Um contêiner, ou uma máquina sem systemd ou sem
o comando `ip`, mostra o inventário com avisos, e não falha.

### D-059: o que o resumo leva para a IA (2026-12-22, confirmada em 2026-12-23)

Decisão: O resumo leva a distro, o hardware sem o modelo dos discos, as
sessões, o início, UEFI, o idioma, quantos pacotes tem cada banco, os
serviços ativos e com falha sem o que vem depois do `@`, e quantas
interfaces de cabo e sem fio existem. Deixa fora o nome da máquina, MAC,
IP, gateway, DNS, fuso horário, os nomes das interfaces e a lista dos
pacotes.

Por quê: A fronteira 8 da arquitetura manda deixar de fora senhas,
chaves, tokens e os identificadores da máquina. O nome de uma interface
sem fio pode conter o MAC (`wlx00c0ca...`), e a instância de um serviço
pode ser um uid (`user@1000.service`). O resumo é montado campo a campo,
e não copiado e limpo: um campo novo do inventário só entra nele quando
alguém o escreve ali.

Consequência a observar: Na P5, o prompt pode precisar de um dado que o
resumo não leva, como um pacote específico. Aí a decisão é acrescentar o
campo ao resumo, com o teste que confere que nada sensível entrou.

## O que mudou de direção, e o que custou

A D-023, assumida pelo agente, dizia que o MVP seria validado primeiro no
Ubuntu LTS e no Debian estável, com as outras distros em P9. O Brahm a
substituiu no mesmo dia pela D-032, com quatro distros. O custo foi
pequeno, porque nenhum rolê existia: duas linhas novas no inventário, a
P2 mais longa, e um formato de rolê que já nasce para três gerenciadores
de pacotes. A parte da D-023 sobre x86_64 continua valendo pela D-035.

O recomeço do projeto num repositório novo aconteceu antes deste diário, e
por isso não tem uma decisão anterior para substituir. O custo conhecido
está nas lições: os primeiros minutos de trabalho foram sobre a cópia
antiga do repositório e acabaram descartados, junto com uma pergunta ao
Brahm que não precisava ter sido feita (L-001).

## Em que pé o projeto está, e o que vem depois

Em 2026-12-02, a fase P0 está concluída: os 12 itens prontos, a auditoria
do repositório e a de segurança feitas, e nada no backlog para ela. Levou
um dia, como estimado. A próxima fase é a P1, o motor de rolês, que começa
pela especificação do formato e do esquema de um rolê (F-010, F-018) e
leva quatro linhas do backlog: a atualização do Project Kit (B-004) e
três pontos da auditoria de segurança (B-005, B-006, B-008). A B-009
ficou pronta em 2026-12-03, com a resposta do Brahm.

Em 2026-12-09, a fase P1 está concluída: os nove itens prontos, as duas
auditorias feitas e nada no backlog para ela. A próxima é a P2, o MVP
"Pronto para estudar", que leva B-011 e B-012. A B-010 fechou no #7 com
a decisão D-044 do Brahm.

## Como manter este diário

Este diário é um dos registros atualizados ao longo do projeto, junto com
o inventário, o backlog, o painel e o HISTORY.md.

1. A linha do tempo e o [HISTORY.md](../HISTORY.md) saem das mensagens
   dos pull requests que entram na `main` com squash: o título e a
   descrição, que dizem o que mudou, as decisões e o que ficou por fazer
   e para onde foi. Depois do merge, `python3 scripts/records.py` escreve
   as entradas entre as marcas. Para corrigir uma entrada, corrija o pull
   request; as linhas entre as marcas não são editadas à mão.
2. Quando o Brahm toma uma decisão, ou uma é substituída, registre
   primeiro em [decisions.md](decisions.md) e depois aqui, com o motivo,
   nas palavras dele onde existirem, e as consequências. Nunca reescreva
   uma entrada antiga para caber numa decisão nova: acrescente a nova e
   diga o que ela substituiu.
3. Quando uma consequência só aparece depois (uma estimativa que errou,
   uma decisão que custou retrabalho), acrescente na decisão a que ela
   pertence e em "O que mudou de direção".
4. Mantenha os números com data.

