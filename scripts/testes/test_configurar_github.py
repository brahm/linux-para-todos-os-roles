# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

"""Teste de scripts/configurar-github.sh (C-005).

A regra da main exige as conferências pelo nome. Se um job mudar de nome
num workflow e a lista do script não acompanhar, a regra passa a esperar
por uma conferência que nunca chega, e nenhum pull request entra. Este
teste confere que cada nome exigido é o nome de um job.
"""

import pathlib
import re
import unittest

import yaml

RAIZ = pathlib.Path(__file__).resolve().parent.parent.parent


class ConferenciasExigidas(unittest.TestCase):
    def test_c005_cada_conferencia_exigida_e_o_nome_de_um_job(self):
        script = (RAIZ / 'scripts' / 'configurar-github.sh').read_text(encoding='utf-8')
        exigidas = re.findall(r"--check '([^']+)'", script)
        self.assertGreaterEqual(len(exigidas), 2)

        nomes = set()
        for arquivo in (RAIZ / '.github' / 'workflows').glob('*.yml'):
            workflow = yaml.safe_load(arquivo.read_text(encoding='utf-8'))
            nomes |= {job.get('name', chave) for chave, job in workflow['jobs'].items()}

        for nome in exigidas:
            with self.subTest(conferencia=nome):
                self.assertIn(nome, nomes)

    def test_c005_todo_job_do_checks_yml_e_exigido(self):
        # Um job novo que ninguém exige deixaria passar um pull request
        # com essa conferência falhando.
        script = (RAIZ / 'scripts' / 'configurar-github.sh').read_text(encoding='utf-8')
        exigidas = set(re.findall(r"--check '([^']+)'", script))
        checks = yaml.safe_load((RAIZ / '.github' / 'workflows' / 'checks.yml').read_text(encoding='utf-8'))
        for chave, job in checks['jobs'].items():
            with self.subTest(job=chave):
                self.assertIn(job.get('name', chave), exigidas)


if __name__ == '__main__':
    unittest.main()
