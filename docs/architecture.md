# Arquitetura

Como o Linux para todos os rolês é construído, para quem vai mexer nele.
Esta página é o documento próprio do diagrama de arquitetura (D-016): ela
é atualizada na mesma mudança que cria, divide ou junta uma parte.

Estado em 2026-12-30: o `bora` tem onze partes, todas construídas: `cli`,
`menus`, `inventario`, `role`, `catalogo`, `executor`, `arquivos`,
`atualizacao`, `ajuste`, `mcp` e `agente`.

## O diagrama

Todas as caixas existem hoje.

```mermaid
flowchart TB
    pessoa(["Pessoa no terminal"])
    agenteia(["Agente de IA local, aberto pela pessoa"])
    isolado(["Agente de IA na caixa de areia"])
    chat(["Chat de IA, copiar e colar"])
    oficial[("Repositório oficial de rolês")]
    versoes[("Versões publicadas do bora")]
    instalador["Script de instalação, baixado com o curl"]
    maquina[("O sistema: pacotes, serviços e arquivos")]

    subgraph bora["bora, o binário em Rust"]
        cli["cli: argumentos, saída e código de saída"]
        menus["menus: escolher, revisar e confirmar"]
        inventario["inventario: olha a máquina"]
        catalogo["catalogo: baixa e confere"]
        role["role: formato e validação do rolê"]
        ajuste["ajuste: prompt e resposta da IA"]
        mcp["mcp: o protocolo do servidor MCP"]
        agente["agente: chama um agente na caixa de areia"]
        executor["executor: aplicar, conferir e desfazer"]
        arquivos["arquivos: escrita que recusa links simbólicos"]
        atualizacao["atualizacao: verifica e instala a versão nova"]
    end

    pessoa --> cli
    pessoa --> instalador
    instalador -->|"HTTPS, com soma de verificação e atestação"| versoes
    cli --> menus
    cli --> inventario
    cli --> catalogo
    cli --> atualizacao
    atualizacao --> catalogo
    atualizacao --> arquivos
    catalogo -->|"HTTPS, com soma de verificação e atestação"| versoes
    catalogo -->|"HTTPS, com soma de verificação"| oficial
    catalogo --> role
    inventario -->|"a máquina serve para o rolê?"| role
    role -->|"rolê validado"| executor
    role -->|"rolê ainda não validado"| ajuste
    inventario -->|"resumo sem dados sensíveis"| ajuste
    cli <-->|"mensagens do MCP"| mcp
    agenteia <-->|"prompt e resposta, pelo bora mcp"| cli
    cli -->|"prompt"| agente
    agente -->|"texto da resposta"| cli
    agente <-->|"bubblewrap"| isolado
    agente -->|"login renovado"| arquivos
    ajuste <-->|"prompt e arquivo de resposta"| chat
    cli --> ajuste
    ajuste -->|"rolê ajustado"| cli
    cli -->|"diferença confirmada, rolê gravado"| arquivos
    executor --> arquivos
    executor --> maquina
    arquivos --> maquina
    inventario -.->|"só leitura"| maquina
```

## As partes

Cada parte do `bora` é um módulo de `src/`. A coluna "Pode depender de"
vale para o código da parte; os testes podem usar o que precisarem.

