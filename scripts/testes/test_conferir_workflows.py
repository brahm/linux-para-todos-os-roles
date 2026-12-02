# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

"""Testes de scripts/conferir-workflows.py (C-003, C-004).

Rodam com `python3 -m unittest discover -s scripts/testes`. O script tem
hífen no nome, como os outros de scripts/, e por isso é carregado pelo
caminho em vez de um `import`.
"""

import importlib.util
import pathlib
import unittest

CAMINHO = pathlib.Path(__file__).resolve().parent.parent / 'conferir-workflows.py'
especificacao = importlib.util.spec_from_file_location('conferir_workflows', CAMINHO)
conferir = importlib.util.module_from_spec(especificacao)
especificacao.loader.exec_module(conferir)

SHA = '3d3c42e5aac5ba805825da76410c181273ba90b1'

MODELO = '''
name: Exemplo
on:
  pull_request:
jobs:
  teste:
    runs-on: ubuntu-24.04
    steps:
      - uses: {uso}
      - run: echo oi
'''


def problemas(uso):
    return conferir.problemas_do_texto(MODELO.format(uso=uso))


class ActionsFixadas(unittest.TestCase):
    def test_c004_sha_completo_passa(self):
        self.assertEqual(problemas(f'actions/checkout@{SHA}'), [])
        self.assertEqual(problemas(f'actions/checkout@{SHA}  # v7.0.1'), [])
        self.assertEqual(problemas(f'dono/repo/pasta/da/action@{SHA}'), [])

    def test_c004_tag_ramo_e_sha_curto_sao_barrados(self):
        for uso in ['actions/checkout@v5', 'actions/checkout@main', f'actions/checkout@{SHA[:7]}',
                    'actions/checkout', f'actions/checkout@{SHA.upper()}']:
            with self.subTest(uso=uso):
                self.assertEqual(len(problemas(uso)), 1)
                self.assertIn('não está fixada', problemas(uso)[0])

    def test_c004_action_deste_repositorio_passa(self):
        self.assertEqual(problemas('./.github/actions/montar'), [])

    def test_c004_imagem_so_passa_com_o_digest(self):
        digest = 'a' * 64
        self.assertEqual(problemas(f'docker://alpine@sha256:{digest}'), [])
        self.assertEqual(len(problemas('docker://alpine:3.20')), 1)

    def test_c004_workflow_reutilizavel_tambem_e_conferido(self):
        texto = 'on: push\njobs:\n  fora:\n    uses: dono/repo/.github/workflows/w.yml@v1\n'
        self.assertEqual(len(conferir.problemas_do_texto(texto)), 1)


class YamlValido(unittest.TestCase):
    def test_c003_yaml_quebrado_e_um_problema_e_nao_um_erro_do_script(self):
        resultado = conferir.problemas_do_texto('on: [push\njobs: {')
        self.assertEqual(len(resultado), 1)
        self.assertIn('YAML inválido', resultado[0])

    def test_c003_tabulacao_na_indentacao_e_yaml_invalido(self):
        self.assertIn('YAML inválido', conferir.problemas_do_texto('on: push\njobs:\n\tteste: {}\n')[0])

    def test_c003_arquivo_que_nao_e_um_workflow(self):
        self.assertEqual(conferir.problemas_do_texto('só um texto'), ['o arquivo não é um mapa de chaves e valores'])
        self.assertEqual(len(conferir.problemas_do_texto('name: sem gatilho nem job\n')), 2)
        self.assertIn('runs-on', conferir.problemas_do_texto('on: push\njobs:\n  vazio: {}\n')[0])

    def test_c003_os_workflows_do_repositorio_passam(self):
        workflows, actions = conferir.arquivos_do_repositorio()
        self.assertTrue(workflows)
        for arquivo in workflows:
            with self.subTest(arquivo=arquivo.name):
                self.assertEqual(conferir.problemas_do_texto(arquivo.read_text(encoding='utf-8')), [])


if __name__ == '__main__':
    unittest.main()
