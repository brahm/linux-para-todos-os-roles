# Manual do bora

> O manual para quem usa o `bora` é a página `site/manual.html`; os exemplos de saída são copiados de uma execução de verdade, e a página muda na mesma mudança que muda um comando.

Tags: manual, site, instalação, distros, sudo
Updated: 2026-12-22

## What we know

- O manual fica em `site/manual.html`, copiado por `site/montar.sh` e
  publicado em `https://brahm.github.io/linux-para-todos-os-roles/manual.html`.
  O `scripts/conferir-site.py` confere os links e as âncoras do índice.
- A instalação é pelo `install/instalar.sh` (F-024, D-055), com
  a versão mais nova (a 0.1.0 desde 2026-12-12) quando `BORA_VERSAO` não
  é dado; uma pré-versão, como a `v0.1.0-teste.1`, só pelo nome.
  Compilar continua no manual, como alternativa, pelo rustup. Uma
  pré-versão leva o sufixo também no `Cargo.toml` (`0.2.0-teste.1` para a
  tag `v0.2.0-teste.1`): o `install/conferir-tag.sh` recusa a tag que não
  é igual à versão, para o binário de teste não se dizer a versão final
  (B-019). Antes de pedir a tag ao Brahm, troque a versão no
  `Cargo.toml`; depois da pré-versão, volte para a versão final.
- O `secure_path` do `sudo` no Fedora não inclui
  `/usr/local/bin`, então ali é `sudo /usr/local/bin/bora`. O Ubuntu e o
  Debian incluem; o Arch não foi conferido.
- Os blocos de terminal vieram do rolê de exemplo do
  próprio manual, aplicado e desfeito num Ubuntu 24.04 em 2026-12-09. O
  caminho `/home/voce` substitui o da máquina. Quem muda uma mensagem do
  `bora` atualiza o bloco do manual que a mostra. O exemplo do
  `bora inventario` completo (P4) é ilustrativo, de um notebook com
  Ubuntu, e o texto da página diz isso; ele pode dar lugar à saída de uma
  máquina de verdade, sem o nome e os endereços dela.
- Foram testadas as cinco distros do MVP, em contêiner e em
  máquina virtual (C-010, C-011). A tabela de distros do manual diz isso e
  cita a B-015 (o Celluloid no Ubuntu 24.04 sem GPU).
- `site/roles.html` tem um cartão por rolê, e cada
  rolê tem a sua página (`site/pronto-para-estudar.html`). Quem muda o
  `role.toml` muda a página na mesma mudança; o `site/montar.sh` copia
  cada página pelo nome.

## Why it is so

O Brahm pediu o manual em 2026-12-09, antes da P2 em que a S-012 estava
planejada, com a instalação em todas as distros suportadas.

## Related

- [Motor de rolês](motor.md)
- [Painel](painel.md)