| Parte | O que faz | Pode depender de | Fase |
| --- | --- | --- | --- |
| `cli` | Lê os argumentos, escolhe o comando, escreve na tela e devolve o código de saída | todas as outras | P0, construída |
| `inventario` | Olha a máquina, só lendo, e devolve o inventário como dados: o básico de um rolê, o inventário completo e o resumo sem dados sensíveis | nenhuma | P0, primeira fatia; P1, o básico de um rolê; P4, completa ([F-040 a F-046](specs/F-040-inventario-completo.md)) |
| `menus` | Menus de terminal para escolher o rolê, ler a descrição, revisar o que vai mudar e confirmar | `role`, `inventario` | P1, construída |
| `role` | O formato do rolê: lê o manifesto, valida pelo esquema e recusa o que foge dele, e diz se a máquina atende ao rolê (D-031) | nenhuma | P1, construída |
| `executor` | Roda as três operações de um rolê e mantém o registro que permite desfazer e que mostra ao `promover` o que rodou ([F-055](specs/F-055-promover-role.md)) | `role`, `arquivos` | P1, construída |
| `arquivos` | Toda escrita em disco feita em nome de um rolê ou da atualização do `bora`, com a checagem de links simbólicos | nenhuma | P1, construída |
| `catalogo` | Baixa a lista de rolês e o rolê pedido do repositório oficial pelo `curl` (D-045, D-046), e a versão nova do `bora` para a `atualizacao`, e confere a integridade | `role` | P2, construída a parte dos rolês |
| `atualizacao` | Verifica se existe versão nova do `bora` e, a pedido, troca o binário por ela, depois de conferir a soma de verificação e a atestação de origem (D-033, D-036, D-038) | `catalogo`, `arquivos` | P2, construída ([F-025 e F-026](specs/F-025-atualizacao.md)) |
| `ajuste` | Monta o prompt do ajuste e o da criação de um rolê, lê a resposta do modelo, valida e calcula a diferença, que o `cli` mostra | `role`, `inventario` | P5, construída ([F-050 a F-054](specs/F-050-ajuste-com-ia.md)) |
| `mcp` | O protocolo do servidor MCP: lê uma mensagem do agente, diz ao `cli` que ferramenta foi pedida e escreve a resposta | nenhuma | P6, construída ([F-060](specs/F-060-mcp-e-agentes.md)) |
| `agente` | Os agentes de IA conhecidos: como ligar cada um ao servidor MCP, e como rodar um numa caixa de areia com o prompt e trazer a resposta (D-066, D-068) | `role`, `arquivos` | P6, construída ([F-061 a F-063](specs/F-060-mcp-e-agentes.md)) |

Fora do binário:

| Parte | O que é | Onde |
| --- | --- | --- |
| Catálogo de rolês | Os rolês e a lista com a soma de verificação de cada um (D-026, D-046) | `roles/`, com `roles/lista.toml` gerada e conferida pelo teste `r004` |
| Script de instalação | Baixa a versão publicada do `bora`, confere a soma de verificação e a atestação de origem, e instala (D-033, D-036) | `install/instalar.sh` (D-055), servido pelo raw.githubusercontent.com; as versões saem pelo `.github/workflows/versao.yml` ([F-024](specs/F-024-instalacao.md)) |
| Site | Páginas estáticas, montadas por `site/montar.sh` e publicadas no GitHub Pages (D-007, D-022) | `site/` |
| Painel | A página de progresso, gerada por `scripts/dashboard.py` e publicada em `/painel/` | `docs/dashboard/` e `scripts/` |
| Marca | Logotipos, ícones, as instruções de uso e as ferramentas que os geram (D-009, D-027) | `marca/` |
| CI | As conferências de todo pull request e a publicação do site (D-018) | `.github/workflows/` e `scripts/` |

Tudo é 0BSD (D-011). As exceções, que são partes do Project Kit adaptadas
de outros projetos, estão no `REUSE.toml`.

## As fronteiras

Cada regra é uma frase que dá para conferir no código. Uma mudança que
precise quebrar uma delas é uma decisão do Brahm.

1. Só `cli` e `menus` leem os argumentos e escrevem na tela. As outras
   partes devolvem dados e erros.
2. A lógica fica separada da leitura: quem interpreta um texto (o
   `os-release`, um manifesto, a resposta de um modelo) é uma função que
   recebe o texto e não toca em arquivo, rede nem relógio.
3. Só o `executor` roda comandos de um rolê, e só de um rolê que passou
   pela validação de `role`.
4. Toda escrita feita como root dentro de uma pasta pessoal passa por
   `arquivos`, que recusa links simbólicos em qualquer trecho do caminho
   (D-010).
5. Só o `catalogo` fala com a rede, e nada do que ele baixa é usado antes
   de a soma de verificação conferir. Uma versão nova do `bora` pede
   também a atestação de origem (D-036), conferida pelo `cosign`, que a
   `atualizacao` roda e que busca sozinho a raiz de confiança do Sigstore
   (D-047).
