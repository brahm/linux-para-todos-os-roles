# Roteiro

O plano para chegar ao alvo de [goals.md](goals.md), escrito em 2026-12-02.
A coluna `phase` do [inventário](inventory/README.md) diz a que fase cada
item pertence.

## Como uma fase roda

1. **Começo:** liste as linhas do inventário da fase e, para cada uma, como
   ela vai ser conferida ([verification.md](verification.md)) e, quando
   nenhuma referência a define, a [especificação](specs/README.md) dela.
   Ponha as linhas em ordem: primeiro o que destrava outro trabalho, depois
   o que o Brahm pediu primeiro, depois o que traz mais risco. Marque a
   fase como `in-progress` em
   [`dashboard/phases.tsv`](dashboard/phases.tsv).
2. **Trabalho:** cada item chega com os testes, os comentários no padrão
   do [CONTRIBUTING.md](../CONTRIBUTING.md) e a linha do inventário
   atualizada.
3. **O que ficar por fazer** ganha uma linha em
   [`backlog/deferred.tsv`](backlog/README.md) no mesmo pull request, e o
   Brahm fica sabendo qual item foi para qual fase.
4. **Fim:** o backlog da fase é resolvido, e então
   `scripts/check-backlog.py --phase NOME` e `scripts/check-all.sh` passam.
   A linha que ainda não dá para fazer vai para uma fase posterior, com
   nome, e o Brahm é avisado. A fase vira `done`, e a estimativa dela é
   corrigida aqui e em [`dashboard/forecast.tsv`](dashboard/forecast.tsv).

## Fases

O painel lê esta tabela. Mantenha a forma: uma linha por fase, o id em
negrito no começo da primeira célula, o número de linhas do inventário (ou
`-`) e a estimativa em dias.

| Fase | O que entrega | Linhas do inventário | Estimativa (dias) |
| --- | --- | --- | --- |
| **P0** Planejamento e esqueleto | Os objetivos, as decisões, o inventário, a arquitetura e este roteiro; o `bora` que compila, tem testes e mostra a primeira fatia do inventário; o site mínimo com a marca e o painel; o CI | 12 | 1 |
| **P1** Motor de rolês | O formato do rolê e as três operações, aplicar, conferir e desfazer, num rolê lido do disco; os menus de terminal; a proteção contra links simbólicos | 8 | 4 |
| **P2** MVP: Pronto para estudar | O primeiro rolê, validado no Ubuntu LTS e no Debian estável; o catálogo baixado do repositório oficial; a página do rolê e o manual de uso no site | 13 | 6 |
| **P3** Security audit: primeira versão pública | A auditoria de segurança padrão do repositório inteiro, com os achados críticos e altos corrigidos, e a versão 0.1.0 publicada com atestação de origem | 3 | 2 |
| **P4** Inventário completo | Especificações técnicas, distro e configuração, pacotes, serviços e rede, gravados num arquivo; o resumo sem dados sensíveis | 7 | 3 |
| **P5** Ajuste com IA | O prompt de ajuste, a validação da resposta como dado não confiável e o caminho manual de copiar e colar | 4 | 5 |
| **P6** MCP e agentes | O servidor MCP do `bora`, a conversa com o agente local e a caixa de areia | 4 | 4 |
| **P7** Security audit: ajuste com IA e MCP | A auditoria de segurança padrão antes de uma versão liberar o ajuste com IA e o MCP | 1 | 2 |
| **P8** Site completo | A página que ajuda a escolher e instalar a distro, o resto do manual, as instruções para colaborar e a documentação do projeto no site | 4 | 4 |
| **P9** Mais rolês e mais distros | Os rolês para trabalhar, programar, jogar, rodar um serviço e montar um homelab, e a validação em outras famílias de distro | 6 | 10 |

**Estimativa: cerca de 41 dias de trabalho**, entre 30 e 60. É uma
estimativa, e não um compromisso: cada fase a corrige quando termina.

A fase cujo nome começa com `Security audit` é um marco que o plano julgou
crítico para a segurança (D-024). Ela roda a auditoria padrão descrita em
[security](security/README.md) e só fecha com a auditoria registrada. O
nome fica em inglês porque o script do Project Kit procura por ele.

## Por que nesta ordem

- **P1 antes do catálogo.** Aplicar, conferir e desfazer são o coração do
  projeto (D-002) e o que mais pode estragar a máquina de alguém. Vale
  acertar isso com um rolê lido do disco antes de pôr a rede no meio.
- **O MVP usa o inventário básico.** Para dizer se "Pronto para estudar"
  serve na máquina bastam a distro, a versão, a arquitetura, a memória e o
  disco. O inventário completo (D-003) só é necessário para o ajuste com
  IA, e por isso vem depois, em P4.
- **Uma auditoria antes de cada exposição nova.** A primeira versão pública
  roda como root na máquina de quem baixar. O ajuste com IA faz o `bora`
  ler texto escrito por um modelo. Cada uma ganha a sua auditoria (D-024).
- **O site cresce junto.** A página de cada rolê nasce na fase do rolê
  (D-008). P8 fecha o que não depende de um rolê específico.

## Fora do escopo, mas registrado

As linhas do inventário que estão fora das fases guardam a linha e o
motivo. Hoje só existe uma: a interface gráfica, `F-090`, fora até o Brahm
decidir que há um caso de uso (D-013). Trazer uma linha de volta é uma
decisão nova em [decisions.md](decisions.md).
