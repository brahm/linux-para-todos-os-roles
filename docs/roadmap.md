# Roteiro

O plano para chegar ao alvo de [goals.md](goals.md), escrito em 2026-12-02
e ajustado pelo Brahm no mesmo dia (D-031 a D-034).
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
| **P1** Motor de rolês | O formato do rolê, com o esquema que o próprio `bora` usa para criar e adaptar rolês; as três operações, aplicar, conferir e desfazer, num rolê lido do disco; os menus de terminal; a proteção contra links simbólicos | 9 | 1 |
| **P2** MVP: Pronto para estudar | O primeiro rolê, validado no Ubuntu LTS mais novo, no Debian estável, no Fedora mais novo e no Arch Linux; o catálogo baixado do repositório oficial; o script de instalação pelo curl e o parâmetro que verifica se há versão nova e atualiza o `bora`; a página do rolê e o manual de uso no site | 18 | 4 |
| **P3** Security audit: primeira versão pública | A auditoria de segurança padrão do repositório inteiro, com os achados críticos e altos corrigidos, e a versão 0.1.0 publicada com atestação de origem; o script de instalação e a atualização conferidos com a versão publicada | 3 | 2 |
| **P4** Inventário completo | Especificações técnicas, distro e configuração, pacotes, serviços e rede, gravados num arquivo; o resumo sem dados sensíveis | 7 | 2 |
| **P5** Ajuste com IA | O prompt de ajuste, a validação da resposta como dado não confiável, o caminho manual de copiar e colar e a criação de um rolê novo a partir do esquema; a marca de não validado e a promoção de um rolê que funcionou | 6 | 2 |
| **P6** MCP e agentes | O servidor MCP do `bora`, a conversa com o agente local e a caixa de areia | 4 | 4 |
| **P7** Security audit: ajuste com IA e MCP | A auditoria de segurança padrão antes de uma versão liberar o ajuste com IA e o MCP | 1 | 2 |
| **P8** Site completo | A página que ajuda a escolher e instalar a distro, o resto do manual, as instruções para colaborar e a documentação do projeto no site; as animações e o tema claro e escuro automático, com um ícone no menu que troca o tema e a escolha lembrada | 6 | 6 |
| **P9** Mais rolês e mais distros | Os rolês para trabalhar, programar, jogar, rodar um serviço e montar um homelab, e a validação em outras famílias de distro, além das quatro do MVP | 6 | 10 |

**Estimativa: cerca de 34 dias de trabalho**, entre 21 e 57. É uma
estimativa, e não um compromisso: cada fase a corrige quando termina. A
P1 levou 1 dia dos 5 estimados, e a estimativa caiu de 49 para 45 dias em
2026-12-09. A P2 levou 4 dias dos 10 estimados (de 2026-12-09 a
2026-12-12), e a estimativa caiu para 39 dias. A P4 levou 2 dias dos 3
estimados (de 2026-12-22 a 2026-12-23), e a estimativa caiu para 38 dias. A P5
levou 2 dias dos 6 estimados (de 2026-12-23 a 2026-12-24), e a estimativa
caiu para 34 dias. As outras fases ficam como
estavam até fecharem: o tempo ganho nelas não mostra se o resto do plano
também está folgado, e a P9 depende de distros e rolês que
ainda não foram testados. Ela
era de 41 dias antes dos ajustes do Brahm: o esquema do rolê somou um dia
a P1, as duas distros a mais, o script de instalação e a atualização
somaram quatro a P2, a criação de rolês somou um a P5, e as animações e
o tema somaram dois a P8.

A fase cujo nome começa com `Security audit` é um marco que o plano julgou
crítico para a segurança (D-024). Ela roda a auditoria padrão descrita em
[security](security/README.md) e só fecha com a auditoria registrada. O
nome fica em inglês porque o script do Project Kit procura por ele.

## Por que nesta ordem

- **P1 antes do catálogo.** Aplicar, conferir e desfazer são o coração do
  projeto (D-002) e o que mais pode estragar a máquina de alguém. Vale
  acertar isso com um rolê lido do disco antes de pôr a rede no meio.
- **O esquema nasce com o motor.** O formato do rolê é a primeira coisa
  de P1, e o Brahm pediu que ele já venha como um esquema que o próprio
  `bora` lê (D-031). O motor valida todo rolê pelo esquema, e o ajuste e
  a criação de rolês, em P5, usam a mesma validação (D-037).
- **Quatro distros já no MVP.** O Ubuntu e o Debian instalam pacotes com
  o apt, o Fedora com o dnf e o Arch com o pacman (D-032). Validar nas
  três famílias desde o primeiro rolê obriga o formato a descrever um
  pacote sem depender de um gerenciador, e sai mais barato descobrir
  isso em P1 do que em P9.
- **O MVP usa o inventário básico.** Para dizer se "Pronto para estudar"
  serve na máquina bastam a distro, a versão, a arquitetura, a memória e o
  disco. O inventário completo (D-003) só é necessário para o ajuste com
  IA, e por isso vem depois, em P4.
- **Uma auditoria antes de cada exposição nova.** A primeira versão pública
  roda como root na máquina de quem baixar. O ajuste com IA faz o `bora`
  ler texto escrito por um modelo. Cada uma ganha a sua auditoria (D-024).
- **Instalar e atualizar antes da primeira versão.** O script de
  instalação e a autoatualização (D-033) baixam um binário e o instalam
  na máquina de quem pediu. Eles ficam prontos em P2, testados com uma
  versão de teste, para que a auditoria de P3 os examine antes de alguém
  de fora usar (D-036).
- **O site cresce junto.** A página de cada rolê nasce na fase do rolê
  (D-008). P8 fecha o que não depende de um rolê específico, e traz as
  animações e a troca de tema (D-034).

## Fora do escopo, mas registrado

As linhas do inventário que estão fora das fases guardam a linha e o
motivo. Hoje só existe uma: a interface gráfica, `F-090`, fora até o Brahm
decidir que há um caso de uso (D-013). Trazer uma linha de volta é uma
decisão nova em [decisions.md](decisions.md).