6. A resposta de um modelo de IA é dado não confiável. Só `ajuste` a lê,
   e um rolê ajustado nunca é executado sem a diferença mostrada e a
   confirmação da pessoa (D-025). O `bora` só roda um agente de IA pela
   parte `agente`, numa caixa de areia, com as ferramentas de terminal e
   de arquivos dele desligadas, e nunca como root (D-068). Nenhuma
   ferramenta do MCP aplica, desfaz ou promove um rolê (D-067).
7. Não existe interface gráfica (D-013). Nenhuma parte pode supor que
   existe uma janela, e nenhuma pode impedir que um dia exista: é por
   isso que as partes devolvem dados em vez de escrever na tela.
8. Nenhum segredo e nenhum dado sensível entra no repositório nem no
   resumo do inventário que vai para a IA: senhas, chaves, tokens e os
   identificadores únicos da máquina ficam de fora.

## Como os dados andam

1. A pessoa chama o `bora`. O `cli` interpreta o comando.
2. O `inventario` lê a máquina e devolve os dados.
3. O `catalogo` baixa a lista e o rolê pedido, e confere a integridade.
4. O `role` valida o rolê e, com o inventário, diz se ele já foi validado
   para aquela máquina.
5. Se foi, a pessoa revisa nos `menus` o que vai mudar e confirma, e o
   `executor` aplica. Depois ela pode conferir e desfazer.
6. Se não foi, o `ajuste` monta o prompt. A resposta chega pelo `mcp`,
   pelo `agente` ou por um arquivo salvo à mão, é validada e vira um rolê
   ajustado. A
   pessoa vê a diferença para o original e confirma, e o `cli` grava o
   rolê numa pasta (D-061). Aplicar essa pasta segue o passo 5, com o
   plano e outra confirmação antes de o `executor` rodar qualquer coisa.

A atualização corre por fora desse caminho. A pessoa pede, a
`atualizacao` pergunta ao `catalogo` qual é a versão publicada e só
troca o binário depois de a soma de verificação e a atestação de origem
conferirem. O script de instalação faz a mesma conferência na primeira
vez, quando ainda não existe um `bora` na máquina.

Hoje existem os passos 1 a 6. O rolê vem do catálogo, ou de uma pasta
quando o argumento tem barra. O passo 2 lê o inventário básico: a distro, a
arquitetura, o kernel, a memória e o disco livre. O `bora inventario` lê
o inventário completo e pode gravá-lo num arquivo; o `ajuste` põe no
prompt só o resumo sem dados sensíveis.

## Extensões de padrões

Quando o projeto estender um padrão (um formato de arquivo, um protocolo),
a extensão é listada aqui ou numa página própria, com a definição e o
comportamento de quem não a entende, na mesma mudança que a cria.

| Formato | Base | Definição | Quem não entende |
| --- | --- | --- | --- |
| O manifesto do rolê, `role.toml` (F-010, F-018, D-039) | TOML 1.0, com o esquema em JSON Schema draft 2020-12 | [specs/F-010-formato-do-role.md](specs/F-010-formato-do-role.md) e [specs/esquema-do-role.json](specs/esquema-do-role.json) | O `bora` recusa um manifesto de outro `formato`, dizendo as duas versões |
| O registro de uma aplicação, `registro.json` (F-012) | JSON | [specs/F-012-motor-do-role.md](specs/F-012-motor-do-role.md#o-registro) | O `bora` recusa um registro de outro `formato` e não desfaz nada dele |
| O arquivo do inventário, gravado por `bora inventario --gravar` (F-045), e o resumo para a IA (F-046) | JSON, com `formato` 1 | [specs/F-040-inventario-completo.md](specs/F-040-inventario-completo.md) e os tipos `Completo` e `Resumo` de `src/inventario.rs` | Hoje nada no `bora` lê o arquivo. Quem ler confere o `formato` e recusa outro; um campo novo não muda a versão |
