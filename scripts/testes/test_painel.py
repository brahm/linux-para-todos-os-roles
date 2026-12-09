# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

"""Teste do escape do painel (B-005).

O painel lê texto de arquivos do repositório (o nome e a nota de cada
item do inventário, entre outros) e o põe numa página HTML publicada no
site. Um texto com marcação não pode virar marcação na página: o teste
gera o painel de uma cópia do repositório com um item hostil e confere
que a marcação saiu escapada.
"""

import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

RAIZ = pathlib.Path(__file__).resolve().parent.parent.parent
HOSTIL = '<img src=x onerror=alert(1)>'


class TestePainel(unittest.TestCase):
    def test_texto_do_inventario_sai_escapado(self):
        with tempfile.TemporaryDirectory() as pasta:
            copia = pathlib.Path(pasta)
            shutil.copytree(RAIZ / 'docs', copia / 'docs')
            shutil.copytree(RAIZ / 'scripts', copia / 'scripts')
            inventario = copia / 'docs' / 'inventory' / 'bora.tsv'
            linhas = inventario.read_text(encoding='utf-8').splitlines()
            # A primeira linha de item depois do cabeçalho ganha nome e nota hostis.
            i = next(n for n, l in enumerate(linhas) if l.startswith('F-'))
            colunas = linhas[i].split('\t')
            colunas[2] = 'Item ' + HOSTIL
            colunas[7] = 'Nota ' + HOSTIL
            linhas[i] = '\t'.join(colunas)
            inventario.write_text('\n'.join(linhas) + '\n', encoding='utf-8')
            pagina = copia / 'painel.html'
            subprocess.run([sys.executable, 'scripts/dashboard.py', '--no-prs', '--out', str(pagina)],
                           cwd=copia, check=True, capture_output=True)
            html = pagina.read_text(encoding='utf-8')
            self.assertNotIn(HOSTIL, html)
            self.assertIn('&lt;img src=x onerror=alert(1)&gt;', html)


if __name__ == '__main__':
    unittest.main()
