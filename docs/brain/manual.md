# Manual do bora

> O manual para quem usa o `bora` é a página `site/manual.html`; os exemplos de saída são copiados de uma execução de verdade, e a página muda na mesma mudança que muda um comando.

Tags: manual, site, instalação, distros, sudo
Updated: 2026-12-12

## What we know

- **Onde fica.** `site/manual.html`, copiado por `site/montar.sh` e
  publicado em `https://brahm.github.io/linux-para-todos-os-roles/manual.html`.
  O `scripts/conferir-site.py` confere os links e as âncoras do índice.
- **A instalação** é pelo `install/instalar.sh` (F-024, D-055), com
  `BORA_VERSAO=v0.1.0-teste.1` até a primeira versão publicada na P3; sem
  ela, o script procura a versão mais nova e não acha pré-versão.
  Compilar continua no manual, como alternativa, pelo rustup.
- **O Fedora e o sudo.** O `secure_path` do `sudo` no Fedora não inclui
  `/usr/local/bin`, então ali é `sudo /usr/local/bin/bora`. O Ubuntu e o
  Debian incluem; o Arch não foi conferido.
- **As saídas.** Os blocos de terminal vieram do rolê de exemplo do
  próprio manual, aplicado e desfeito num Ubuntu 24.04 em 2026-12-09. O
  caminho `/home/voce` substitui o da máquina. Quem muda uma mensagem do
  `bora` atualiza o bloco do manual que a mostra.
- **O que foi testado.** As cinco distros do MVP, em contêiner e em
  máquina virtual (C-010, C-011). A tabela de distros do manual diz isso e
  cita a B-015 (o Celluloid no Ubuntu 24.04 sem GPU).
- **As páginas de rolê.** `site/roles.html` tem um cartão por rolê, e cada
  rolê tem a sua página (`site/pronto-para-estudar.html`). Quem muda o
  `role.toml` muda a página na mesma mudança; o `site/montar.sh` copia
  cada página pelo nome.

## Why it is so

O Brahm pediu o manual em 2026-12-09, antes da P2 em que a S-012 estava
planejada, com a instalação em todas as distros suportadas.

## Related

- [Motor de rolês](motor.md)
- [Painel](painel.md)
