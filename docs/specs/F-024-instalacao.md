# F-024: o script de instalação do bora

## Objetivo

Quem quer o `bora` roda uma linha no terminal e recebe o binário da
versão publicada, conferido antes de ser instalado (D-033, D-036). O
binário é estático, para x86_64, e a origem é conferida pela atestação do
GitHub com o `cosign`, numa versão fixa conferida por sha256 e baixada só
para isso (D-047).

```sh
curl -fsSL https://raw.githubusercontent.com/brahm/linux-para-todos-os-roles/main/install/instalar.sh | sudo sh
```

## As peças

- `install/instalar.sh` (D-055): o script, em `sh` POSIX, sem
  depender de nada além do `curl`, do `sha256sum` e das ferramentas de
  base de toda distro.
- `.github/workflows/versao.yml`: a cada tag `v*`, compila o binário
  estático, escreve o `SHA256SUMS`, gera a atestação de origem e publica a
  versão no GitHub com os três arquivos. Uma tag com hífen, como
  `v0.1.0-teste.1`, sai como pré-versão (D-048). Depois de publicar, o
  mesmo workflow instala a versão pelo `instalar.sh` numa máquina limpa.
- Os arquivos de cada versão: `bora-x86_64-linux`, `SHA256SUMS` e
  `bora-x86_64-linux.sigstore.json` (o pacote da atestação).

## Critérios de aceitação

- AC-1. Sem root, o script para antes de baixar qualquer coisa e diz para
  rodar com `sudo`. Fora do Linux x86_64, ou sem `curl` ou `sha256sum`,
  para e diz o que falta.
- AC-2. Sem `BORA_VERSAO`, instala a versão mais nova publicada (a
  pré-versão não conta). Com `BORA_VERSAO=v0.1.0-teste.1`, instala essa.
  Uma versão fora do formato `vN.N.N` com sufixo opcional de letras,
  números, ponto e hífen é recusada antes de ir à rede.
- AC-3. Uma soma que não confere, ou uma atestação que não é deste
  repositório, deste workflow e desta tag, para a instalação sem tocar no
  `/usr/local/bin`.
- AC-4. O `cosign` baixado é conferido pela soma fixa no script antes de
  rodar, e é apagado no fim, com o resto da pasta temporária, dê certo ou
  não.
- AC-5. O binário entra em `/usr/local/bin/bora` de uma vez (cópia ao
  lado e troca pelo `mv`), e o script termina mostrando `bora versao`.
- AC-6. O workflow `versao.yml` recusa a tag que não é igual à versão do
  `Cargo.toml`, com o `v` na frente. Uma pré-versão leva o sufixo no
  `Cargo.toml` também (`0.2.0-teste.1` para a tag `v0.2.0-teste.1`), para
  o binário de teste não se dizer a versão final (B-019).

## Decisões assumidas

- O script fica em `install/instalar.sh`, a pedido do Brahm (D-055). Ele é
  o que a pessoa lê antes de rodar com `sudo`, então cada passo tem um
  comentário.
- A conferência de ponta a ponta roda no próprio `versao.yml`, depois de
  publicar, porque antes da primeira tag não há versão para baixar. Num
  pull request roda só a parte que não precisa da rede (AC-1, AC-2).

## Como é conferido

- AC-1 e AC-2: `tests/instalar/testar.sh`, no job do bora do CI.
- AC-3 a AC-5: `tests/instalar/raiz.sh`, como root no job do bora do CI,
  com a pré-versão `v0.1.0-teste.1` e um `curl` falso que estraga a soma,
  o `cosign` ou a tag pedida. AC-6: `install/conferir-tag.sh`, que o
  `versao.yml` roda, conferido pelo `tests/instalar/testar.sh` (#18).
- O `versao.yml` também confere a instalação de ponta a ponta a cada
  versão publicada (D-048).
- Primeira rodada, em 2026-12-12, com a tag `v0.1.0-teste.1`: a
  pré-versão saiu com os três arquivos, e numa máquina limpa (Ubuntu 24.04
  do GitHub Actions) o script conferiu a soma e a atestação e instalou o
  `bora`. Em seguida, `sudo bora atualizar v0.1.0-teste.1` baixou,
  conferiu e trocou o binário (F-026).
