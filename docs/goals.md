# Objetivos do Linux para todos os rolês

*Definidos em 2026-12-02, a partir do briefing do Brahm. Cada regra aponta
para a sua linha em [decisions.md](decisions.md).*

O Linux para todos os rolês é um catálogo de rolês e o `bora`, a ferramenta
de terminal que usa esse catálogo. Um rolê é um roteiro reversível: sabe
aplicar, conferir e desfazer o que muda no computador. O `bora` é escrito
em Rust, olha a máquina, baixa o rolê pedido, ajusta o rolê com a ajuda de
uma IA quando ele ainda não foi validado para aquela máquina, e só então
aplica.

## O alvo

O projeto está pronto quando uma pessoa com um computador, um servidor ou
um notebook com Linux consegue, só com o `bora` e o site:

1. ver o inventário completo da própria máquina;
2. listar os rolês do repositório oficial e ler a descrição de cada um;
3. baixar um rolê e, se ele ainda não foi validado para a máquina dela,
   ajustá-lo com a ajuda de uma IA, pelo MCP do `bora` ou copiando e
   colando num chat;
4. aplicar, conferir e desfazer o rolê;
5. criar um rolê novo com o `bora`, a partir do esquema que define um
   rolê;
6. entender, pelo site, o que cada rolê faz, como faz e por quê, a ponto
   de conseguir fazer sozinha.

O [inventário](inventory/README.md) transforma essa lista em linhas, e o
[roteiro](roadmap.md) põe as linhas em fases. A primeira entrega útil, o
MVP, é o rolê "Pronto para estudar" funcionando de ponta a ponta (D-001)
em quatro distros (D-032).

## As regras do alvo

1. **No escopo:** o `bora` (D-001), os rolês com as três operações
   (D-002) e o esquema que os define (D-031), o inventário da máquina
   (D-003), o catálogo baixado do repositório oficial (D-004), o ajuste
   do rolê com IA (D-005) pelos dois caminhos, MCP e manual (D-006), a
   instalação por script e a autoatualização do `bora` (D-033), e o site
   com o painel em `/painel/` (D-007, D-008, D-009), com animações e
   tema claro e escuro (D-034).
2. **Fora do escopo, mas registrado:** uma interface gráfica. O `bora` é
   um comando de terminal com menus simples até o Brahm decidir que existe
   um caso de uso para uma janela (D-013). A linha fica no inventário com
   o motivo, e a arquitetura não pode impedir essa volta.
3. **Não se aplica:** sistemas que não são Linux.
4. **Segurança desde o início** (D-010): o root não escreve na pasta
   pessoal sem checar links simbólicos, agentes de IA rodam numa caixa de
   areia, as actions são fixadas por SHA e as versões saem com atestação
   de origem.
5. **O briefing mudou?** Vira uma revisão do inventário, e não uma troca
   de alvo no meio de uma fase.

## As regras permanentes do Brahm

Valem para toda tarefa, de gente e de agente:

- As versões ficam em 0.x até o Brahm decidir que chegou a 1.0.0. Ninguém
  sugere a 1.0.0 (D-012).
- Nada de interface gráfica até o Brahm decidir que há um caso de uso
  (D-013).
- O README traz só o projeto, o status, como compilar e como contribuir.
  Comparações e recomendações ficam no site (D-014).
- Todo código vem comentado o bastante para um contribuidor novo entender
  (D-015).
- O diagrama de arquitetura fica num documento próprio,
  [architecture.md](architecture.md), linkado no README e atualizado a
  cada evolução (D-016).
- O Project Kit guarda as decisões, o roteiro, o inventário e o diário
  desde o primeiro commit (D-017).
- O CI valida o YAML de todos os workflows, e a `main` só recebe mudanças
  pelo CI (D-018).
- Tudo é escrito em português do Brasil (D-019).
- Toda tarefa termina com uma revisão de código em busca de bugs. As
  conferências de segurança e os testes continuam como estão (D-030).

## Verificação

Contra o que o trabalho é conferido, e onde: veja
[verification.md](verification.md).

## Tecnologia e distribuição

- O `bora` é escrito em Rust e roda em Linux. As convenções do código
  estão em [engineering.md](engineering.md#the-technology-of-this-project).
- Os rolês ficam no repositório oficial, que é este (D-026), e o `bora`
  os baixa de lá.
- O `bora` é instalado por um script baixado com o curl, e tem um
  parâmetro que verifica se existe versão nova e o atualiza (D-033). Os
  dois conferem a soma de verificação e a atestação de origem antes de
  instalar (D-036).
- O site é estático, mora em `site/` e é publicado no GitHub Pages pelo
  GitHub Actions (D-007, D-022).
- A licença de tudo é a 0BSD (D-011).

## Documentação e código

O projeto é documentado para quem chega de fora, gente ou agente:
arquitetura, decisões, roteiro e diagramas. Todo arquivo de código é
comentado para que uma pessoa ou um agente entenda como ele funciona lendo
só aquele arquivo ([CONTRIBUTING.md](../CONTRIBUTING.md#comentários)).

## O que não é feito

O que uma leva de tarefas deixa por fazer fica registrado, com o motivo,
no [backlog](backlog/README.md), e o backlog de uma fase é resolvido no
fim dela.
