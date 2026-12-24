# Histórico do Linux para todos os rolês

Um registro curto do que vem sendo feito no projeto, do mais novo para o
mais antigo, para quem visita o repositório. Cada linha é uma mudança. Os
motivos e os detalhes estão no [diário do projeto](docs/project-log.md),
nas [decisões](docs/decisions.md) e nos pull requests, e o estado atual
está no [painel](docs/dashboard/README.md).

Depois do #20, as linhas saem dos pull requests: o título de cada um que
entra na `main` com squash vira uma linha, e o `scripts/records.py` as
escreve entre as marcas abaixo, agrupadas pelas tags das versões. As
linhas mais abaixo foram escritas à mão, com o prefixo `Added:`,
`Changed:`, `Fixed:` ou `Removed:` que o Project Kit definia.

<!-- records: begin, after 3ce3078 -->
<!-- Built by scripts/records.py from the commits of main: edit the pull request, not these lines. -->

## Mudanças desde a última versão

* Testa e cobra os critérios do inventário (B-024) (#29)
* Confirma as decisões D-057, D-058 e D-059 (#27)
* Fecha a P4, o inventário completo, com as auditorias da fase (#26)
* Constrói o inventário completo do bora, com o arquivo e o resumo para a IA (#25)
* Atualiza o Project Kit para a 2.0.10 (#24)
* Atualiza o Project Kit para a 2.0.9 (#23)
* Corrige três conferências do kit para o projeto e guarda os ajustes do kit fora do docs/kit.md (#22)
* Atualiza o Project Kit para a 2.0.1 (#21)

<!-- records: end -->

## Mudanças desde 0.1.0

* Changed: O README, o site e o manual passam a instalar a 0.1.0, sem a
  versão de teste. (#20)
* Changed: O teste do instalador como root usa a versão publicada v0.1.0,
  e não mais a de teste, que pode sumir. (#20)
* Added: A auditoria do repositório no fechamento da P3, sem achado
  crítico ou alto. (#20)

## Mudanças na 0.1.0 (2026-12-12)

* Fixed: Os comandos de conferir de um rolê rodam numa sessão nova, sem o
  terminal do bora root, onde podiam digitar (`S-013`). (#19)
* Fixed: A revisão automática falha num pull request para outra branch que
  não a main, para não passar verde e depois ser trocado para a main
  (`S-012`). (#19)
* Added: Uma regra do GitHub deixa só o dono criar, mudar ou apagar uma
  tag `v*`, que publica uma versão (`S-014`). (#19)
* Added: A auditoria de segurança padrão da P3, sem achado confirmado e
  com três pistas. (#19)
* Added: Testes do catálogo pelo binário, com um `curl` falso, e do
  instalador como root no CI, nos caminhos em que ele deve recusar. (#18)
* Changed: A revisão automática lê as regras da branch base, roda o
  Python isolado e não instala mais o `ocr` pelo npm (D-056). (#18)
* Added: Testes para a recusa de arquitetura do `atualizar`, para o sudo
  pedido antes da pergunta do desktop e para o aviso do `conferir`. (#18)
* Changed: O kit de agentes foi atualizado para a versão 1.28.3: entram o
  `kit.py`, a conferência de evidências e o hook de parada; a revisão
  local continua em toda tarefa (D-030). (#18)
* Changed: O script de instalação foi para `install/instalar.sh`, e o
  endereço do `curl` mudou junto. (#17)
* Fixed: O `bora atualizar` funciona numa conexão lenta: o download só
  para quando fica parado. (#17)
* Fixed: O `curl` que o `bora` instala no Debian e no Ubuntu vem com os
  certificados. (#17)
* Changed: O `bora atualizar` recusa uma máquina que não é x86_64, e o
  aplicar pede o sudo antes de perguntar o desktop. (#17)
* Changed: A fase P2 terminou, com as auditorias do repositório e de
  segurança. (#17)
* Changed: No GNOME do Ubuntu 24.04, o Pronto para estudar instala o
  VLC no lugar do Celluloid. (#16)
* Added: O site ganhou o catálogo de rolês e a página do Pronto para
  estudar, com o que ele faz, como, por quê e como fazer na mão. (#15)
* Changed: O manual ensina a instalar pelo script e a atualizar com o
  `bora atualizar`. (#15)
* Added: `bora atualizar --verificar` diz se existe versão nova, e
  `sudo bora atualizar` troca o `bora` por ela depois de conferir a soma e
  a atestação de origem. (#14)
* Changed: No Arch, quando a instalação falha, o `bora` pede para
  atualizar o sistema com `sudo pacman -Syu`. (#13)
* Added: O script `instalar.sh` instala o `bora` com uma linha do `curl`,
  depois de conferir a soma e a atestação de origem do binário. (#13)
* Added: Um workflow publica cada versão do `bora` com o binário estático,
  a soma e a atestação de origem. (#13)
* Changed: O `bora` instala os pacotes de um rolê sem os recomendados
  pela distro. (#12)
* Added: Um workflow sobe uma máquina virtual de cada distro com o desktop
  de verdade, aplica o Pronto para estudar e abre cada aplicativo. (#12)
* Changed: O `bora conferir` usa o desktop escolhido no `aplicar`, em vez
  de perguntar de novo. (#11)
* Added: O CI aplica, confere e desfaz o Pronto para estudar inteiro nas
  cinco distros, com um perfil de desktop em cada uma. (#11)
* Added: O rolê Pronto para estudar, com aplicativos para o GNOME, para o
  Plasma ou os mais populares, só dos repositórios oficiais. O CI confere
  que cada pacote existe nas cinco distros. (#10)
* Added: Um passo do rolê pode valer só num desktop ou numa distro. O
  `bora` acha o GNOME ou o Plasma e pergunta se a pessoa prefere os
  aplicativos feitos para ele. (#10)
* Added: O catálogo oficial de rolês, na pasta `roles/`. O `bora lista`
  mostra os rolês, o `bora ver` mostra um deles e se serve na máquina, e
  `aplicar`, `conferir` e `menu` aceitam o id de um rolê do catálogo. Cada
  rolê só é usado depois de a soma SHA-256 conferir. (#10)
* Added: Sem o `curl`, o `bora` rodando com sudo o instala antes de
  baixar o catálogo. (#10)
* Fixed: Os testes do motor falhavam às vezes, quando um teste que aplica
  e desfaz rodava junto com um que cria processos. (#10)
* Added: A cada pull request, o CI aplica, confere e desfaz de verdade um
  rolê de teste num contêiner do Ubuntu 24.04 e 26.04, do Debian 13, do
  Fedora 45 e do Arch. (#9)
* Fixed: O `bora` confere que cada pacote existe com o nome exato antes
  de instalar e que ficou instalado depois. Um nome com `.` não vira mais
  expressão regular no `apt-get`. (#9)
* Fixed: O `bora` não troca um arquivo com setuid, setgid ou sticky, e o
  desfazer repetido fala sempre do mesmo número de passo. (#9)
* Fixed: Um teste do motor falhava às vezes, quando rodava junto com um
  teste que cria processos. (#8)
* Fixed: Num shell de root sem sudo, o `bora conferir` rodava os
  comandos do rolê como root, sem revisão. Agora eles rodam como
  `nobody`. (#7)
* Fixed: O desfazer não trava mais quando o arquivo do rolê virou link,
  link físico, pasta ou arquivo grande: ele fica como está, com aviso. (#7)
* Fixed: A dica de rodar `sudo bora desfazer` só aparece quando a
  aplicação deste rolê parou no meio. (#7)
* Changed: O `apt-get update` roda uma vez por aplicação, e o `conferir`
  com sudo usa o `HOME` de quem chamou. (#7)
* Changed: No desfazer, um pacote do qual outro passou a depender fica
  instalado, com aviso, e a pendência fica no registro (D-044). (#7)
* Added: As auditorias do fechamento da fase P1, a do repositório e a de
  segurança. (#7)
* Added: O site ganhou o manual do `bora`: instalar no Ubuntu, no Debian,
  no Fedora e no Arch, escrever um rolê e aplicar, conferir e desfazer.
  A página inicial e o README contam o que a P1 entregou. (#6)
* Changed: O Project Kit foi da versão 1.17.1 para a 1.23.2: painel
  novo, registro do escopo, revisão cruzada opcional, mapa do código e
  ganchos para Pi e OpenCode. (#5)
* Fixed: O painel escapa todo texto lido do repositório, com um teste
  que gera a página com um item hostil. (#5)
* Changed: O agente só roda sem perguntar as formas de `dashboard.py`,
  `review.py` e `security.py` que não escolhem onde gravar. (#5)
* Changed: `scripts/configurar-github.sh` põe as conferências exigidas
  numa regra própria da `main`, sem exceção, cada uma presa ao GitHub
  Actions. (#5)
* Added: O motor de rolês. O `bora` lê um rolê de uma pasta, confere se
  a máquina serve, mostra o que vai mudar, aplica com um registro do que
  fez, confere cada passo e desfaz a aplicação mais recente. Toda escrita
  recusa link simbólico. Comandos novos: `menu`, `aplicar`, `conferir`,
  `desfazer` e `esquema`. (#4)
* Changed: O inventário mostra a arquitetura da máquina, e não a do
  binário, e o disco livre. (#4)
* Added: A primeira auditoria de segurança, no fechamento da fase P0:
  nenhuma vulnerabilidade confirmada e nove pontos a conferir, cada um
  com a sua linha no backlog. (#2)
* Changed: O roteiro, a pedido do Brahm: o esquema do rolê entra na fase
  do motor, o primeiro rolê é validado no Ubuntu, no Debian, no Fedora e
  no Arch, o `bora` ganha um script de instalação e a autoatualização, e
  o site completo vai ter animações e troca de tema. A estimativa foi de
  41 para 49 dias. (#2)
* Changed: Toda tarefa passa a terminar com uma revisão de código em
  busca de bugs, e não só o pull request. (#2)
* Fixed: Os dois atalhos deliberados do código não apareciam no registro
  dos atalhos nem no painel. Agora aparecem, e um teste avisa quando um
  atalho novo ficar de fora. (#2)
* Changed: O site e o painel estão no ar, em
  https://brahm.github.io/linux-para-todos-os-roles/, e a `main` passou a
  receber mudanças só por pull request, com as cinco conferências do CI
  passando. (#2)
* Fixed: O `bora inventario` deixa a barra invertida no nome da distro
  quando ela vem antes de uma letra comum, como o shell faz. (#3)
* Fixed: A montagem do site confere também as âncoras dos links para
  outras páginas. (#3)
* Fixed: Na `main`, um merge novo não cancela mais as conferências do
  anterior, e a conferência dos registros só pula pull requests abertos
  por robôs. (#3)
* Added: O plano do projeto: os objetivos, 29 decisões, o inventário com
  63 itens em quatro trilhas, o roteiro em dez fases e o documento de
  arquitetura com o diagrama. (#1)
* Added: O esqueleto do `bora` 0.1.0 em Rust, com os comandos `ajuda`,
  `versao` e `inventario`. O inventário mostra a distro, a arquitetura, o
  kernel e a memória da máquina. (#1)
* Added: O site mínimo, com a marca do projeto, e um workflow que o
  publica no GitHub Pages junto com o painel, em `/painel/`. (#1)
* Added: A marca do projeto na pasta `marca/`: logotipos, ícones, as
  regras de uso e as ferramentas que os geram. (#1)
* Added: No CI, as conferências do `bora` (formatação, clippy, testes e
  documentação), a validação do YAML de todos os workflows, a exigência de
  actions fixadas por SHA e a montagem do site. (#1)
* Changed: As actions dos workflows passaram a ser fixadas pelo SHA do
  commit, e a `actions/checkout` foi para a 7.0.1, que sabe baixar um
  repositório SHA-256. (#1)
* Changed: O painel passou a mostrar quanto os tokens de cada sessão do
  agente custariam a preço de API. (#1)
* Removed: O workflow `dashboard.yml` do Project Kit. O workflow do site
  publica o painel no lugar dele. (#1)
* Added: As regras do projeto, o esqueleto da documentação, o registro do
  backlog e o painel de progresso, a partir do Project Kit 1.17.1.
