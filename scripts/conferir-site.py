#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

"""Confere os links e as imagens do site montado.

Uso: scripts/conferir-site.py PASTA

Lê os arquivos .html da raiz de PASTA (as páginas escritas à mão; o painel,
em painel/, é gerado e conferido pelo script dele) e confere que:

  1. todo `href`, `src` e `srcset` que aponta para o próprio site leva a
     um arquivo que existe em PASTA;
  2. todo link para uma âncora (`#secao`, `outra.html#secao`) acha o `id`
     na página de destino.

Links para outros sites não são visitados: o CI não depende da rede.
Sai com 0 quando está tudo certo e com 1 depois de listar os problemas.
Quem chama é o site/montar.sh.
"""

import html.parser
import pathlib
import sys
import urllib.parse

# O endereço do site no GitHub Pages termina nesta pasta, e a página de
# erro escreve os links a partir dela (veja site/404.html).
PREFIXO = '/linux-para-todos-os-roles/'


class Pagina(html.parser.HTMLParser):
    """Junta os endereços e os ids de uma página."""

    def __init__(self):
        super().__init__()
        self.enderecos = []
        self.ids = set()

    def handle_starttag(self, tag, atributos):
        for nome, valor in atributos:
            if not valor:
                continue
            if nome == 'id':
                self.ids.add(valor)
            elif nome in ('href', 'src'):
                # O `href` de um <use> aponta para dentro do próprio SVG e
                # cai na regra das âncoras, como qualquer outro `#id`.
                self.enderecos.append(valor)
            elif nome == 'srcset':
                # Cada candidato é "endereço descritor"; só o endereço importa.
                self.enderecos += [c.split()[0] for c in valor.split(',') if c.strip()]


def ler(pagina):
    """O leitor de uma página, já com os endereços e os ids dela."""
    leitor = Pagina()
    leitor.feed(pagina.read_text(encoding='utf-8'))
    return leitor


def problemas_da_pagina(pagina, raiz):
    """Os links quebrados de uma página de `raiz`. Lista vazia: tudo certo."""
    leitor = ler(pagina)
    problemas = []
    for endereco in leitor.enderecos:
        partes = urllib.parse.urlsplit(endereco)
        if partes.scheme or partes.netloc:
            continue
        caminho = urllib.parse.unquote(partes.path)
        if not caminho:
            if partes.fragment and partes.fragment not in leitor.ids:
                problemas.append(f'a âncora #{partes.fragment} não existe na página')
            continue
        if caminho.startswith(PREFIXO):
            alvo = raiz / caminho[len(PREFIXO):]
        elif caminho.startswith('/'):
            problemas.append(f'`{endereco}` começa na raiz do domínio, fora de {PREFIXO}')
            continue
        else:
            alvo = pagina.parent / caminho
        if alvo.is_dir():
            alvo = alvo / 'index.html'
        # Um link que sobe para fora da pasta do site também é um problema.
        if not alvo.is_file() or raiz.resolve() not in alvo.resolve().parents:
            problemas.append(f'`{endereco}` não leva a um arquivo do site')
        elif partes.fragment and alvo.suffix == '.html' and partes.fragment not in ler(alvo).ids:
            problemas.append(f'a âncora #{partes.fragment} não existe em `{endereco}`')
    return problemas


def main(argumentos):
    if len(argumentos) != 1:
        sys.exit('uso: scripts/conferir-site.py PASTA')
    raiz = pathlib.Path(argumentos[0])
    paginas = sorted(raiz.glob('*.html'))
    if not paginas:
        sys.exit(f'conferir-site: não achei nenhuma página em {raiz}')
    total = 0
    for pagina in paginas:
        for problema in problemas_da_pagina(pagina, raiz):
            print(f'{pagina}: {problema}', file=sys.stderr)
            total += 1
    if total:
        sys.exit(1)
    print(f'{len(paginas)} páginas conferidas: todo link e toda imagem do site existem')


if __name__ == '__main__':
    main(sys.argv[1:])
