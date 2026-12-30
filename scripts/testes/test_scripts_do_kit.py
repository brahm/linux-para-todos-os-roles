# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

"""Testes de dois ajustes do projeto em scripts do Project Kit.

O `check-evidence.py` não via os testes de unidade do Rust, que ficam no
`mod testes` do próprio arquivo de `src/` (B-020). O `kit.py decide`
procurava as tabelas do `docs/decisions.md` pelos títulos em inglês, e
as deste projeto se chamam "Em vigor" e "Substituídas" (B-021); desde o
kit 2.0.6 ele as acha pelas marcas `<!-- decisions: ... -->`. Desde o kit 2.0.9, os dois
scripts trazem as correções; os testes ficam para pegar uma volta atrás
numa atualização.

O `review.py` e o `update-kit.py` calculavam o id de um arquivo com o
SHA-1 à mão, e este repositório usa o SHA-256: o id nunca batia com o do
git (B-023). O `security.py` tinha o mesmo problema com o id de commit
(B-029). Os testes de `IdsDoGit` conferem o id contra o próprio git,
num repositório SHA-256 de verdade.

Cada teste roda o script numa cópia de `docs/` e `scripts/`, para não
mexer nos registros do repositório.
"""

import contextlib
import importlib.util
import io
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

RAIZ = pathlib.Path(__file__).resolve().parent.parent.parent
# Os ids de teste são montados em partes: este arquivo vai junto na cópia,
# e um id escrito inteiro aqui seria, ele mesmo, a evidência procurada.
ITEM, OUTRO = 'F-' + '990', 'F-' + '991'


def copia(pasta):
    """Uma cópia de docs/ e scripts/ dentro de `pasta`, fora do git."""
    destino = pathlib.Path(pasta)
    shutil.copytree(RAIZ / 'docs', destino / 'docs')
    shutil.copytree(RAIZ / 'scripts', destino / 'scripts',
                    ignore=shutil.ignore_patterns('__pycache__'))
    return destino


