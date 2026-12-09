# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

"""Teste do escape das notas do painel (B-005).

A nota de um cartão do painel pode trazer uma data lida de
`docs/dashboard/history.tsv`. O cartão escapa a nota, para nenhum chamador
precisar lembrar de escapar.
"""

import importlib.util
import pathlib
import unittest

RAIZ = pathlib.Path(__file__).resolve().parent.parent.parent

# O script do kit não é um pacote: é carregado pelo caminho.
_spec = importlib.util.spec_from_file_location('dashboard', RAIZ / 'scripts' / 'dashboard.py')
dashboard = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(dashboard)


class TestePainel(unittest.TestCase):
    def test_a_nota_do_cartao_e_escapada(self):
        cartao = dashboard.card_kpi('Itens', '3', '+1 desde <img src=x onerror=alert(1)>')
        self.assertIn('&lt;img src=x onerror=alert(1)&gt;', cartao)
        self.assertNotIn('<img', cartao)


if __name__ == '__main__':
    unittest.main()
