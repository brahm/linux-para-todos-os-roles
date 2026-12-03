#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD

"""Confere os workflows do GitHub Actions deste repositório.

Uso: scripts/conferir-workflows.py [ARQUIVO...]

Sem argumentos, confere todos os arquivos de .github/workflows e os
action.yml de .github/actions. Para cada um:

  1. o arquivo é YAML válido e tem a forma mínima de um workflow: os
     gatilhos em `on` e pelo menos um job (D-018);
  2. toda action de fora está fixada pelo SHA completo do commit, e toda
     imagem de contêiner pelo digest (D-010). Uma tag como `v5` pode ser
     movida por quem controla a action; o SHA de 40 letras não.

Sai com 0 quando está tudo certo e com 1 quando acha um problema, depois de
listar todos. Roda no CI e no scripts/check-all.sh. Precisa do PyYAML.
"""

# O atalho fica numa linha só para o registro dos atalhos enxergá-lo (L-004).
# shortcut: confere a sintaxe do YAML e a forma mínima e não o esquema inteiro do GitHub Actions, trocar pelo actionlint quando um erro de esquema passar por aqui e só aparecer no GitHub

import pathlib
import re
import sys

try:
    import yaml
except ImportError:
    sys.exit('conferir-workflows: falta o PyYAML (no Debian e no Ubuntu: sudo apt install python3-yaml)')

RAIZ = pathlib.Path(__file__).resolve().parent.parent

# `dono/repositorio`, com um caminho opcional, fixado por um SHA de commit
# completo. O SHA-1 tem 40 letras; o de 64 fica aceito para as actions que
# um dia morarem num repositório SHA-256, como este.
ACTION_FIXADA = re.compile(r'^[\w.-]+/[\w.-]+(/[^@\s]+)?@([0-9a-f]{40}|[0-9a-f]{64})$')
IMAGEM_FIXADA = re.compile(r'^docker://[^@\s]+@sha256:[0-9a-f]{64}$')


def usos(no):
    """Todo valor de uma chave `uses`, em qualquer nível do documento."""
    if isinstance(no, dict):
        for chave, valor in no.items():
            if chave == 'uses':
                yield valor
            else:
                yield from usos(valor)
    elif isinstance(no, list):
        for item in no:
            yield from usos(item)


def problema_do_uso(uso):
    """O que há de errado com um valor de `uses`, ou None quando está fixado."""
    if not isinstance(uso, str):
        return f'`uses` deveria ser um texto, e é {uso!r}'
    # Uma action ou um workflow deste repositório já anda junto com o commit.
    if uso.startswith('./'):
        return None
    if uso.startswith('docker://'):
        return None if IMAGEM_FIXADA.match(uso) else f'a imagem `{uso}` não está fixada pelo digest (@sha256:...)'
    if ACTION_FIXADA.match(uso):
        return None
    return f'a action `{uso}` não está fixada pelo SHA completo do commit'


def problemas_do_texto(texto, e_workflow=True):
    """Os problemas de um arquivo, dado o texto dele. Lista vazia: tudo certo."""
    try:
        documento = yaml.safe_load(texto)
    except yaml.YAMLError as erro:
        return [f'YAML inválido: {" ".join(str(erro).split())}']
    if not isinstance(documento, dict):
        return ['o arquivo não é um mapa de chaves e valores']
    problemas = []
    if e_workflow:
        # O YAML 1.1 lê a chave `on` sem aspas como o booleano verdadeiro.
        if 'on' not in documento and True not in documento:
            problemas.append('falta a chave `on`, com os gatilhos do workflow')
        jobs = documento.get('jobs')
        if not isinstance(jobs, dict) or not jobs:
            problemas.append('falta a chave `jobs`, com pelo menos um job')
        else:
            for nome, job in jobs.items():
                if not isinstance(job, dict) or not ('runs-on' in job or 'uses' in job):
                    problemas.append(f'o job `{nome}` não tem `runs-on` nem `uses`')
    problemas += [p for p in map(problema_do_uso, usos(documento)) if p]
    return problemas


def arquivos_do_repositorio():
    """Os workflows e as actions locais, na ordem do nome."""
    github = RAIZ / '.github'
    workflows = [p for p in (github / 'workflows').glob('*') if p.suffix in ('.yml', '.yaml')]
    actions = [p for p in (github / 'actions').rglob('action.y*ml')]
    return sorted(workflows), sorted(actions)


def main(argumentos):
    if argumentos:
        workflows, actions = [pathlib.Path(a) for a in argumentos], []
    else:
        workflows, actions = arquivos_do_repositorio()
        if not workflows:
            sys.exit('conferir-workflows: não achei nenhum workflow em .github/workflows')
    total = 0
    for arquivo, e_workflow in [(w, True) for w in workflows] + [(a, False) for a in actions]:
        try:
            texto = arquivo.read_text(encoding='utf-8')
        except (OSError, UnicodeDecodeError) as erro:
            problemas = [f'não consegui ler: {erro}']
        else:
            problemas = problemas_do_texto(texto, e_workflow)
        for problema in problemas:
            print(f'{arquivo}: {problema}', file=sys.stderr)
        total += len(problemas)
    if total:
        sys.exit(1)
    print(f'{len(workflows) + len(actions)} arquivos conferidos: YAML válido e actions fixadas por SHA')


if __name__ == '__main__':
    main(sys.argv[1:])
