# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

"""Testes de dois ajustes do projeto em scripts do Project Kit.

O `check-evidence.py` não via os testes de unidade do Rust, que ficam no
`mod testes` do próprio arquivo de `src/` (B-020). O `kit.py decide`
procurava as tabelas do `docs/decisions.md` pelos títulos em inglês, e
as deste projeto se chamam "Em vigor" e "Substituídas" (B-021); desde o
kit 2.0.6 ele as acha pelas marcas `<!-- decisions: ... -->`. Os dois
scripts são do kit: o ajuste que falta no kit está listado em
`docs/brain/kit.md`, para a próxima atualização não o perder.

Cada teste roda o script numa cópia de `docs/` e `scripts/`, para não
mexer nos registros do repositório.
"""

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


if __name__ == '__main__':
    unittest.main()
