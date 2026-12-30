# Ajuste com IA

> O `bora ajustar` e o `bora criar` mostram um prompt para a pessoa levar a um chat; com `--resposta`, `--agente` ou o servidor MCP, validam o que a IA escreveu, mostram a mudança e gravam o rolê numa pasta, sem aplicar.

Tags: ajuste, IA, prompt, resposta, criar, diferença, MCP, agente, caixa de areia, bubblewrap
Updated: 2026-12-30

## What we know

- O prompt, a leitura da resposta e a diferença ficam em
  `src/ajuste.rs`. O `cli` pergunta e grava. A especificação é a
  [F-050](../specs/F-050-ajuste-com-ia.md).
- O `em_toml` de `src/role.rs` escreve o rolê do prompt, da diferença e do
  arquivo gravado. Um campo novo no formato precisa passar por ele, e o
  compilador cobra. O teste `f053_o_toml_escrito_volta_igual` confere que
  ler o texto dá o mesmo rolê.
- Uma regra nova do formato que o esquema não diz entra também em
  `REGRAS`, no `src/ajuste.rs`, ou a IA não fica sabendo dela.
- O recuo de um bloco de código dentro de uma lista sai na leitura. Sem
  isso, ele entrava nos arquivos que o rolê escreve.
- A saída do `bora` pode ser o prompt. O que um programa chamado por ele
  escreve vai para a saída de erro (`SistemaReal::mudar`).
- A máquina de 4 GB mostra menos de 4096 MiB, porque o kernel e o vídeo
  reservam uma parte. Um rolê para ela pede 3584.
- Um rolê marcado (`adaptado_para`) só roda nas distros da marca. O
  `distros`, a marca e o `responsavel` saem sempre do `bora`
  (`Role::com_situacao`), e o que a resposta diz neles é jogado fora.
- O `bora promover` compara a `Role::soma` do arquivo com a do registro.
  Mudar o texto que o `em_toml` escreve muda a soma, e um rolê aplicado por
  um `bora` antigo precisa ser aplicado de novo para ser promovido.
- O MCP tem duas eras: com `initialize`, até a 2025-11-25, e sem sessão, a
  partir da 2026-07-28. O `src/mcp.rs` fala as duas, porque em 2026-12 os
  agentes ainda usam a primeira. A especificação é a
  [F-060](../specs/F-060-mcp-e-agentes.md).
- Uma ferramenta do MCP nunca abre um arquivo que não se chame `role.toml`:
  o erro do TOML mostra a linha com problema, e serviria para ler senhas.
- As opções de cada agente estão na tabela `AGENTES` de `src/agente.rs`, e
  as versões conferidas em [F-062](../specs/F-062-agentes.md). O Codex roda
  sem o `config.toml` da pessoa, que ligaria os servidores MCP dela. O
  Hermes não aceita uma lista de ferramentas vazia, e recebe um grupo que
  não tem nenhuma.
- A configuração da pessoa pode vencer uma opção do `bora`. Antes de
  confiar numa opção que desliga ferramentas, teste com uma configuração
  que as libera. Foi assim com o OpenCode, que hoje roda um agente do
  próprio `bora`.
- O agente da caixa trabalha numa cópia do login. O serviço troca o login
  quando o renova, então a cópia nova precisa voltar para o arquivo da
  pessoa, ou ela teria de entrar na conta de novo.
- Os testes da caixa precisam do bubblewrap. No Ubuntu, ele só roda sem
  root com o perfil `bwrap-userns-restrict` do pacote `apparmor-profiles`.

## Why it is so

A resposta é o rolê inteiro, e não um remendo, porque assim passa pela
validação que já existia (D-060). O rolê é gravado, e não aplicado direto,
para a leitura do texto da IA não rodar como root e para o `conferir`
funcionar depois com a mesma pasta (D-061).

## Related

- [Motor de rolês](motor.md)
- [Manual do bora](manual.md)
