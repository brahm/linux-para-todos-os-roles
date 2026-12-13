# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

"""Teste das âncoras dos links entre as páginas.

O `scripts/check-docs.py` do kit confere que a página de um link existe,
mas não a seção depois do `#`. As páginas do kit apontam para
`CONTRIBUTING.md#comments`, e a seção deste projeto se chama
"Comentários": o link caía no topo da página sem ninguém notar. Este
teste confere a âncora de todo link para uma página Markdown do
repositório, pelo título da seção (como o GitHub monta a âncora) ou por
um `id` escrito na página.
"""

import pathlib
import re
import unittest

RAIZ = pathlib.Path(__file__).resolve().parent.parent.parent
LINK = re.compile(r'\]\(([^)\s#]+\.md)#([^)\s]+)\)')
TITULO = re.compile(r'^#{1,6}\s+(.+?)\s*#*\s*$', re.M)
ID = re.compile(r'<a\s+(?:id|name)="([^"]+)"')
CERCA = re.compile(r'^```.*?^```', re.M | re.S)


def ancora(titulo):
    """A âncora que o GitHub dá a um título: minúsculas, sem pontuação, espaços viram hífens."""
    titulo = re.sub(r'`|\*\*|\[([^\]]*)\]\([^)]*\)', r'\1', titulo).lower()
    return re.sub(r'[^\w\- ]', '', titulo).replace(' ', '-')


def ancoras(pagina):
    texto = CERCA.sub('', pagina.read_text(encoding='utf-8'))
    vistas, todas = {}, set(ID.findall(texto))
    for titulo in TITULO.findall(texto):
        base = ancora(titulo)
        n = vistas.get(base, 0)
        todas.add(base if n == 0 else f'{base}-{n}')
        vistas[base] = n + 1
    return todas


def paginas():
    pastas = [RAIZ / 'docs', RAIZ / '.claude' / 'skills']
    soltas = [RAIZ / nome for nome in ('AGENTS.md', 'CLAUDE.md', 'CONTRIBUTING.md', 'README.md', 'HISTORY.md')]
    return [p for p in soltas if p.is_file()] + [p for pasta in pastas for p in sorted(pasta.rglob('*.md'))]


class Ancoras(unittest.TestCase):
    def test_todo_link_com_ancora_cai_numa_secao_que_existe(self):
        quebrados = []
        for pagina in paginas():
            texto = CERCA.sub('', pagina.read_text(encoding='utf-8'))
            for alvo, nome in LINK.findall(texto):
                destino = (pagina.parent / alvo).resolve()
                if destino.is_file() and RAIZ in destino.parents and nome not in ancoras(destino):
                    quebrados.append(f'{pagina.relative_to(RAIZ)}: {alvo}#{nome}')
        self.assertEqual(quebrados, [])


if __name__ == '__main__':
    unittest.main()
