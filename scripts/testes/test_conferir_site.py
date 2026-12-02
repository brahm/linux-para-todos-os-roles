# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

"""Testes de scripts/conferir-site.py (S-001).

Cada teste monta um site de mentira numa pasta temporária. O script tem
hífen no nome e por isso é carregado pelo caminho.
"""

import importlib.util
import pathlib
import tempfile
import unittest

CAMINHO = pathlib.Path(__file__).resolve().parent.parent / 'conferir-site.py'
especificacao = importlib.util.spec_from_file_location('conferir_site', CAMINHO)
conferir = importlib.util.module_from_spec(especificacao)
especificacao.loader.exec_module(conferir)


class LinksDoSite(unittest.TestCase):
    def setUp(self):
        pasta = tempfile.TemporaryDirectory()
        self.addCleanup(pasta.cleanup)
        self.raiz = pathlib.Path(pasta.name) / 'site'
        (self.raiz / 'marca').mkdir(parents=True)
        (self.raiz / 'painel').mkdir()
        (self.raiz / 'marca' / 'icone.svg').write_text('<svg/>', encoding='utf-8')
        (self.raiz / 'painel' / 'index.html').write_text('<p id="fases">painel</p>', encoding='utf-8')
        # Um arquivo ao lado da pasta do site, para o teste do link que foge.
        (self.raiz.parent / 'segredo.txt').write_text('fora', encoding='utf-8')

    def problemas(self, corpo):
        pagina = self.raiz / 'index.html'
        pagina.write_text(corpo, encoding='utf-8')
        return conferir.problemas_da_pagina(pagina, self.raiz)

    def test_s001_links_que_existem_passam(self):
        corpo = '''
            <a href="#topo">topo</a> <h1 id="topo">Oi</h1>
            <img src="marca/icone.svg"> <a href="painel/">painel</a>
            <source srcset="marca/icone.svg 1x, marca/icone.svg 2x">
            <a href="/linux-para-todos-os-roles/marca/icone.svg">absoluto</a>
            <a href="https://example.org/nao-visitado">fora</a>
            <a href="mailto:alguem@example.org">carta</a>
        '''
        self.assertEqual(self.problemas(corpo), [])

    def test_s001_imagem_que_falta_e_ancora_sem_id_sao_problemas(self):
        resultado = self.problemas('<img src="marca/sumiu.svg"> <a href="#nada">x</a>')
        self.assertEqual(len(resultado), 2)
        self.assertIn('marca/sumiu.svg', resultado[0])
        self.assertIn('#nada', resultado[1])

    def test_s001_link_para_fora_da_pasta_do_site_e_problema(self):
        self.assertEqual(len(self.problemas('<a href="../segredo.txt">x</a>')), 1)
        self.assertEqual(len(self.problemas('<a href="/outra-raiz/">x</a>')), 1)

    def test_s001_ancora_em_outra_pagina_tambem_e_conferida(self):
        # O id de outra página também pode mudar de nome e quebrar o link.
        self.assertEqual(self.problemas('<a href="painel/#fases">x</a>'), [])
        resultado = self.problemas('<a href="painel/#sumiu">x</a>')
        self.assertEqual(len(resultado), 1)
        self.assertIn('#sumiu', resultado[0])


if __name__ == '__main__':
    unittest.main()
