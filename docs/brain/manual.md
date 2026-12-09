# Manual do bora

> O manual para quem usa o `bora` é a página `site/manual.html`; os exemplos de saída são copiados de uma execução de verdade, e a página muda na mesma mudança que muda um comando.

Tags: manual, site, instalação, distros, sudo
Updated: 2026-12-09

## What we know

- **Onde fica.** `site/manual.html`, copiado por `site/montar.sh` e
  publicado em `https://brahm.github.io/linux-para-todos-os-roles/manual.html`.
  O `scripts/conferir-site.py` confere os links e as âncoras do índice.
- **A instalação** é compilando o código até existir o script do `curl`
  (D-043, F-024). O manual usa o rustup, que lê o `rust-toolchain.toml`.
- **O Fedora e o sudo.** O `secure_path` do `sudo` no Fedora não inclui
  `/usr/local/bin`, então ali é `sudo /usr/local/bin/bora`. O Ubuntu e o
  Debian incluem; o Arch não foi conferido.
- **As saídas.** Os blocos de terminal vieram do rolê de exemplo do
  próprio manual, aplicado e desfeito num Ubuntu 24.04 em 2026-12-09. O
  caminho `/home/voce` substitui o da máquina. Quem muda uma mensagem do
  `bora` atualiza o bloco do manual que a mostra.
- **O que foi testado.** Só o Ubuntu 24.04 numa máquina de verdade. O
  manual diz isso, e a tabela de distros muda quando a validação da P2
  rodar no Debian, no Fedora e no Arch.

## Why it is so

O Brahm pediu o manual em 2026-12-09, antes da P2 em que a S-012 estava
planejada, com a instalação em todas as distros suportadas.

## Related

- [Motor de rolês](motor.md)
- [Painel](painel.md)
