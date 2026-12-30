# Registro de decisões

Uma linha por decisão, da mais nova para a mais antiga. Uma decisão nunca é
apagada: quando outra a substitui, o status dela vira "Replaced by D-nnn" e
ela desce para a segunda tabela. Quem decide é o Brahm, o dono do projeto;
a data é o dia em que a decisão foi tomada. O motivo e as consequências de
cada uma estão no
[diário do projeto](project-log.md#decisões-com-os-motivos-e-as-consequências).

Agentes e contribuidores não tomam as decisões do dono: o objetivo, o
escopo e tudo o que bate de frente com uma linha desta página. Quando uma
tarefa conflita com uma decisão em vigor, eles param e perguntam ao Brahm.
O que o Brahm deixou em aberto e o trabalho precisa, o agente resolve para
o trabalho andar e registra aqui, com o status "Current (assumed, not
contested)", até o Brahm confirmar ou trocar. A regra 3 do
[AGENTS.md](../AGENTS.md) traça essa linha.

A coluna de status usa as palavras do Project Kit, em inglês, porque os
scripts de conferência e o painel as leem: `Current` (em vigor), `Current
(assumed, not contested)` (assumida pelo agente, esperando o Brahm) e
`Replaced by D-nnn` (substituída).

## Em vigor

<!-- decisions: current -->
| Id | Data | Decisão | Status |
| --- | --- | --- | --- |
| D-069 | 2026-12-30 | O `bora` não mexe na configuração dos agentes: `bora mcp --configurar NOME` mostra o comando ou o trecho que liga cada um. O nome `chatgpt` usa o Codex, que divide a configuração com o aplicativo do ChatGPT. O Claude Desktop só funciona pelo MCP, porque não tem um comando que receba o prompt. | Current (assumed, not contested) |
| D-068 | 2026-12-30 | A caixa de areia é o bubblewrap. O agente vê os programas do sistema, uma pasta pessoal temporária só com o login e a configuração dele, e a rede, que ele precisa para falar com o modelo. As ferramentas dele ficam desligadas. Sem o bubblewrap, o `bora` recusa e diz como instalar, e nunca roda o agente solto. Como root, recusa também. | Current (assumed, not contested) |
| D-067 | 2026-12-30 | O servidor MCP só entrega prompts e recebe respostas. Uma resposta válida fica guardada em `~/.local/state/bora/respostas`, e a pessoa roda no terminal o `bora ajustar` ou o `bora criar` que a ferramenta indica, vê a mudança e confirma. O MCP não grava o rolê na pasta da pessoa nem aplica, e só abre um arquivo chamado `role.toml`. | Current (assumed, not contested) |
| D-066 | 2026-12-30 | O agente de IA local conversa com o `bora` de dois jeitos. Pelo servidor MCP (`bora mcp`), quando a conversa começa no agente. E por uma chamada direta, `bora ajustar ROLÊ --agente NOME` e `bora criar PEDIDO --agente NOME`, em que o `bora` roda o agente numa caixa de areia e lê a resposta dele. Amplia a D-006. | Current |
| D-065 | 2026-12-24 | O comando é bora promover, com sudo. Ele exige no registro uma aplicação completa e não desfeita do mesmo rolê, e que todos os passos confiram. O rolê promovido cita só a distro em que rodou, e o nome do responsável é o da conta ou o que a pessoa escrever. | Current (assumed, not contested) |
| D-064 | 2026-12-24 | Quem rodou um rolê adaptado e não teve problema pode promovê-lo a compatível com a distro em que ele rodou, e fica marcado como responsável pelo rolê. | Current |
| D-063 | 2026-12-24 | A marca de não validado é o campo adaptado_para, que só o bora escreve. Um rolê marcado só roda nas distros da marca, nem nas do original, porque mudou. Um rolê criado com uma IA ganha a mesma marca, e o catálogo não aceita rolê marcado. | Current (assumed, not contested) |
| D-062 | 2026-12-24 | O bora recusa um rolê numa distro em que ele não foi validado. A exceção é o rolê que a pessoa adaptou com uma IA: ele ganha a marca de adaptado e não validado, e só com ela roda ali. | Current |
| D-061 | 2026-12-23 | O rolê ajustado ou criado é gravado em `./<id>/role.toml`, depois da diferença (ou do rolê inteiro, quando é novo) mostrada e confirmada. O `bora` não escreve por cima de uma pasta que já existe. Para aplicar, a pessoa roda `sudo bora aplicar ./<id>`, que mostra o plano e pede outra confirmação. | Current |
| D-060 | 2026-12-23 | O ajuste com IA tem dois comandos: `bora ajustar ROLÊ` e `bora criar PEDIDO` mostram o prompt na saída, e `--resposta ARQUIVO` lê o que a IA respondeu. A resposta é o rolê inteiro em TOML, e não um remendo. Nenhum dos dois comandos aplica nada, e a confirmação não tem `--sim`. | Current |
| D-059 | 2026-12-22 | O resumo do inventário para a IA leva só o que ajuda a ajustar um rolê (distro, hardware sem modelo de disco, sessões, início, UEFI, idioma, contagem de pacotes, serviços ativos e com falha sem o que vem depois do @, e a contagem de interfaces). Ficam fora o nome da máquina, MAC, IP, gateway, DNS, fuso horário, nomes das interfaces e a lista de pacotes. | Current |
| D-058 | 2026-12-22 | O inventário completo tem três modos: `bora inventario` mostra tudo em texto, `bora inventario --gravar ARQUIVO` grava em JSON com `formato` 1 e modo 0600 (com sudo, o dono é quem chamou), e `bora inventario --resumo` mostra o resumo que vai para a IA. Os pacotes vêm dos bancos presentes na máquina (dpkg, rpm, pacman), sem Flatpak nem Snap. Uma parte que não pode ser lida vira aviso, e o resto sai. | Current |
| D-057 | 2026-12-12 | O projeto passa ao Project Kit 2.0 no perfil `guided` (`docs/kit.toml`), o mais perto do jeito de trabalhar da 1.x: os passos de `docs/guided.md` em toda tarefa. O `HISTORY.md` e a linha do tempo do diário passam a sair dos títulos e das descrições dos pull requests (`scripts/records.py`), com os títulos de seção que o kit escreve em inglês (D-021); o que veio até o #20 fica como foi escrito. | Current |
| D-056 | 2026-12-12 | A revisão automática do CI não instala o `ocr` pelo npm: os arquivos são escolhidos pelo git. Fecha a B-003. | Current |
| D-055 | 2026-12-12 | O script de instalação fica em `install/instalar.sh`, e não na raiz. O resto da D-052 continua: o workflow que publica as versões (`versao.yml`) nasce na P2, para a versão de teste, e a C-020 é conferida com a versão publicada na P3. | Current |
| D-054 | 2026-12-12 | No GNOME do Ubuntu 24.04, o Pronto para estudar instala o VLC no lugar do Celluloid, que cai às vezes ao abrir numa sessão sem placa de vídeo (B-015). | Current |
| D-053 | 2026-12-12 | No Arch, o `bora` não sincroniza a base do pacman nem atualiza o sistema. Se a instalação falha, o erro pede para a pessoa rodar `sudo pacman -Syu` e o `bora` de novo. | Current |
| D-051 | 2026-12-11 | O `bora` instala os pacotes de um rolê sem os recomendados: `--no-install-recommends` no apt e `install_weak_deps=False` no dnf. | Current |
| D-050 | 2026-12-10 | O Pronto para estudar supõe um ambiente gráfico já instalado e instala só dos repositórios oficiais, sem Flatpak no MVP. Uma função que não está nos repositórios das quatro distros fica inteira fora do MVP. A única configuração é o PDF abrir no leitor instalado. Requisito: 4 GB de memória. | Current |
| D-049 | 2026-12-10 | Um passo do rolê pode ter `quando`, com os desktops (`gnome`, `plasma`, `outro`) e as distros em que vale. O `bora` acha o desktop pelas sessões instaladas, pergunta se a pessoa prefere aplicativos feitos para ele e tira do rolê os passos que não valem antes da revisão. | Current |
| D-048 | 2026-12-10 | A versão de teste do `bora` é uma pré-versão `v0.1.0-teste.N`, criada quando o Brahm empurra a tag. O agente pede esse passo na hora certa. | Current |
| D-047 | 2026-12-10 | O binário do `bora` sai estático (musl, x86_64). A atestação de origem é a do GitHub (`attest-build-provenance`), e o script de instalação e o `bora atualizar` a conferem com o `cosign` numa versão fixa, conferido por sha256 e baixado só para isso. | Current |
| D-046 | 2026-12-10 | A lista de rolês fica no repositório, em `roles/lista.toml`, com a soma sha256 de cada rolê conferida pelo CI, e o `bora` baixa a lista e os rolês do `raw.githubusercontent.com` da `main`. | Current |
| D-045 | 2026-12-10 | O `bora` baixa pela rede chamando o `curl` do sistema, só por HTTPS e com limite de tamanho e de tempo, sem biblioteca de rede e TLS em Rust. Se o `curl` faltar, o `bora` o instala pelo gerenciador da distro e segue com o comando. | Current |
| D-044 | 2026-12-09 | No desfazer, um pacote do qual outro passou a depender fica instalado, com um aviso, e a pendência fica gravada no registro da aplicação; o desfazer termina em vez de travar. Limpar os pacotes órfãos em lote, a pedido da pessoa, fica para depois (B-013). | Current |
| D-043 | 2026-12-09 | Até existir o script de instalação (P2), o manual ensina a instalar o `bora` compilando o código: as ferramentas da distro, o Rust pelo rustup e o binário em `/usr/local/bin`. O manual sai antes da P2, a pedido do Brahm, e diz que só o Ubuntu 24.04 foi testado numa máquina de verdade. | Current |
| D-042 | 2026-12-09 | O `bora` recusa link simbólico em toda leitura e escrita que faz em nome de um rolê, e não só na pasta pessoal. O registro das aplicações fica em `/var/lib/bora`, só para o root, e o desfazer deixa como está um arquivo que mudou depois do rolê. | Current |
| D-040 | 2026-12-09 | Um rolê é feito de passos de três tipos, pacotes, arquivo e comando, e cada tipo sabe aplicar, conferir e desfazer. Um comando é uma lista com o programa e os argumentos, e nunca passa por um shell. | Current |
| D-039 | 2026-12-09 | O manifesto do rolê é um arquivo TOML, e o esquema é JSON Schema gerado dos tipos em Rust que leem o manifesto. O `bora` ganha as primeiras dependências: serde, toml, schemars, serde_json e rustix. | Current |
| D-038 | 2026-12-02 | A autoatualização é uma parte nova do `bora`, `atualizacao`, que baixa pela parte `catalogo` e escreve pela parte `arquivos`. A rede continua com uma parte só (fronteira 5 da arquitetura). | Current |
| D-037 | 2026-12-02 | P1 entrega o esquema do rolê. Criar um rolê novo com o `bora` entra em P5, junto com o ajuste, porque os dois usam o esquema e a mesma validação. | Current |
| D-036 | 2026-12-02 | O script de instalação e a autoatualização só instalam o binário depois de conferir a soma de verificação e a atestação de origem da versão. São construídos e testados em P2, com uma versão de teste, e conferidos com a versão publicada em P3. | Current |
| D-035 | 2026-12-02 | O MVP continua valendo para computadores x86_64, como a D-023 dizia. | Current |
| D-034 | 2026-12-02 | O site completo, em P8, tem animações e tema claro e escuro automático, com um ícone SVG no menu que troca o tema, e lembra a escolha da pessoa. | Current |
| D-033 | 2026-12-02 | O `bora` é instalado por um script baixado com o curl, e tem um parâmetro que verifica se existe versão nova e se atualiza sozinho. Os dois entram em P2. | Current |
| D-032 | 2026-12-02 | O MVP "Pronto para estudar" é validado em quatro distros: o Ubuntu LTS mais novo, o Debian estável, o Fedora mais novo e o Arch Linux. | Current |
| D-031 | 2026-12-02 | A fase P1 define o esquema de um rolê, para que os rolês sejam criados e adaptados pelo próprio `bora`. | Current |
| D-030 | 2026-12-02 | Toda tarefa termina com uma revisão de código em busca de bugs, no que a tarefa mudou. As conferências de segurança e os testes continuam como estão. | Current |
| D-029 | 2026-12-02 | O painel mostra quanto os tokens de cada sessão do agente custariam a preço de API (`show_cost = true` em `docs/dashboard/config.toml`). | Current |
| D-028 | 2026-12-02 | O `bora` recomeça na versão 0.1.0 neste repositório novo. As tags `v0.1.0` a `v0.6.0` do repositório antigo não vêm para cá. | Current |
| D-027 | 2026-12-02 | A marca do projeto fica na pasta `marca/` deste repositório, copiada sem mudanças da pasta local do projeto. O site usa cópias das imagens, feitas na montagem. | Current |
| D-026 | 2026-12-02 | O repositório oficial dos rolês é este mesmo repositório: os rolês ficam numa pasta própria, e o `bora` baixa de lá a lista e cada rolê. | Current |
| D-025 | 2026-12-02 | A resposta de um modelo de IA é dado não confiável. O `bora` valida a resposta contra o formato pedido e nunca executa um rolê ajustado sem antes mostrar a diferença para o rolê original e receber a confirmação da pessoa. | Current |
| D-024 | 2026-12-02 | O roteiro tem duas fases `Security audit`: uma antes da primeira versão pública do `bora` e outra antes de liberar numa versão o ajuste com IA e o MCP. | Current |
| D-022 | 2026-12-02 | O site mora na pasta `site/` e a documentação do projeto em `docs/`. Um único workflow monta o site, gera o painel em `/painel/` e publica tudo; o `dashboard.yml` do kit sai. | Current |
| D-021 | 2026-12-02 | As páginas, as skills e os scripts que vêm do Project Kit ficam em inglês, como o kit os entrega. Tudo o que é do projeto é escrito em português do Brasil. | Current |
| D-020 | 2026-12-02 | A `main` nasce com o primeiro commit do Project Kit. Todo o resto chega por pull request. | Current |
| D-019 | 2026-12-02 | Tudo é escrito em português do Brasil. | Current |
| D-018 | 2026-12-02 | O CI valida o YAML de todos os workflows, e a `main` só recebe mudanças pelo CI. | Current |
| D-017 | 2026-12-02 | O Project Kit é usado desde o primeiro commit para as decisões, o roteiro, o inventário e o diário. | Current |
| D-016 | 2026-12-02 | O diagrama de arquitetura fica num documento próprio, linkado no README, e é atualizado a cada evolução do projeto. | Current |
| D-015 | 2026-12-02 | Todo código vem comentado o bastante para um contribuidor novo entender. | Current |
| D-014 | 2026-12-02 | O README traz só o projeto, o status, como compilar e como contribuir. Comparações e recomendações ficam no site. | Current |
| D-013 | 2026-12-02 | Nada de interface gráfica até o Brahm decidir que existe um caso de uso para ela. O `bora` é um comando de terminal com uma TUI simples e intuitiva. | Current |
| D-012 | 2026-12-02 | As versões ficam em 0.x até o Brahm decidir que o projeto chegou à 1.0.0. Ninguém sugere a 1.0.0. | Current |
| D-011 | 2026-12-02 | A licença do projeto é a 0BSD (BSD Zero Clause License). | Current |
| D-010 | 2026-12-02 | Segurança desde o início: o root não escreve na pasta pessoal sem checar links simbólicos, agentes de IA rodam numa caixa de areia, as actions são fixadas por SHA e as versões saem com atestação de origem. | Current |
| D-009 | 2026-12-02 | O site segue as instruções da marca do projeto, que ficam na pasta local do projeto na máquina defiant. | Current |
| D-008 | 2026-12-02 | O site é escrito com linguagem clara, objetiva e didática, sempre com bom humor. Cada rolê é explicado (o que faz, como faz e por que foi planejado assim) para a pessoa aprender a fazer sozinha, sem o `bora`. | Current |
| D-007 | 2026-12-02 | O site fica no GitHub Pages, construído e mantido pelo GitHub Actions. Ele apresenta o projeto e o `bora`, traz o catálogo de rolês, uma página que ajuda a escolher e instalar a distro, a documentação com o manual de uso, as instruções para colaborar e o painel do projeto em `/painel/`. | Current |
| D-006 | 2026-12-02 | O prompt de ajuste chega à IA por dois caminhos. No automático, um servidor MCP do próprio `bora` conversa com o agente local (Claude Code, Claude Desktop, ChatGPT, OpenCode, Pi, Hermes Agent e outros). No manual, a pessoa copia o prompt para um chat de IA e salva a resposta num arquivo, que o `bora` lê. | Current |
| D-005 | 2026-12-02 | Quando o rolê não foi criado ou validado para a configuração da máquina ou da distro, o `bora` usa o inventário para gerar um prompt com o contexto, o rolê e o formato da resposta. A resposta do modelo ajusta o rolê localmente, antes da execução. | Current |
| D-004 | 2026-12-02 | O `bora` baixa a lista de rolês do repositório oficial, lista os rolês disponíveis, mostra a descrição resumida ou completa de cada um e baixa o rolê que a pessoa pedir. | Current |
| D-003 | 2026-12-02 | O `bora` faz e registra o inventário completo do computador: especificações técnicas, distro e configuração, pacotes instalados, serviços instalados e configuração de rede. | Current |
| D-002 | 2026-12-02 | Um rolê é uma receita ou roteiro reversível, com três operações: aplicar, conferir e desfazer. Ele configura o sistema e instala aplicativos e serviços. | Current |
| D-001 | 2026-12-02 | O alvo é o Linux para todos os rolês: o `bora`, uma ferramenta de linha de comando em Rust que aplica, ou ajusta e aplica, rolês em computadores, servidores e notebooks com Linux, deixando a máquina pronta para estudar, trabalhar, programar, jogar, rodar um serviço ou montar um homelab. O primeiro rolê, "Pronto para estudar", é o MVP. | Current |

## Substituídas

<!-- decisions: replaced -->
| Id | Data | Decisão | Status |
| --- | --- | --- | --- |
| D-052 | 2026-12-12 | O workflow que publica as versões (`versao.yml`) nasce na P2, junto do script de instalação, para a versão de teste da D-036 e da D-048; a C-020 fica parcial e é conferida com a versão publicada na P3. O script fica na raiz, como `instalar.sh`. | Replaced by D-055 |
| D-023 | 2026-12-02 | O MVP é validado primeiro no Ubuntu LTS e no Debian estável, em computadores x86_64. As outras distros entram depois, na fase de mais rolês. | Replaced by D-032 |
| D-041 | 2026-12-09 | Até o ajuste com IA existir (P5), o `bora` recusa aplicar um rolê numa distro em que ele não foi validado. | Replaced by D-062 |