class Evidencias(unittest.TestCase):
    def test_teste_de_unidade_do_rust_em_src_conta_como_evidencia(self):
        with tempfile.TemporaryDirectory() as pasta:
            raiz = copia(pasta)
            inventario = raiz / 'docs' / 'inventory' / 'bora.tsv'
            inventario.write_text(inventario.read_text(encoding='utf-8')
                                  + f'{ITEM}\tBase\tItem de teste\tIn\tDone\t-\tP4\t-\n', encoding='utf-8')
            (raiz / 'src').mkdir()
            (raiz / 'src' / 'exemplo.rs').write_text(
                'pub fn soma(a: u8, b: u8) -> u8 {\n    a + b\n}\n\n'
                '#[cfg(test)]\nmod testes {\n'
                f'    // {ITEM}: a soma de dois números.\n'
                '    #[test]\n    fn f990_soma() {\n        assert_eq!(super::soma(1, 2), 3);\n    }\n}\n',
                encoding='utf-8')
            feito = subprocess.run([sys.executable, 'scripts/check-evidence.py', '--list'], cwd=raiz,
                                   capture_output=True, text=True)
            self.assertIn(f'{ITEM}\tsrc/exemplo.rs', feito.stdout, feito.stderr)

    def test_id_citado_antes_do_mod_testes_nao_conta(self):
        with tempfile.TemporaryDirectory() as pasta:
            raiz = copia(pasta)
            inventario = raiz / 'docs' / 'inventory' / 'bora.tsv'
            inventario.write_text(inventario.read_text(encoding='utf-8')
                                  + f'{OUTRO}\tBase\tItem de teste\tIn\tDone\t-\tP4\t-\n', encoding='utf-8')
            (raiz / 'src').mkdir()
            (raiz / 'src' / 'exemplo.rs').write_text(
                f'/// Faz o {OUTRO}, mas isto é código, não teste.\npub fn f() {{}}\n\n'
                '#[cfg(test)]\nmod testes {\n    #[test]\n    fn nada() {}\n}\n', encoding='utf-8')
            feito = subprocess.run([sys.executable, 'scripts/check-evidence.py', '--list'], cwd=raiz,
                                   capture_output=True, text=True)
            self.assertNotIn(f'{OUTRO}\tsrc/exemplo.rs', feito.stdout)
            self.assertIn(f'{OUTRO} is Done and nothing shows it works', feito.stderr)

    def test_mod_testes_em_outro_arquivo_nao_faz_o_resto_virar_teste(self):
        with tempfile.TemporaryDirectory() as pasta:
            raiz = copia(pasta)
            inventario = raiz / 'docs' / 'inventory' / 'bora.tsv'
            inventario.write_text(inventario.read_text(encoding='utf-8')
                                  + f'{OUTRO}\tBase\tItem de teste\tIn\tDone\t-\tP4\t-\n', encoding='utf-8')
            (raiz / 'src').mkdir()
            (raiz / 'src' / 'lib.rs').write_text(
                f'#[cfg(test)]\nmod testes;\n\n/// Faz o {OUTRO}, mas isto é código.\npub fn f() {{}}\n',
                encoding='utf-8')
            feito = subprocess.run([sys.executable, 'scripts/check-evidence.py', '--list'], cwd=raiz,
                                   capture_output=True, text=True)
            self.assertNotIn(f'{OUTRO}\tsrc/lib.rs', feito.stdout)

    def test_criterio_com_o_id_do_item_e_cobrado_desse_item(self):
        """Numa página de vários itens, o critério é do item escrito antes dele (B-024)."""
        with tempfile.TemporaryDirectory() as pasta:
            raiz = copia(pasta)
            inventario = raiz / 'docs' / 'inventory' / 'bora.tsv'
            inventario.write_text(inventario.read_text(encoding='utf-8') + ''.join(
                f'{item}\tBase\tItem de teste\tIn\tDone\t-\tP4\t-\n' for item in (ITEM, OUTRO)), encoding='utf-8')
            (raiz / 'docs' / 'specs' / f'{ITEM}-dois-itens.md').write_text(
                f'# Dois itens\n\n- AC-1. Do item do nome.\n- {OUTRO} AC-1. Testado.\n- {OUTRO} AC-2. Sem teste.\n',
                encoding='utf-8')
            (raiz / 'tests').mkdir()
            (raiz / 'tests' / 'exemplo.rs').write_text(f'// {ITEM} AC-1\n// {OUTRO} AC-1\n', encoding='utf-8')
            feito = subprocess.run([sys.executable, 'scripts/check-evidence.py'], cwd=raiz,
                                   capture_output=True, text=True)
            self.assertEqual(feito.returncode, 1)
            self.assertIn(f'cite "{OUTRO} AC-2"', feito.stderr)
            for citado in (f'cite "{ITEM} AC-', f'cite "{OUTRO} AC-1"'):
                self.assertNotIn(citado, feito.stderr)


class Decisoes(unittest.TestCase):
    def decide(self, raiz, *args):
        return subprocess.run([sys.executable, 'scripts/kit.py', 'decide', *args], cwd=raiz,
                              capture_output=True, text=True)

    def test_decide_escreve_na_tabela_em_vigor(self):
        with tempfile.TemporaryDirectory() as pasta:
            raiz = copia(pasta)
            feito = self.decide(raiz, 'Uma decisão de teste.', '--assumed')
            self.assertEqual(feito.returncode, 0, feito.stdout + feito.stderr)
            texto = (raiz / 'docs' / 'decisions.md').read_text(encoding='utf-8')
            em_vigor = texto[texto.index('## Em vigor'):texto.index('## Substituídas')]
            self.assertRegex(em_vigor, r'\| D-\d+ \| [\d-]+ \| Uma decisão de teste\. \| Current \(assumed')

    def test_decide_replaces_leva_a_antiga_para_substituidas(self):
        with tempfile.TemporaryDirectory() as pasta:
            raiz = copia(pasta)
            pagina = raiz / 'docs' / 'decisions.md'
            antiga = re.search(r'^\| (D-\d+) \| [^|]+ \| [^|]+ \| Current \|$', pagina.read_text(encoding='utf-8'),
                               re.M).group(1)
            feito = self.decide(raiz, 'Outra decisão de teste.', '--replaces', antiga)
            self.assertEqual(feito.returncode, 0, feito.stdout + feito.stderr)
            texto = pagina.read_text(encoding='utf-8')
            substituidas = texto[texto.index('## Substituídas'):]
            self.assertRegex(substituidas, rf'\| {antiga} \| .* \| Replaced by D-\d+ \|')
            self.assertNotRegex(texto[:texto.index('## Substituídas')], rf'^\| {antiga} \|')


