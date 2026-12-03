# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

"""Teste da forma dos atalhos deliberados (L-004).

O registro dos atalhos (`scripts/ponytail.py debt`) e o painel só enxergam
um `shortcut:` escrito numa linha só, logo depois do sinal de comentário.
Um atalho dentro de uma docstring, ou no meio de um comentário de várias
linhas, fica de fora do registro sem ninguém notar. Este teste acha toda
linha que começa por `shortcut:` e confere que o registro a enxerga, com
o limite e o gatilho.
"""

import importlib.util
import pathlib
import re
import unittest

RAIZ = pathlib.Path(__file__).resolve().parent.parent.parent

# O script do kit não é um pacote: é carregado pelo caminho.
_spec = importlib.util.spec_from_file_location('ponytail', RAIZ / 'scripts' / 'ponytail.py')
ponytail = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ponytail)

# Uma linha que começa pelo marcador, com ou sem o sinal de comentário na
# frente. Uma frase que só cita a convenção não começa por ele.
# O marcador é montado em partes para que este arquivo não tenha, ele mesmo, uma linha que o
# registro dos atalhos leia como atalho.
MARCA = 'shortcut' + ':'
COMECA_COM_ATALHO = re.compile(r'^\s*(?:#|//|/\*|\*|--|;|<!--)?\s*' + MARCA)


def atalhos_escritos(texto):
    """Os números das linhas de `texto` que começam por um atalho."""
    return [n for n, linha in enumerate(texto.splitlines(), start=1) if COMECA_COM_ATALHO.match(linha)]


class Atalhos(unittest.TestCase):
    def test_l004_acha_o_atalho_com_e_sem_sinal_de_comentario(self):
        texto = f'codigo()\n# {MARCA} a, b\n{MARCA} c, d\n  // {MARCA} e, f\numa frase com `{MARCA}` no meio\n'
        self.assertEqual(atalhos_escritos(texto), [2, 3, 4])

    def test_l004_todo_atalho_escrito_entra_no_registro(self):
        registrados = {(a['file'], a['line']) for a in ponytail.shortcuts(RAIZ) if a['limit'] and a['trigger']}
        fora = []
        for nome in ponytail.tracked_files(RAIZ):
            try:
                texto = (RAIZ / nome).read_text(encoding='utf-8')
            except (OSError, UnicodeDecodeError):
                continue    # uma imagem, ou um arquivo apagado e ainda não registrado no git
            fora += [f'{nome}:{n}' for n in atalhos_escritos(texto) if (nome, n) not in registrados]
        self.assertEqual(fora, [], 'atalhos que o registro não enxerga: escreva cada um numa linha só, '
                                   f'depois do sinal de comentário, como `# {MARCA} <o limite>, <quando trocar>`')


    def test_l004_este_teste_nao_entra_no_registro_como_atalho(self):
        # Os exemplos deste arquivo citam o marcador; o registro não pode lê-los como atalhos de verdade.
        meus = [a['line'] for a in ponytail.shortcuts(RAIZ) if a['file'] == 'scripts/testes/test_atalhos.py']
        self.assertEqual(meus, [])


if __name__ == '__main__':
    unittest.main()