def carregar(nome, arquivo, raiz):
    """Carrega um script do kit pelo caminho, com a raiz apontando para `raiz`."""
    spec = importlib.util.spec_from_file_location(nome, RAIZ / 'scripts' / arquivo)
    modulo = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(modulo)
    modulo.ROOT = raiz
    return modulo


class IdsDoGit(unittest.TestCase):
    """B-023: o id de arquivo dos scripts do kit é o do git, no formato do repositório."""

    def repositorio(self, pasta):
        raiz = pathlib.Path(pasta)
        subprocess.run(['git', 'init', '-q', '--object-format=sha256', str(raiz)], check=True)
        (raiz / 'texto.md').write_text('um arquivo\n', encoding='utf-8')
        (raiz / 'link').symlink_to('texto.md')
        git = ['git', '-C', str(raiz), '-c', 'user.name=t', '-c', 'user.email=t@t']
        subprocess.run([*git, 'add', '.'], check=True)
        subprocess.run([*git, 'commit', '-qm', 'um'], check=True)
        return raiz

    def id_no_git(self, raiz, caminho):
        return subprocess.run(['git', '-C', str(raiz), 'rev-parse', f'HEAD:{caminho}'],
                              capture_output=True, text=True, check=True).stdout.strip()

    def test_review_da_o_id_do_git_ao_arquivo_da_pasta(self):
        with tempfile.TemporaryDirectory() as pasta:
            raiz = self.repositorio(pasta)
            review = carregar('review_b023', 'review.py', raiz)
            self.assertEqual(review.blob('texto.md'), self.id_no_git(raiz, 'texto.md'))
            self.assertEqual(review.blob('texto.md', 'HEAD'), self.id_no_git(raiz, 'texto.md'))

    def test_review_da_ao_link_o_mesmo_id_na_sessao_e_no_ci(self):
        # A impressão digital da mudança usa o id do alvo do link na pasta de
        # trabalho, e o do commit no CI: as duas têm que bater.
        with tempfile.TemporaryDirectory() as pasta:
            raiz = self.repositorio(pasta)
            review = carregar('review_b023_link', 'review.py', raiz)
            self.assertEqual(review.link_id('link'), self.id_no_git(raiz, 'link'))

    def test_update_kit_grava_o_id_do_git(self):
        with tempfile.TemporaryDirectory() as pasta:
            raiz = self.repositorio(pasta)
            kit = carregar('update_kit_b023', 'update-kit.py', raiz)
            self.assertEqual(kit.blob(raiz / 'texto.md'), self.id_no_git(raiz, 'texto.md'))


class IdsDeCommit(unittest.TestCase):
    """B-029: o registro da auditoria aceita o id de commit de um repositório SHA-256."""

    def test_record_grava_o_commit_de_64_letras(self):
        with tempfile.TemporaryDirectory() as pasta:
            raiz = copia(pasta)
            seguranca = carregar('security_b029', 'security.py', raiz)
            seguranca.HERE = raiz / 'docs' / 'security'
            # Os validadores da skill cobram uma auditoria inteira, que não é o assunto.
            seguranca.validators = lambda _: 'yes'
            commit = '0123456789abcdef' * 4
            saida = pathlib.Path(pasta) / 'auditoria'
            saida.mkdir()
            meta = {'run_status': 'complete', 'source_ref': {'commit': commit}}
            for nome, dados in (('run-metadata', meta), ('coverage-ledger', []), ('findings', [])):
                (saida / f'{nome}.json').write_text(json.dumps(dados), encoding='utf-8')
            with contextlib.redirect_stdout(io.StringIO()):
                seguranca.record(saida, 'asked', None, None, '2026-12-30')
            registro = (raiz / 'docs' / 'security' / 'audits.tsv').read_text(encoding='utf-8')
            self.assertIn(commit[:12], registro)


class Registros(unittest.TestCase):
    """Um link da descrição do pull request parte da raiz do repositório, e o diário mora em docs/."""

    def test_link_relativo_da_descricao_passa_a_partir_da_raiz(self):
        records = carregar('records_link', 'records.py', RAIZ)
        corpo = records.clean_body('Ver [a página](docs/specs/x.md), [o site](https://a.b/c), '
                                   '[a seção](#a) e [a raiz](/README.md).')
        self.assertIn('[a página](/docs/specs/x.md)', corpo)
        self.assertIn('[o site](https://a.b/c)', corpo)
        self.assertIn('[a seção](#a)', corpo)
        self.assertIn('[a raiz](/README.md)', corpo)


if __name__ == '__main__':
    unittest.main()
