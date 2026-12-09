#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
"""Builds the progress dashboard of the project from files of the repository.

Usage: scripts/dashboard.py [--out FILE] [--artifact FILE] [--record]
                            [--check] [--date YYYY-MM-DD] [--no-prs]

  --out FILE       write the page as a whole HTML document (a website)
  --artifact FILE  write it as a fragment without <html>, <head> and
                   <body>, the form a hosted page such as a claude.ai
                   Artifact is published in
  --record         add or replace today's row of docs/dashboard/history.tsv,
                   log what changed status since the last record in
                   changes.tsv, and renew snapshot.tsv
  --check          only check that the sources agree, and write nothing
  --date           the day the page is generated for (default: today in
                   the time zone of config.toml); for tests
  --no-prs         do not ask GitHub for the pull requests; read the
                   merged pull requests of the local git history instead

Every number on the page is read from a file of the repository:

  docs/dashboard/config.toml    title, repository, language, tracks
  docs/inventory/<track>.tsv    the items, their scope, status and phase
  docs/roadmap.md               the phases and their estimates in days
  docs/dashboard/phases.tsv     which phases started and ended
  docs/dashboard/forecast.tsv   the estimate of the plan, in days
  docs/dashboard/history.tsv    one row per day the dashboard was recorded
  docs/dashboard/snapshot.tsv   the status of everything at the last record
  docs/dashboard/changes.tsv    what changed status between two records
  docs/backlog/deferred.tsv     what was left undone
  docs/decisions.md             the decisions assumed by an agent that the
                                owner has not confirmed yet
  docs/dashboard/sessions.tsv   how the agent worked in each session
                                (scripts/sessions.py, run by a hook)
  `shortcut:` comments          the deliberate shortcuts in the code
  docs/security/*.tsv           the security audits and the open findings
                                (scripts/security.py)
  docs/dashboard/reviews.tsv    the code reviews, local and of the pull
                                requests (scripts/review.py record)

The recent pull requests come from GitHub (`gh api search/issues`), or
from the merged pull requests of the git history when `gh` cannot answer. How the numbers
are worked out is in docs/dashboard/README.md. Needs Python 3.11 or later.
"""
import argparse
import collections
import csv
import datetime
import html
import json
import math
import pathlib
import re
import subprocess
import sys
import tomllib
import zoneinfo

ROOT = pathlib.Path(__file__).resolve().parent.parent
HERE = ROOT / 'docs' / 'dashboard'

# The states of an item in scope, in the order the bars stack them. `done`
# is the only one that counts as finished.
STATES = ['done', 'review', 'partial', 'started', 'missing']
STATUS_TO_STATE = {'Partial': 'partial', 'Started': 'started', 'Missing': 'missing'}
PHASE_STATUSES = ['not-started', 'in-progress', 'done']
HISTORY_COLUMNS = ['date', 'in_scope', *STATES, 'backlog_open', 'forecast']

# The words of the page, per language. Add a language by copying a block.
LABELS = {
    'en': {
        'done': 'Done', 'review': 'Done, to review', 'partial': 'Partial', 'started': 'Started',
        'missing': 'Missing', 'out': 'Out of scope', 'na': 'Not applicable',
        'not-started': 'Not started', 'in-progress': 'In progress', 'phase-done': 'Done',
        'lead': '<b>{done} of {scope} items</b> of {target} are done, {pct}% of the scope.',
        'current': 'Phase in progress: {phases}.', 'no-current': 'No phase in progress.',
        'fc-lead': 'The forecast is <b>{date}</b>, {slip}.',
        'fc-same': 'the same as the plan', 'fc-later': '{n} days later than the plan',
        'fc-earlier': '{n} days earlier than the plan',
        'stamp': 'Generated on {date} from commit <code>{commit}</code>.',
        'k-done': 'Items done', 'k-backlog': 'Backlog open', 'k-forecast': 'Forecast',
        'k-phase': 'Phases done', 'k-since': '{n:+d} since {date}',
        'tracks': 'By track', 'phases': 'Phases', 'phase': 'Phase', 'delivers': 'What it delivers',
        'status': 'Status', 'days': 'Days', 'progress': 'Progress', 'dates': 'Dates',
        'just-done': 'What was just done', 'changes': 'Changes of status since the last records',
        'no-changes': 'No change of status recorded yet.', 'prs': 'Recent pull requests',
        'prs-from': 'from {source}', 'no-prs': 'No pull request found.',
        'next': 'What comes next', 'to-do': 'Items still to do', 'backlog-back': 'Backlog items that come back here',
        'nothing-next': 'Every phase is done.',
        'backlog': 'Backlog: what was left undone', 'backlog-open': 'Open items',
        'no-backlog': 'Nothing open.', 'item': 'Item', 'reason': 'Reason', 'from-to': 'From, to',
        'assumed': 'Decisions waiting for the owner', 'decision': 'Decision', 'date': 'Date',
        'assumed-note': 'Settled by an agent because nothing said otherwise. Each one stands until the owner confirms it or replaces it.',
        'forecast': 'Forecast', 'fc-plan': 'Plan of {date}: {low} to {high}, likely {likely}.',
        'fc-now': 'Today: {low} to {high}, likely {likely}. {left}% of the estimated work is left.',
        'fc-note': 'A forecast, not a commitment: phases done count whole, phases in progress count by their share of items done.',
        'history': 'History', 'history-note': 'Items done on each recorded day.',
        'items': 'Every item', 'all': 'All', 'search': 'Search', 'of': 'of', 'track': 'Track',
        'area': 'Area', 'id': 'Id', 'no-js': 'The list needs JavaScript. The same data is in docs/inventory.',
        'sources': 'Sources: <code>docs/inventory</code>, <code>docs/roadmap.md</code>, <code>docs/backlog</code> and <code>docs/dashboard</code>. Generated by <code>scripts/dashboard.py</code>.',
        'b-open': 'open', 'b-done': 'done', 'b-dropped': 'dropped',
        'new': 'new', 'kind-item': 'item', 'kind-phase': 'phase', 'kind-backlog': 'backlog',
        'months': ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August',
                   'September', 'October', 'November', 'December'],
        'need': 'Needs you', 'need-none': 'Nothing waits for the maker.', 'sections': 'Sections',
        'need-review': 'The last review left {n} critical or high finding(s) open: the merge waits until they are fixed.',
        'need-security': '{n} confirmed critical or high security finding(s) open.',
        'w-activity': 'Activity', 'w-activity-sub': 'Agent time per day, last 12 weeks',
        'w-active-days': 'Active days', 'w-of-days': '{p}% of the last {n} days', 'w-streak': 'Streak',
        'w-streak-n': 'days in a row up to today', 'w-busiest': 'Busiest day', 'w-longest': 'Longest session',
        'w-avg-c': 'Average per session',
        'w-title': 'How the agent worked', 'w-sub': 'last {n} days',
        'w-sessions': 'Sessions', 'w-active': '{n} active days, a streak of {s}',
        'w-time': 'Agent time', 'w-avg': 'average {m} min a session', 'w-tokens': 'Tokens',
        'w-out': 'output {o}, {t} turns', 'w-reuse': 'Code reuse', 'w-reuse-n': '{r} functions reused, {n} new',
        'w-cost': 'API-equivalent value', 'w-cost-n': 'not billed on Pro and Max plans',
        'w-tests': 'Tests after the last change', 'w-tests-none': 'no test run recorded',
        'w-per-day': 'Agent time per day', 'w-peak': 'peak: {m} min', 'w-latest': 'Latest sessions',
        'w-started': 'Started', 'w-task': 'Task', 'w-time-c': 'Time', 'w-reuse-c': 'Reuse',
        'w-tests-c': 'Tests', 'w-none': 'No session recorded yet. Claude Code and Codex record one at the end of every turn.',
        'w-note': 'Recorded at the end of each Claude Code and Codex session (docs/dashboard/sessions.tsv). Other agents do not appear here, but their shortcuts are in the ledger below.',
        't-pass': '{n} passed', 't-fail': '{n} failed', 't-stale': 'no test since the change', 't-none': 'not run',
        'd-title': 'Deliberate shortcuts', 'd-lead': '<b>{n} shortcuts</b> marked <code>shortcut:</code> in the code.',
        'd-missing': ' <b class="bad">{n} without a trigger</b> to revisit them.',
        'd-none': 'No shortcut in the code.', 'd-where': 'Where', 'd-what': 'What was simplified',
        'd-when': 'When to revisit', 'd-no-trigger': 'no trigger',
        'theme': 'Theme', 'theme-auto': 'automatic', 'theme-light': 'light', 'theme-dark': 'dark',
        'credits': 'The look of this page, its session metrics, code reuse and the ledger of shortcuts adapt <a href="https://github.com/DietrichGebert/ponytail">ponytail</a> by Dietrich Gebert (MIT licence).',
        'r-title': 'Code review', 'r-sub': 'last {n} days',
        'r-lead': 'Each pull request is reviewed twice: by the agent before it opens it, and by the CI before the merge. Every review counts the files it should read and the ones it read.',
        'r-count': 'Reviews', 'r-count-n': '{ci} in the CI, {local} by the agent',
        'r-cov': 'Average coverage', 'r-cov-n': 'files reviewed of those planned',
        'r-open': 'Critical or high open', 'r-open-n': 'in the last review; they block the merge',
        'r-use': 'Findings acted on', 'r-use-n': 'fixed or deferred, of those settled by the agent',
        'r-beh': 'Behaviour changes', 'r-beh-n': 'workflows that work differently, even when intended',
        'r-by-sev': 'Findings by severity', 'r-outcome': 'What became of them', 'r-per-week': 'Findings per week',
        'r-by-cat': 'By category', 'r-cat': 'Category', 'r-total': 'Total', 'r-share': 'Share',
        'r-latest': 'Latest reviews', 'r-pr': 'Pull request', 'r-where': 'Where', 'r-files': 'Files',
        'r-cov-c': 'Coverage', 'r-beh-c': 'Behaviour', 'r-verdict': 'Verdict',
        'r-ci': 'CI', 'r-local': 'Agent', 'r-blocked': 'blocked', 'r-notes': 'passed, with points',
        'r-pass': 'passed', 'r-fixed-all': 'fixed',
        'o-fixed': 'Fixed', 'o-deferred': 'Deferred to the backlog', 'o-dismissed': 'Dismissed (false positive)',
        'o-open': 'Open',
        'c-bug': 'Bug', 'c-security': 'Security', 'c-performance': 'Performance', 'c-maintainability': 'Maintainability',
        'c-test': 'Test', 'c-style': 'Style', 'c-documentation': 'Documentation', 'c-other': 'Other',
        'r-none': 'No review recorded yet. The agent records one before each pull request (scripts/review.py record).',
        'r-note': 'C·H·M·L = critical, high, medium and low findings. Source: docs/dashboard/reviews.tsv.',
        'credits-review': 'The code review and its metrics adapt <a href="https://github.com/alibaba/open-code-review">open-code-review</a> by Alibaba (Apache License 2.0).',
        's-title': 'Security', 's-sub': 'the audit of each phase and the review of each change',
        's-kpi': 'Security', 's-kpi-open': '{n} {sev} open', 's-kpi-none': 'nothing open',
        's-kpi-note': '{nv} to validate · audited {d} days ago', 's-kpi-never': 'no audit yet',
        's-open': 'Confirmed findings open', 's-nv': 'To validate', 's-nv-note': 'suspicions, with the fact left to check',
        's-fixed': 'Fixed', 's-fix-time': 'average time to fix: {n} days', 's-cov': 'Coverage of the last audit',
        's-cov-note': 'attack points checked', 's-last': 'Last audit', 's-last-note': '{profile}, {moment} · {c} commits since',
        's-never': 'No full audit yet. It runs when a phase closes.', 's-by-sev': 'Open, by severity',
        's-open-list': 'Open findings', 's-class': 'Attack class', 's-sev': 'Severity', 's-backlog': 'Backlog row',
        's-found': 'Found', 's-audits': 'Audits', 's-when': 'When', 's-profile': 'Depth', 's-scope': 'Reach',
        's-cov-c': 'Coverage', 's-conf-c': 'Confirmed', 's-nv-c': 'To validate', 's-rej-c': 'Rejected',
        's-report': 'Report', 's-open-report': 'Open the report',
        's-prs': 'In the pull requests', 's-prs-text': '{n} security findings in the last 30 days: {f} fixed before the merge, {nv} to validate.',
        's-prs-none': 'No security finding in a pull request in the last 30 days.',
        's-none': 'Nothing open.',
        's-note': 'Only the class, the place and the severity are shown: the full account of each finding stays outside the repository, so that a flaw is not exposed before it is fixed.',
        'sev-critical': 'Critical', 'sev-high': 'High', 'sev-medium': 'Medium', 'sev-low': 'Low', 'sev-info': 'Info',
        'sev-nv': 'To validate', 'sev-word': {'critical': 'critical', 'high': 'high', 'medium': 'medium', 'low': 'low', 'info': 'info'},
        'p-quick': 'Quick', 'p-standard': 'Standard', 'p-deep': 'Deep',
        'sc-full': 'Whole repository', 'sc-changes': 'Changes since the last', 'sc-paths': 'Named paths',
        'm-adoption': 'Kit adopted', 'm-asked': 'Asked', 'm-phase': 'Close of {p}',
        'a-complete': 'Complete', 'a-incomplete': 'Incomplete',
        'credits-security': 'The security audit adapts <a href="https://github.com/cloudflare/security-audit-skill">security-audit</a> by Cloudflare (MIT licence).',
        'credits-skills': 'The interview of the maker, the prototype, the diagnosis of bugs and the setup wizard adapt <a href="https://github.com/mattpocock/skills">mattpocock/skills</a> by Matt Pocock (MIT licence); the pass on the prose the agent writes adapts <a href="https://github.com/blader/humanizer">humanizer</a> by Siqi Chen (MIT licence).',
        'credits-kit': 'Made from <a href="https://github.com/brahm/project-kit">Project Kit</a>, conceived by <a href="https://github.com/brahm">Wagner Brahm</a>.',
        'long-date': '{d} {month} {y}', 'decimal': '.', 'html-lang': 'en',
    },
    'pt-BR': {
        'done': 'Pronto', 'review': 'Pronto, a rever', 'partial': 'Parcial', 'started': 'Iniciado',
        'missing': 'Falta', 'out': 'Fora do escopo', 'na': 'Não se aplica',
        'not-started': 'Não iniciada', 'in-progress': 'Em andamento', 'phase-done': 'Concluída',
        'lead': '<b>{done} dos {scope} itens</b> de {target} estão prontos, {pct}% do escopo.',
        'current': 'Fase em andamento: {phases}.', 'no-current': 'Nenhuma fase em andamento.',
        'fc-lead': 'A previsão é <b>{date}</b>, {slip}.',
        'fc-same': 'igual à do plano', 'fc-later': '{n} dias depois do plano',
        'fc-earlier': '{n} dias antes do plano',
        'stamp': 'Gerado em {date} a partir do commit <code>{commit}</code>.',
        'k-done': 'Itens prontos', 'k-backlog': 'Pendências abertas', 'k-forecast': 'Previsão',
        'k-phase': 'Fases concluídas', 'k-since': '{n:+d} desde {date}',
        'tracks': 'Por frente', 'phases': 'Fases', 'phase': 'Fase', 'delivers': 'O que entrega',
        'status': 'Situação', 'days': 'Dias', 'progress': 'Andamento', 'dates': 'Datas',
        'just-done': 'Acabou de ser feito', 'changes': 'Mudanças de situação nos últimos registros',
        'no-changes': 'Nenhuma mudança de situação registrada ainda.', 'prs': 'Pull requests recentes',
        'prs-from': 'do {source}', 'no-prs': 'Nenhum pull request encontrado.',
        'next': 'A seguir', 'to-do': 'Itens a fazer', 'backlog-back': 'Pendências que voltam nesta fase',
        'nothing-next': 'Todas as fases estão concluídas.',
        'backlog': 'Pendências: o que ficou sem fazer', 'backlog-open': 'Itens abertos',
        'no-backlog': 'Nada aberto.', 'item': 'Item', 'reason': 'Motivo', 'from-to': 'De, para',
        'assumed': 'Decisões aguardando o dono', 'decision': 'Decisão', 'date': 'Data',
        'assumed-note': 'Tomadas por um agente porque nada dizia o contrário. Cada uma vale até o dono confirmar ou substituir.',
        'forecast': 'Previsão', 'fc-plan': 'Plano de {date}: de {low} a {high}, provável {likely}.',
        'fc-now': 'Hoje: de {low} a {high}, provável {likely}. Faltam {left}% do trabalho estimado.',
        'fc-note': 'Uma estimativa, não um compromisso: fases concluídas contam inteiras, fases em andamento contam pela parte dos itens prontos.',
        'history': 'Histórico', 'history-note': 'Itens prontos em cada dia registrado.',
        'items': 'Todos os itens', 'all': 'Todos', 'search': 'Buscar', 'of': 'de', 'track': 'Frente',
        'area': 'Área', 'id': 'Id', 'no-js': 'A lista precisa de JavaScript. Os mesmos dados estão em docs/inventory.',
        'sources': 'Fontes: <code>docs/inventory</code>, <code>docs/roadmap.md</code>, <code>docs/backlog</code> e <code>docs/dashboard</code>. Gerado por <code>scripts/dashboard.py</code>.',
        'b-open': 'aberta', 'b-done': 'feita', 'b-dropped': 'descartada',
        'new': 'novo', 'kind-item': 'item', 'kind-phase': 'fase', 'kind-backlog': 'pendência',
        'months': ['janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho', 'julho', 'agosto',
                   'setembro', 'outubro', 'novembro', 'dezembro'],
        'need': 'Precisa de você', 'need-none': 'Nada espera pelo maker.', 'sections': 'Seções',
        'need-review': 'A última revisão deixou {n} achado(s) crítico(s) ou alto(s) em aberto: o merge espera a correção.',
        'need-security': '{n} achado(s) de segurança crítico(s) ou alto(s) confirmado(s) em aberto.',
        'w-activity': 'Atividade', 'w-activity-sub': 'Tempo do agente por dia, últimas 12 semanas',
        'w-active-days': 'Dias ativos', 'w-of-days': '{p}% dos últimos {n} dias', 'w-streak': 'Sequência',
        'w-streak-n': 'dias seguidos até hoje', 'w-busiest': 'Dia mais longo', 'w-longest': 'Sessão mais longa',
        'w-avg-c': 'Média por sessão',
        'w-title': 'Como o agente trabalhou', 'w-sub': 'últimos {n} dias',
        'w-sessions': 'Sessões', 'w-active': '{n} dias ativos, sequência de {s}',
        'w-time': 'Tempo do agente', 'w-avg': 'média de {m} min por sessão', 'w-tokens': 'Tokens',
        'w-out': 'saída {o}, {t} turnos', 'w-reuse': 'Reuso de código', 'w-reuse-n': '{r} funções reusadas, {n} novas',
        'w-cost': 'Valor equivalente na API', 'w-cost-n': 'não cobrado nos planos Pro e Max',
        'w-tests': 'Testes após a última mudança', 'w-tests-none': 'nenhum teste registrado',
        'w-per-day': 'Tempo do agente por dia', 'w-peak': 'pico: {m} min', 'w-latest': 'Últimas sessões',
        'w-started': 'Início', 'w-task': 'Tarefa', 'w-time-c': 'Tempo', 'w-reuse-c': 'Reuso',
        'w-tests-c': 'Testes', 'w-none': 'Nenhuma sessão registrada ainda. O Claude Code e o Codex registram uma ao fim de cada turno.',
        'w-note': 'Registrado ao fim de cada sessão do Claude Code e do Codex (docs/dashboard/sessions.tsv). Outros agentes não aparecem aqui, mas seus atalhos estão na lista abaixo.',
        't-pass': '{n} passaram', 't-fail': '{n} falharam', 't-stale': 'sem teste após a mudança', 't-none': 'não rodou',
        'd-title': 'Atalhos deliberados', 'd-lead': '<b>{n} atalhos</b> marcados com <code>shortcut:</code> no código.',
        'd-missing': ' <b class="bad">{n} sem gatilho</b> para revisar.',
        'd-none': 'Nenhum atalho no código.', 'd-where': 'Onde', 'd-what': 'O que foi simplificado',
        'd-when': 'Quando revisar', 'd-no-trigger': 'sem gatilho',
        'theme': 'Tema', 'theme-auto': 'automático', 'theme-light': 'claro', 'theme-dark': 'escuro',
        'credits': 'O visual deste painel, as métricas de sessão, o reuso de código e a lista de atalhos adaptam o <a href="https://github.com/DietrichGebert/ponytail">ponytail</a>, de Dietrich Gebert (licença MIT).',
        'r-title': 'Revisão de código', 'r-sub': 'últimos {n} dias',
        'r-lead': 'Cada pull request é revisado duas vezes: pelo agente antes de abri-lo e pelo CI antes do merge. Toda revisão conta os arquivos que deveria ler e os que leu de fato.',
        'r-count': 'Revisões', 'r-count-n': '{ci} no CI, {local} pelo agente',
        'r-cov': 'Cobertura média', 'r-cov-n': 'arquivos revisados sobre os previstos',
        'r-open': 'Críticos ou altos em aberto', 'r-open-n': 'na última revisão; bloqueiam o merge',
        'r-use': 'Aproveitamento dos achados', 'r-use-n': 'corrigidos ou adiados, sobre os resolvidos pelo agente',
        'r-beh': 'Mudanças de comportamento', 'r-beh-n': 'fluxos que mudaram, mesmo os intencionais',
        'r-by-sev': 'Achados por severidade', 'r-outcome': 'O que aconteceu com eles', 'r-per-week': 'Achados por semana',
        'r-by-cat': 'Por categoria', 'r-cat': 'Categoria', 'r-total': 'Total', 'r-share': 'Parcela',
        'r-latest': 'Últimas revisões', 'r-pr': 'Pull request', 'r-where': 'Onde', 'r-files': 'Arquivos',
        'r-cov-c': 'Cobertura', 'r-beh-c': 'Comport.', 'r-verdict': 'Veredito',
        'r-ci': 'CI', 'r-local': 'Agente', 'r-blocked': 'bloqueado', 'r-notes': 'aprovado, com pontos',
        'r-pass': 'aprovado', 'r-fixed-all': 'corrigido',
        'o-fixed': 'Corrigidos', 'o-deferred': 'Adiados ao backlog', 'o-dismissed': 'Descartados (falso positivo)',
        'o-open': 'Abertos',
        'c-bug': 'Bug', 'c-security': 'Segurança', 'c-performance': 'Desempenho', 'c-maintainability': 'Manutenção',
        'c-test': 'Teste', 'c-style': 'Estilo', 'c-documentation': 'Documentação', 'c-other': 'Outro',
        'r-none': 'Nenhuma revisão registrada ainda. O agente registra uma antes de cada pull request (scripts/review.py record).',
        'r-note': 'C·A·M·B = achados críticos, altos, médios e baixos. Fonte: docs/dashboard/reviews.tsv.',
        'credits-review': 'A revisão de código e suas métricas adaptam o <a href="https://github.com/alibaba/open-code-review">open-code-review</a>, da Alibaba (licença Apache 2.0).',
        's-title': 'Segurança', 's-sub': 'auditoria de cada fase e revisão de cada mudança',
        's-kpi': 'Segurança', 's-kpi-open': '{n} {sev} aberto', 's-kpi-none': 'nada aberto',
        's-kpi-note': '{nv} a confirmar · auditado há {d} dias', 's-kpi-never': 'nenhuma auditoria ainda',
        's-open': 'Achados confirmados abertos', 's-nv': 'A confirmar', 's-nv-note': 'suspeitas com o fato que falta checar',
        's-fixed': 'Corrigidos', 's-fix-time': 'tempo médio até corrigir: {n} dias', 's-cov': 'Cobertura da última auditoria',
        's-cov-note': 'pontos de ataque verificados', 's-last': 'Última auditoria', 's-last-note': '{profile}, {moment} · {c} commits depois',
        's-never': 'Nenhuma auditoria completa ainda. Ela roda ao fechar uma fase.', 's-by-sev': 'Abertos por gravidade',
        's-open-list': 'Achados abertos', 's-class': 'Classe de ataque', 's-sev': 'Gravidade', 's-backlog': 'Pendência',
        's-found': 'Encontrado', 's-audits': 'Auditorias', 's-when': 'Quando', 's-profile': 'Profundidade', 's-scope': 'Alcance',
        's-cov-c': 'Cobertura', 's-conf-c': 'Confirmados', 's-nv-c': 'A confirmar', 's-rej-c': 'Descartados',
        's-report': 'Relatório', 's-open-report': 'Abrir o relatório',
        's-prs': 'Nos pull requests', 's-prs-text': '{n} achados de segurança nos últimos 30 dias: {f} corrigidos antes do merge, {nv} a confirmar.',
        's-prs-none': 'Nenhum achado de segurança em pull request nos últimos 30 dias.',
        's-none': 'Nada aberto.',
        's-note': 'Só aparecem a classe, o lugar e a gravidade: o relato completo de cada achado fica fora do repositório, para não expor uma falha antes de corrigida.',
        'sev-critical': 'Crítico', 'sev-high': 'Alto', 'sev-medium': 'Médio', 'sev-low': 'Baixo', 'sev-info': 'Informativo',
        'sev-nv': 'A confirmar', 'sev-word': {'critical': 'crítico', 'high': 'alto', 'medium': 'médio', 'low': 'baixo', 'info': 'informativo'},
        'p-quick': 'Rápida', 'p-standard': 'Padrão', 'p-deep': 'Profunda',
        'sc-full': 'Repositório inteiro', 'sc-changes': 'Mudanças desde a anterior', 'sc-paths': 'Caminhos escolhidos',
        'm-adoption': 'Adoção do kit', 'm-asked': 'A pedido', 'm-phase': 'Fecho de {p}',
        'a-complete': 'Completa', 'a-incomplete': 'Incompleta',
        'credits-security': 'A auditoria de segurança adapta o <a href="https://github.com/cloudflare/security-audit-skill">security-audit</a>, da Cloudflare (licença MIT).',
        'credits-skills': 'A entrevista com o maker, o protótipo, o diagnóstico de bugs e o roteiro de configuração adaptam o <a href="https://github.com/mattpocock/skills">mattpocock/skills</a>, de Matt Pocock (licença MIT); a revisão dos textos que o agente escreve adapta o <a href="https://github.com/blader/humanizer">humanizer</a>, de Siqi Chen (licença MIT).',
        'credits-kit': 'Feito com o <a href="https://github.com/brahm/project-kit">Project Kit</a>, idealizado por <a href="https://github.com/brahm">Wagner Brahm</a>.',
        'long-date': '{d} de {month} de {y}', 'decimal': ',', 'html-lang': 'pt-BR',
    },
}


# ------------------------------------------------------------ the sources

def read_tsv(path):
    """The rows of a TSV file as dicts, without the `#` lines of its header."""
    with open(path, newline='', encoding='utf-8') as f:
        lines = [line for line in f if not line.startswith('#')]
    return list(csv.DictReader(lines, delimiter='\t', quoting=csv.QUOTE_NONE))


def write_tsv(path, columns, rows):
    """Rewrites a TSV file of docs/dashboard, keeping its `#` header lines."""
    head = [line for line in path.read_text(encoding='utf-8').splitlines(keepends=True)
            if line.startswith('#')]
    with open(path, 'w', newline='', encoding='utf-8') as f:
        f.writelines(head)
        w = csv.DictWriter(f, columns, delimiter='\t', quoting=csv.QUOTE_NONE, lineterminator='\n',
                           extrasaction='ignore')
        w.writeheader()
        w.writerows(rows)


def item_state(row):
    """The state of one inventory row: one of STATES, `out` or `na`.

    An item is `done` only when its status is Done and nothing asks for a
    second look (`review` is `-`); Done with a reason to review is
    `review`, which does not count as done.
    """
    scope = row['scope'].strip()
    if scope != 'In':
        return 'out' if scope.startswith('Out') else 'na'
    status = row['status'].strip()
    if status == 'Done':
        return 'done' if row['review'].strip() in ('', '-') else 'review'
    if status not in STATUS_TO_STATE:
        sys.exit(f'{row["id"]}: unknown status "{status}" for a row in scope')
    return STATUS_TO_STATE[status]


def load_items(tracks):
    """Every row of the inventory files named in config.toml, with its track and state."""
    rows = []
    for track in tracks:
        path = ROOT / 'docs' / 'inventory' / f'{track}.tsv'
        if not path.exists():
            sys.exit(f'{path.relative_to(ROOT)}: named in config.toml but missing')
        for row in read_tsv(path):
            rows.append(row | {'track': track, 'state': item_state(row)})
    ids = collections.Counter(r['id'] for r in rows)
    twice = sorted(i for i, n in ids.items() if n > 1)
    if twice:
        sys.exit(f'inventory ids used twice: {twice}')
    return rows


def load_phases(items):
    """The phases of the roadmap table, joined with their status and rows.

    The roadmap gives the id, the name, what the phase delivers and the
    estimate; phases.tsv gives the status, the dates and the track; the
    inventory gives the rows.
    """
    status = {r['phase']: r for r in read_tsv(HERE / 'phases.tsv')}
    row_re = re.compile(r'^\| \*\*([\w.-]+)\*\* (.+?) \| (.+) \| (\d+|-) \| (.+?) \|$')
    phases = []
    for line in (ROOT / 'docs' / 'roadmap.md').read_text(encoding='utf-8').splitlines():
        m = row_re.match(line.strip())
        if not m:
            continue
        pid, name, delivers, planned_rows, estimate = m.groups()
        st = status.get(pid)
        if st is None:
            sys.exit(f'docs/dashboard/phases.tsv has no row for phase {pid} of the roadmap')
        if st['status'] not in PHASE_STATUSES:
            sys.exit(f'phase {pid}: status must be one of {PHASE_STATUSES}')
        counts = collections.Counter(i['state'] for i in items if i['phase'] == pid)
        total = sum(counts[k] for k in STATES)
        if planned_rows != '-' and int(planned_rows) != total:
            print(f'warning: the roadmap gives {planned_rows} rows to {pid}, the inventory has {total}',
                  file=sys.stderr)
        days = estimate.strip()
        phases.append({
            'id': pid, 'name': name, 'delivers': delivers,
            'days': int(days) if days.isdigit() else None,
            'status': st['status'], 'started': st.get('started', '-'), 'ended': st.get('ended', '-'),
            'track': (st.get('track') or '-').strip() or '-', 'counts': counts, 'total': total,
        })
    if not phases:
        sys.exit('docs/roadmap.md: the table of phases was not found')
    unknown = set(status) - {p['id'] for p in phases}
    if unknown:
        sys.exit(f'docs/dashboard/phases.tsv names phases the roadmap does not have: {sorted(unknown)}')
    stray = sorted({i['phase'] for i in items} - {p['id'] for p in phases} - {'done', '-', ''})
    if stray:
        sys.exit(f'the inventory names phases the roadmap does not have: {stray}')
    return phases


def load_decisions():
    """The rows of the tables of docs/decisions.md: id, date, decision and status."""
    path = ROOT / 'docs' / 'decisions.md'
    if not path.exists():
        return []
    row_re = re.compile(r'^\| (D-\d{3,}) \| (.+?) \| (.+) \| (.+?) \|$')
    rows = []
    for line in path.read_text(encoding='utf-8').splitlines():
        m = row_re.match(line.strip())
        if m:
            rows.append(dict(zip(('id', 'date', 'decision', 'status'), m.groups())))
    return rows


def assumed_decisions():
    """The decisions an agent settled and the owner has not confirmed or replaced."""
    return [d for d in load_decisions() if 'assumed' in d['status'].lower()]


def load_prs(repo, use_github):
    """The pull requests changed most recently, newest first, and where they came from."""
    if repo and use_github:
        try:
            out = subprocess.run(
                ['gh', 'api', '-X', 'GET', 'search/issues', '-f', f'q=repo:{repo} is:pr',
                 '-f', 'sort=updated', '-f', 'order=desc', '-f', 'per_page=10'],
                capture_output=True, text=True, timeout=60, check=True).stdout
            rows = []
            for it in json.loads(out)['items']:
                merged = (it.get('pull_request') or {}).get('merged_at')
                state = 'merged' if merged else it['state']
                rows.append({'number': it['number'], 'title': it['title'], 'state': state,
                             'date': (merged or it['updated_at'])[:10], 'url': it['html_url']})
            if rows:
                return rows, 'GitHub'
        except (OSError, subprocess.SubprocessError, ValueError, KeyError) as e:
            print(f'warning: GitHub did not answer ({e}); reading the merged pull requests of git', file=sys.stderr)
    # The first-parent history of the branch: a merge commit ("Merge pull
    # request #N from ...", its title in the body), or a squashed or rebased
    # pull request ("Title (#N)").
    try:
        out = subprocess.run(['git', '-C', str(ROOT), 'log', '--first-parent', '-n', '300',
                              '--format=%cs%x09%s%x09%b%x00'],
                             capture_output=True, text=True, check=True).stdout
    except (OSError, subprocess.SubprocessError):
        return [], 'git'
    rows, seen = [], set()
    for entry in out.split('\0'):
        date, _, rest = entry.strip().partition('\t')
        subject, _, body = rest.partition('\t')
        merge = re.match(r'Merge pull request #(\d+) ', subject)
        squash = re.fullmatch(r'(.+) \(#(\d+)\)', subject.strip())
        if merge:
            number = int(merge.group(1))
            title = body.strip().splitlines()[0] if body.strip() else subject
        elif squash:
            number, title = int(squash.group(2)), squash.group(1)
        else:
            continue
        if number in seen:
            continue
        seen.add(number)
        url = f'https://github.com/{repo}/pull/{number}' if repo else ''
        rows.append({'number': number, 'title': title, 'state': 'merged', 'date': date, 'url': url})
    return rows[:10], 'git'


def forecast(phases, today):
    """The forecast, worked out from the plan and the progress.

    forecast.tsv says how many days the whole work takes: least, likely and
    most. The share still to do is measured in the estimated days of the
    phases: a phase that ended counts whole, a phase in progress counts by
    the share of its rows that are done, the others count nothing. Today's
    forecast is today plus that share of the plan's days.
    """
    plan = {r['key']: r['value'] for r in read_tsv(HERE / 'forecast.tsv')}
    base = datetime.date.fromisoformat(plan['baseline_date'])
    days = {k: int(plan[f'days_{k}']) for k in ('low', 'likely', 'high')}
    total = sum(p['days'] for p in phases if p['days'])
    earned = 0.0
    for p in phases:
        if not p['days']:
            continue
        if p['status'] == 'done':
            earned += p['days']
        elif p['status'] == 'in-progress' and p['total']:
            earned += p['days'] * p['counts']['done'] / p['total']
    left = 1 - earned / total if total else 1.0
    add = datetime.timedelta
    return {'base': base, 'left': left,
            'plan': {k: base + add(days=v) for k, v in days.items()},
            'now': {k: today + add(days=round(v * left)) for k, v in days.items()}}


def next_phases(phases):
    """The phases to work on next: the first not started of each track.

    Phases are taken in the order of the roadmap. Phases without a track
    (`-`) form one sequence of their own. A track only offers its next phase
    when every untracked phase before it is done, so a common base is
    finished before the tracks that depend on it start.
    """
    found, seen = [], set()
    for n, p in enumerate(phases):
        if p['status'] != 'not-started' or p['track'] in seen:
            continue
        before = [q for q in phases[:n] if q['track'] == '-' and q['status'] != 'done']
        if p['track'] != '-' and before:
            continue
        seen.add(p['track'])
        found.append(p)
    return found


def snapshot_now(items, phases, backlog):
    """The status of every item, phase and backlog row, keyed by kind and id."""
    snap = {('item', i['id']): i['state'] for i in items}
    snap.update({('phase', p['id']): p['status'] for p in phases})
    snap.update({('backlog', b['id']): b['status'] for b in backlog})
    return snap


def load_changes(snap, today):
    """The logged changes plus those since the last record (dated today).

    An empty snapshot is the first record: the starting point, with nothing
    counted as a change. Returns (all the changes, the ones still to record).
    """
    logged = read_tsv(HERE / 'changes.tsv')
    old = {(r['kind'], r['id']): r['state'] for r in read_tsv(HERE / 'snapshot.tsv')}
    pending = []
    if old:
        for (kind, key), state in sorted(snap.items()):
            before = old.get((kind, key), 'new')
            if before != state:
                pending.append({'date': today.isoformat(), 'kind': kind, 'id': key, 'from': before, 'to': state})
    return logged + pending, pending


# ---------------------------------------------------------------- the page

def esc(text):
    return html.escape(str(text), quote=True)


class Page:
    """Formats numbers, dates and words in the language of config.toml."""

    def __init__(self, lang):
        if lang not in LABELS:
            sys.exit(f'config.toml: language must be one of {sorted(LABELS)}')
        self.t = LABELS[lang]

    def __getitem__(self, key):
        return self.t[key]

    def num(self, value, digits=1):
        return f'{value:.{digits}f}'.replace('.', self.t['decimal'])

    def day(self, d):
        return self.t['long-date'].format(d=d.day, month=self.t['months'][d.month - 1], y=d.year)

    def state(self, s, kind='phase'):
        """The label of a status of an item, a phase or a backlog row."""
        if kind == 'backlog':
            return self.t.get('b-' + s, s)
        if kind == 'phase' and s == 'done':
            return self.t['phase-done']
        return self.t.get(s, s)


def bar(counts, labels):
    """A stacked bar of the states of a group of items."""
    total = sum(counts[k] for k in STATES) or 1
    segs = ''.join(f'<span class="seg s-{k}" style="width:{100 * counts[k] / total:.2f}%" '
                   f'title="{esc(labels[k])}: {counts[k]}"></span>' for k in STATES if counts[k])
    return f'<div class="bar" role="img" aria-label="{esc(legend_text(counts, labels))}">{segs}</div>'


def legend_text(counts, labels):
    return ', '.join(f'{labels[k]}: {counts[k]}' for k in STATES)


def legend(counts, labels):
    return '<ul class="legend">' + ''.join(
        f'<li><span class="key s-{k}"></span>{esc(labels[k])} <b>{counts[k]}</b></li>' for k in STATES) + '</ul>'


def spark(values, colour):
    """A small area line under a big number: the trend of the last records."""
    if len(values) < 2:
        return ''
    top, w, h = max(values) or 1, 300, 58
    step = w / (len(values) - 1)
    pts = [(n * step, h - 6 - v / top * (h - 16)) for n, v in enumerate(values)]
    line = _curve(pts)
    return (f'<svg class="spark" viewBox="0 0 {w} {h}" preserveAspectRatio="none" aria-hidden="true">'
            f'<path d="{line} L{w},{h} L0,{h} Z" fill="{colour}" fill-opacity=".14"/>'
            f'<path class="glow-line" d="{line}" fill="none" stroke="{colour}" stroke-width="4" stroke-opacity=".25" '
            f'vector-effect="non-scaling-stroke"/><path d="{line}" fill="none" stroke="{colour}" stroke-width="1.6" '
            'vector-effect="non-scaling-stroke"/></svg>')


def _curve(pts):
    """An SVG path that runs smoothly through the points."""
    d = f'M{pts[0][0]:.1f},{pts[0][1]:.1f}'
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        cx = (x0 + x1) / 2
        d += f' C{cx:.1f},{y0:.1f} {cx:.1f},{y1:.1f} {x1:.1f},{y1:.1f}'
    return d


def area(values, colour, ends, aria, h=200):
    """A large area chart, its first and last dates under it."""
    if len(values) < 2:
        return ''
    top, w = max(values) or 1, 1000
    step = w / (len(values) - 1)
    pts = [(n * step, h - 6 - v / top * (h - 16)) for n, v in enumerate(values)]
    line = _curve(pts)
    return (f'<svg class="area" viewBox="0 0 {w} {h}" preserveAspectRatio="none" role="img" aria-label="{esc(aria)}">'
            f'<line class="base" x1="0" x2="{w}" y1="{h - 6}" y2="{h - 6}"/>'
            f'<path d="{line} L{w},{h - 6} L0,{h - 6} Z" fill="{colour}" fill-opacity=".28"/>'
            f'<path class="glow" d="{line}" fill="none" stroke="{colour}" stroke-width="10" vector-effect="non-scaling-stroke"/>'
            f'<path d="{line}" fill="none" stroke="{colour}" stroke-width="2" vector-effect="non-scaling-stroke"/></svg>'
            f'<div class="spark-ends"><span>{esc(ends[0])}</span><span>{esc(ends[1])}</span></div>')


def card_kpi(label, value, note='', colour='var(--c1)', values=(), delta='', cls=''):
    """A big number in its own card: label, value, note, and the trend under it.

    The note is plain text and is escaped here, so that no caller has to: a
    date read from history.tsv reaches it (B-005). The value may hold markup
    (`<small>`), so the callers escape what they put in it."""
    d = ''
    if delta:
        d = f'<span class="delta {"down" if delta.startswith("-") else "up"}">{esc(delta)}</span>'
    return (f'<div class="card kpi" style="--k:{colour}"><div class="label">{label}</div>'
            f'<div class="value{cls}">{value}{d}</div>' + (f'<div class="note">{esc(note)}</div>' if note else '')
            + spark(list(values), colour) + '</div>')


def hexes(minutes_by_day, today, aria, weeks=12):
    """Agent time per day over the last weeks, one hexagon a day, a column a week."""
    first = today - datetime.timedelta(days=today.weekday() + 7 * (weeks - 1))
    top = max(minutes_by_day.values(), default=0) or 1
    r, cw, rh = 11, 19.3, 16.7
    cells = []
    for n in range((today - first).days + 1):
        d = first + datetime.timedelta(days=n)
        col, row = divmod(n, 7)
        cx, cy = 34 + col * cw + (cw / 2 if row % 2 else 0), 13 + row * rh
        pts = ' '.join(f'{cx + r * math.cos(math.pi / 6 + k * math.pi / 3):.1f},'
                       f'{cy + r * math.sin(math.pi / 6 + k * math.pi / 3):.1f}' for k in range(6))
        m = minutes_by_day.get(d, 0)
        level = min(4, int(5 * m / top)) if m else -1
        cls = 'cell-empty' if level < 0 else f'heat{level}'
        cells.append(f'<polygon class="{cls}" points="{pts}"><title>{d.isoformat()}: {round(m)} min</title></polygon>')
    w, h = 34 + weeks * cw + cw, 13 + 7 * rh
    return (f'<svg class="hexes" viewBox="0 0 {w:.0f} {h:.0f}" role="img" aria-label="{esc(aria)}">'
            + ''.join(cells) + '</svg>')


def fmt_tokens(t, n):
    return t.num(n / 1e6) + 'M' if n >= 1e6 else t.num(n / 1e3) + 'k' if n >= 1e3 else str(n)


def tests_label(t, value):
    kind, _, n = (value or 'none').partition(' ')
    return t['t-' + kind].format(n=n).strip() if 't-' + kind in t.t else value


def work_section(cfg, t, rows_in, marks, today, tz, days=30):
    """How the agent worked (docs/dashboard/sessions.tsv) and the ledger of shortcuts."""
    first = today - datetime.timedelta(days=days - 1)
    before = first - datetime.timedelta(days=days)
    rows, prev = [], []
    every = collections.Counter()            # agent minutes per day, every recorded day
    def num(row, key):               # 0 for an empty, '-' or broken value
        try:
            value = float(row.get(key) or 0)
        except ValueError:
            return 0.0
        return value if value == value and abs(value) != float('inf') else 0.0
    for r in rows_in:
        try:
            start = datetime.datetime.fromisoformat(r['started'].replace('Z', '+00:00')).astimezone(tz)
        except (KeyError, ValueError, AttributeError, TypeError):
            continue
        if start.date() <= today:
            every[start.date()] += num(r, 'agent_minutes')
        if first <= start.date() <= today:
            rows.append({**r, 'at': start})
        elif before <= start.date() < first:
            prev.append(r)
    rows.sort(key=lambda r: r['at'])
    o = [f'<section class="blk" id="dk-work"><h2>{t["w-title"]} <span class="dim small">{t["w-sub"].format(n=days)}</span></h2>']
    if not rows:
        o.append(f'<div class="card pad"><p class="dim">{t["w-none"]}</p></div>')
    else:
        per_day = collections.Counter()
        for r in rows:
            per_day[r['at'].date()] += num(r, 'agent_minutes')
        span = [first + datetime.timedelta(days=n) for n in range(days)]
        active = list(per_day)
        streak, d = 0, today if today in per_day else today - datetime.timedelta(days=1)
        while d in per_day:
            streak, d = streak + 1, d - datetime.timedelta(days=1)
        minutes = sum(num(r, 'agent_minutes') for r in rows)
        tokens = sum(int(num(r, 'tokens')) for r in rows)
        output = sum(int(num(r, 'output_tokens')) for r in rows)
        turns = sum(int(num(r, 'turns')) for r in rows)
        reused = sum(int(num(r, 'reused')) for r in rows)
        new = sum(int(num(r, 'new')) for r in rows)
        last_tests = next((r['tests'] for r in reversed(rows) if (r.get('tests') or 'none') != 'none'), 'none')
        def delta(now, then):                # against the 30 days before, when there were any
            return f'{round(100 * (now - then) / then):+d}%' if then else ''
        def daily(key):
            c = collections.Counter()
            for r in rows:
                c[r['at'].date()] += 1 if key is None else num(r, key)
            return [c.get(d, 0) for d in span]
        o.append('<div class="kpis">')
        o.append(card_kpi(t['w-sessions'], len(rows), t['w-active'].format(n=len(active), s=streak), 'var(--c1)',
                          daily(None), delta(len(rows), len(prev))))
        o.append(card_kpi(t['w-time'], f'{int(minutes // 60)}h {int(minutes % 60):02d}<small>min</small>',
                          t['w-avg'].format(m=round(minutes / len(rows))), 'var(--c2)', daily('agent_minutes'),
                          delta(minutes, sum(num(r, 'agent_minutes') for r in prev))))
        o.append(card_kpi(t['w-tokens'], esc(fmt_tokens(t, tokens)), t['w-out'].format(o=fmt_tokens(t, output), t=turns),
                          'var(--c3)', daily('tokens'), delta(tokens, sum(num(r, 'tokens') for r in prev))))
        share = round(100 * reused / (reused + new)) if reused + new >= 3 else None
        o.append(card_kpi(t['w-reuse'], '–' if share is None else f'{share}<small>%</small>',
                          t['w-reuse-n'].format(r=reused, n=new), 'var(--c4)', daily('reused')))
        if cfg.get('show_cost'):
            cost = sum(num(r, 'cost_usd') for r in rows)
            o.append(card_kpi(t['w-cost'], f'$ {t.num(cost, 2)}', t['w-cost-n'], 'var(--c5)', daily('cost_usd'),
                              delta(cost, sum(num(r, 'cost_usd') for r in prev))))
        kind = last_tests.split(' ')[0]
        o.append(card_kpi(t['w-tests'], esc(tests_label(t, last_tests)), '' if kind != 'none' else t['w-tests-none'],
                          'var(--ok)' if kind == 'pass' else 'var(--bad)' if kind == 'fail' else 'var(--c6)', (),
                          cls=' small ok' if kind == 'pass' else ' small bad' if kind == 'fail' else ' small'))
        o.append('</div>')
        o.append(f'<div class="card chart"><div class="label">{t["w-per-day"]}</div>'
                 f'<div class="big">{int(minutes // 60)}h {int(minutes % 60):02d}<small>min</small></div>'
                 + area([per_day.get(d, 0) for d in span], 'var(--c2)', (first.isoformat(), today.isoformat()),
                        t['w-per-day'] + ', ' + t['w-peak'].format(m=round(max(per_day.values())))) + '</div>')

        o.append(f'<div class="grid2"><div class="card list"><h3>{t["w-latest"]} <span class="dim">{len(rows)}</span></h3>'
                 f'<div class="scroll"><table><thead><tr><th>{t["w-task"]}</th><th class="n">{t["w-time-c"]}</th>'
                 f'<th class="n">{t["w-tokens"]}</th><th class="n">{t["w-reuse-c"]}</th><th>{t["w-tests-c"]}</th>'
                 '</tr></thead><tbody>')
        longest = max(num(r, 'agent_minutes') for r in rows) or 1
        for r in reversed(rows[-8:]):
            ru, nw = int(num(r, 'reused')), int(num(r, 'new'))
            kind = (r.get('tests') or 'none').split(' ')[0]
            pill = {'pass': 'pill done', 'fail': 'pill closed', 'stale': 'pill open'}.get(kind, 'pill')
            o.append(f'<tr><td class="wide"><b>{esc(r.get("task", "-"))}</b>'
                     f'<div class="sub">{r["at"]:%Y-%m-%d %H:%M} · {esc(r.get("agent", ""))} · {esc(r.get("model", ""))}</div>'
                     f'<div class="meter" style="width:{100 * num(r, "agent_minutes") / longest:.0f}%"></div></td>'
                     f'<td class="n">{round(num(r, "agent_minutes"))} min</td>'
                     f'<td class="n">{esc(fmt_tokens(t, int(num(r, "tokens"))))}</td>'
                     f'<td class="n">{"–" if ru + nw == 0 else f"{ru} / {ru + nw}"}</td>'
                     f'<td><span class="{pill}">{esc(tests_label(t, r.get("tests")))}</span></td></tr>')
        o.append('</tbody></table></div></div>')
        busiest = max(per_day, key=per_day.get)
        o.append(f'<div class="card pad"><h3>{t["w-activity"]}</h3><p class="dim small">{t["w-activity-sub"]}</p>'
                 + hexes(every, today, t['w-activity-sub'])
                 + f'<div class="heroes"><div><div class="label">{t["w-active-days"]}</div><div class="value">{len(active)}</div>'
                 f'<div class="note">{t["w-of-days"].format(p=round(100 * len(active) / days), n=days)}</div></div>'
                 f'<div><div class="label">{t["w-streak"]}</div><div class="value">{streak}</div>'
                 f'<div class="note">{t["w-streak-n"]}</div></div></div>'
                 f'<div class="fact"><span>{t["w-busiest"]}</span><b>{esc(busiest.isoformat())} · {round(per_day[busiest])} min</b></div>'
                 f'<div class="fact"><span>{t["w-longest"]}</span><b>{round(longest)} min</b></div>'
                 f'<div class="fact"><span>{t["w-avg-c"]}</span><b>{round(minutes / len(rows))} min</b></div></div></div>')
    o.append(f'<p class="dim small">{t["w-note"]}</p>')

    missing = sum(not s['trigger'] for s in marks)
    o.append(f'<div class="card list"><h3>{t["d-title"]} <span class="dim">{len(marks)}</span></h3>')
    if not marks:
        o.append(f'<p class="dim pad-x">{t["d-none"]}</p></div></section>')
        return '\n'.join(o)
    o.append('<p class="pad-x">' + t['d-lead'].format(n=len(marks)) + (t['d-missing'].format(n=missing) if missing else '') + '</p>')
    o.append(f'<div class="scroll"><table><thead><tr><th>{t["d-where"]}</th><th>{t["d-what"]}</th>'
             f'<th>{t["d-when"]}</th></tr></thead><tbody>')
    for s in sorted(marks, key=lambda s: (bool(s['trigger']), s['file'], s['line'])):
        when = esc(s['trigger']) if s['trigger'] else f'<span class="pill closed">{t["d-no-trigger"]}</span>'
        o.append(f'<tr><td class="id">{esc(s["file"])}:{s["line"]}</td><td class="wide">{esc(s["limit"])}</td>'
                 f'<td class="wide dim">{when}</td></tr>')
    o.append('</tbody></table></div></div></section>')
    return '\n'.join(o)


SEVERITIES = ['critical', 'high', 'medium', 'low', 'info']


def security_data(today):
    """The register of docs/security (scripts/security.py), with what the
    page needs: open findings by severity, fixes, the last audit."""
    import security
    s = security.summary()
    days = []
    for f in s['findings']:
        if f['status'] == 'fixed':
            try:
                closed = datetime.date.fromisoformat(f['closed'][:10])
                days.append((closed - datetime.date.fromisoformat(f['found'])).days)
            except ValueError:
                pass
    s['fixed'] = sum(f['status'] == 'fixed' for f in s['findings'])
    s['fix_days'] = round(sum(days) / len(days)) if days else None
    s['age'] = s['commits'] = None
    if s['last']:
        try:
            s['age'] = (today - datetime.date.fromisoformat(s['last']['date'])).days
        except ValueError:
            pass
        if re.fullmatch(r'[0-9a-f]{7,40}', s['last']['commit'] or ''):
            try:
                out = subprocess.run(['git', '-C', str(ROOT), 'rev-list', '--count', f'{s["last"]["commit"]}..HEAD'],
                                     capture_output=True, text=True)
                s['commits'] = int(out.stdout.strip()) if out.returncode == 0 else None
            except (OSError, ValueError):
                pass
    first = today - datetime.timedelta(days=29)
    s['prs'] = [f for f in s['findings'] if f['source'].startswith('PR') and f['found'] >= first.isoformat()]
    return s


def security_kpi(t, s):
    """The card of the top row: the worst open severity."""
    worst = next((sev for sev in SEVERITIES if s['severity'][sev]), None)
    if worst:
        value = (f'<div class="value{" bad" if worst in ("critical", "high") else ""}">{s["severity"][worst]} '
                 f'<small>{esc(t["s-kpi-open"].format(n="", sev=t["sev-word"][worst]).strip())}</small></div>')
    else:
        value = f'<div class="value ok small">{t["s-kpi-none"]}</div>'
    note = (t['s-kpi-note'].format(nv=s['needs_validation'], d=s['age']) if s['age'] is not None
            else t['s-kpi-never'])
    return (f'<div class="card kpi" style="--k:var(--c6)"><div class="label">{t["s-kpi"]}</div>{value}'
            f'<div class="note">{esc(note)}</div></div>')


def security_section(t, s):
    """Security: what is open, the audits, and the findings of the pull requests."""
    def moment(m):
        return t['m-phase'].format(p=m[6:]) if m.startswith('phase ') else t.t.get('m-' + m, m)
    def kpi(label, value, note='', cls=''):
        return (f'<div class="kpi"><div class="label">{label}</div><div class="value{cls}">{value}</div>'
                + (f'<div class="note">{esc(note)}</div>' if note else '') + '</div>')
    o = [f'<section class="blk" id="dk-sec"><h2>{t["s-title"]} <span class="dim small">{t["s-sub"]}</span></h2><div class="card pad">']
    confirmed = sum(s['severity'].values())
    worst = [f'{s["severity"][v]} {t["sev-word"][v]}' for v in SEVERITIES if s['severity'][v]]
    o.append('<div class="kpis inner">')
    o.append(kpi(t['s-open'], confirmed, ' · '.join(worst), ' bad' if s['severity']['critical'] + s['severity']['high'] else ''))
    o.append(kpi(t['s-nv'], s['needs_validation'], t['s-nv-note']))
    o.append(kpi(t['s-fixed'], s['fixed'], t['s-fix-time'].format(n=s['fix_days']) if s['fix_days'] is not None else '',
                 ' ok' if s['fixed'] else ''))
    last = s['last']
    if last:
        units = int(last['units']) if last['units'].isdigit() else 0
        covered = int(last['covered']) if last['covered'].isdigit() else 0
        share = f'{round(100 * covered / units)}%' if units else '–'
        o.append(kpi(t['s-cov'], f'{share} <small>{covered} / {units}</small>', t['s-cov-note']))
        note = t['s-last-note'].format(profile=t.t.get('p-' + last['profile'], last['profile']).lower(),
                                       moment=moment(last['moment'])[:1].lower() + moment(last['moment'])[1:], c=s['commits'])
        if s['commits'] is None:            # the commit is not in this clone
            note = note.split(' · ')[0]
        o.append(kpi(t['s-last'], t.day(datetime.date.fromisoformat(last['date'])), note, ' small'))
        if (last.get('report') or '').startswith('https://'):
            o[-1] = o[-1][:-len('</div>')] + f'<div class="note"><a href="{esc(last["report"])}">{t["s-open-report"]}</a></div></div>'
    o.append('</div>')
    if not last:
        o.append(f'<p class="dim">{t["s-never"]}</p>')
    if confirmed or s['needs_validation']:
        total = confirmed + s['needs_validation']
        segs = ''.join(f'<span class="seg s-{v}" style="width:{100 * s["severity"][v] / total:.2f}%" '
                       f'title="{esc(t["sev-" + v])}: {s["severity"][v]}"></span>' for v in SEVERITIES if s['severity'][v])
        if s['needs_validation']:
            segs += (f'<span class="seg s-nv" style="width:{100 * s["needs_validation"] / total:.2f}%" '
                     f'title="{esc(t["sev-nv"])}: {s["needs_validation"]}"></span>')
        aria = ', '.join(f'{t["sev-" + v]}: {s["severity"][v]}' for v in SEVERITIES) + f', {t["sev-nv"]}: {s["needs_validation"]}'
        o.append(f'<h3>{t["s-by-sev"]}</h3><div class="bar" role="img" aria-label="{esc(aria)}">{segs}</div>')
        o.append('<ul class="legend">' + ''.join(
            f'<li><span class="key s-{v}"></span>{esc(t["sev-" + v])} <b>{s["severity"][v]}</b></li>' for v in SEVERITIES)
            + f'<li><span class="key s-nv"></span>{esc(t["sev-nv"])} <b>{s["needs_validation"]}</b></li></ul>')
        rank = {v: n for n, v in enumerate(SEVERITIES + ['-'])}
        o.append(f'<h3>{t["s-open-list"]}</h3><div class="scroll"><table><thead><tr><th>{t["id"]}</th>'
                 f'<th>{t["s-class"]}</th><th>{t["s-sev"]}</th><th>{t["s-backlog"]}</th><th>{t["s-found"]}</th>'
                 '</tr></thead><tbody>')
        for f in sorted(s['open'], key=lambda f: (rank.get(f['severity'], 9), f['id'])):
            sev = f['severity'] if f['verdict'] == 'confirmed' else 'nv'
            source = '' if f['source'].startswith('audit') else f' <span class="dim">({esc(f["source"])})</span>'
            o.append(f'<tr><td class="id">{esc(f["id"])}</td><td class="wide">{esc(f["class"])}'
                     f'<div class="sub">{esc(f["where"])}</div></td>'
                     f'<td><span class="sev {sev}">{esc(t["sev-" + sev] if "sev-" + sev in t.t else sev)}</span></td>'
                     f'<td>{esc(f["backlog"])}</td><td>{esc(f["found"])}{source}</td></tr>')
        o.append('</tbody></table></div>')
    elif last:
        o.append(f'<p class="dim">{t["s-none"]}</p>')
    if s['audits']:
        o.append(f'<h3>{t["s-audits"]}</h3><div class="scroll"><table><thead><tr><th>{t["date"]}</th>'
                 f'<th>{t["s-when"]}</th><th>{t["s-profile"]}</th><th>{t["s-scope"]}</th><th class="n">{t["s-cov-c"]}</th>'
                 f'<th class="n">{t["s-conf-c"]}</th><th class="n">{t["s-nv-c"]}</th><th class="n">{t["s-rej-c"]}</th>'
                 f'<th>{t["status"]}</th><th>{t["s-report"]}</th></tr></thead><tbody>')
        for a in reversed(s['audits'][-8:]):
            url = a.get('report') or '-'
            link = (f'<a href="{esc(url)}">{t["s-open-report"]}</a>' if url.startswith('https://')
                    else '<span class="dim">-</span>')
            pill = 'done' if a['status'] == 'complete' else 'closed'
            o.append(f'<tr><td class="dim">{esc(a["date"])}</td><td>{esc(moment(a["moment"]))}</td>'
                     f'<td>{esc(t.t.get("p-" + a["profile"], a["profile"]))}</td>'
                     f'<td>{esc(t.t.get("sc-" + a["scope"], a["scope"]))}</td>'
                     f'<td class="n">{esc(a["covered"])} / {esc(a["units"])}</td><td class="n">{esc(a["confirmed"])}</td>'
                     f'<td class="n">{esc(a["needs_validation"])}</td><td class="n">{esc(a["rejected"])}</td>'
                     f'<td><span class="pill {pill}">{esc(t.t.get("a-" + a["status"], a["status"]))}</span></td>'
                     f'<td>{link}</td></tr>')
        o.append('</tbody></table></div>')
    o.append(f'<h3>{t["s-prs"]} <span class="dim small">{t["w-sub"].format(n=30)}</span></h3>')
    prs = s['prs']
    if prs:
        o.append('<p>' + esc(t['s-prs-text'].format(n=len(prs), f=sum(f['status'] == 'fixed' for f in prs),
                                                   nv=sum(f['verdict'] == 'needs_validation' for f in prs))) + '</p>')
    else:
        o.append(f'<p class="dim">{t["s-prs-none"]}</p>')
    o.append(f'<p class="dim small">{t["s-note"]}</p></div></section>')
    return '\n'.join(o)


REVIEW_SEVERITIES = ['critical', 'high', 'medium', 'low']
OUTCOMES = ['fixed', 'deferred', 'dismissed', 'open']


def review_section(t, rows_in, today, days=30, weeks=8):
    """Code review (docs/dashboard/reviews.tsv, written by scripts/review.py record)."""
    def num(row, key):
        try:
            return max(0, int(row.get(key) or 0))
        except ValueError:
            return 0
    def day(row):
        try:
            return datetime.date.fromisoformat(row.get('date', ''))
        except ValueError:
            return None
    first = today - datetime.timedelta(days=days - 1)
    rows = [r for r in rows_in if day(r) and first <= day(r) <= today]
    o = [f'<section class="blk" id="dk-rev"><h2>{t["r-title"]} <span class="dim small">{t["r-sub"].format(n=days)}</span></h2>',
         f'<div class="card pad"><p class="dim small">{t["r-lead"]}</p>']
    if not rows:
        o.append(f'<p class="dim">{t["r-none"]}</p></div></section>')
        return '\n'.join(o)
    kpi = lambda label, value, note, cls='': (f'<div class="kpi"><div class="label">{label}</div>'
                                              f'<div class="value{cls}">{value}</div><div class="note">{note}</div></div>')
    files, reviewed = sum(num(r, 'files') for r in rows), sum(num(r, 'reviewed') for r in rows)
    local = [r for r in rows if r.get('source') == 'local']
    sev = {v: sum(num(r, v) for r in rows) for v in REVIEW_SEVERITIES}
    out = {v: sum(num(r, v) for r in local) for v in OUTCOMES}
    settled = out['fixed'] + out['deferred'] + out['dismissed']
    blocking = num(rows[-1], 'open_blocking')
    cov = round(100 * reviewed / files) if files else None
    o.append('<div class="kpis inner">')
    o.append(kpi(t['r-count'], len(rows), t['r-count-n'].format(ci=len(rows) - len(local), local=len(local))))
    o.append(kpi(t['r-cov'], '–' if cov is None else f'{cov}<small>%</small>', t['r-cov-n'],
                 '' if cov is None else ' ok' if cov == 100 else ' bad' if cov < 90 else ''))
    o.append(kpi(t['r-open'], blocking, t['r-open-n'], ' bad' if blocking else ' ok'))
    o.append(kpi(t['r-use'], f'{round(100 * (out["fixed"] + out["deferred"]) / settled)}<small>%</small>' if settled else '–',
                 t['r-use-n']))
    o.append(kpi(t['r-beh'], sum(num(r, 'behavior_changes') for r in rows), t['r-beh-n']))
    o.append('</div>')

    def stacked(counts, labels, prefix):
        total = sum(counts.values()) or 1
        segs = ''.join(f'<span class="seg {prefix}{k}" style="width:{100 * n / total:.2f}%" title="{esc(labels[k])}: {n}">'
                       '</span>' for k, n in counts.items() if n)
        aria = ', '.join(f'{labels[k]}: {n}' for k, n in counts.items())
        return (f'<div class="bar" role="img" aria-label="{esc(aria)}">{segs}</div><ul class="legend">'
                + ''.join(f'<li><span class="key {prefix}{k}"></span>{esc(labels[k])} <b>{n}</b></li>'
                          for k, n in counts.items()) + '</ul>')
    o.append('<div class="grid2">')
    o.append(f'<div><h3>{t["r-by-sev"]}</h3>{stacked(sev, {v: t["sev-" + v] for v in sev}, "s-")}</div>')
    o.append(f'<div><h3>{t["r-outcome"]}</h3>{stacked(out, {v: t["o-" + v] for v in out}, "o-")}</div>')
    o.append('</div><div class="grid2">')

    # Findings per week, stacked by severity; the last week ends today.
    start = today - datetime.timedelta(days=7 * weeks - 1)
    per_week = [dict.fromkeys(REVIEW_SEVERITIES, 0) for _ in range(weeks)]
    for r in rows_in:
        d = day(r)
        if d and start <= d <= today:
            for v in REVIEW_SEVERITIES:
                per_week[(d - start).days // 7][v] += num(r, v)
    top = max(sum(w.values()) for w in per_week) or 1
    cols = ''
    for n, w in enumerate(per_week):
        spans = ''.join(f'<span class="s-{v}" style="height:{100 * w[v] / top:.0f}%"></span>'
                        for v in reversed(REVIEW_SEVERITIES) if w[v])
        label = (start + datetime.timedelta(days=7 * n)).isoformat()
        cols += f'<div class="col stack" title="{esc(label)}: {sum(w.values())}">{spans}</div>'
    o.append(f'<div><h3>{t["r-per-week"]}</h3><div class="cols" role="img" aria-label="{t["r-per-week"]}">{cols}</div>'
             f'<div class="spark-ends"><span>{esc(start.isoformat())}</span><span>{esc(today.isoformat())}</span></div></div>')

    cats = collections.Counter()
    for r in rows:
        for part in (r.get('categories') or '').split(','):
            name, _, n = part.partition(':')
            if name and n.isdigit():
                cats[name] += int(n)
    total = sum(cats.values())
    o.append(f'<div><h3>{t["r-by-cat"]}</h3>')
    if total:
        o.append(f'<div class="scroll"><table><thead><tr><th>{t["r-cat"]}</th><th class="n">{t["r-total"]}</th>'
                 f'<th class="n">{t["r-share"]}</th></tr></thead><tbody>')
        for name, n in cats.most_common():
            o.append(f'<tr><td>{esc(t.t.get("c-" + name, name))}</td><td class="n">{n}</td>'
                     f'<td class="n">{round(100 * n / total)}%</td></tr>')
        o.append('</tbody></table></div>')
    else:
        o.append('<p class="dim">–</p>')
    o.append('</div></div>')

    o.append(f'<h3>{t["r-latest"]}</h3><div class="scroll"><table><thead><tr><th>{t["r-pr"]}</th><th>{t["date"]}</th>'
             f'<th>{t["r-where"]}</th><th class="n">{t["r-files"]}</th><th class="n">{t["r-cov-c"]}</th>'
             f'<th class="n">{t["r-note"].split(" = ")[0]}</th><th class="n">{t["r-beh-c"]}</th><th>{t["r-verdict"]}</th>'
             '</tr></thead><tbody>')
    for r in reversed(rows[-8:]):
        f, rv = num(r, 'files'), num(r, 'reviewed')
        counts = '·'.join(str(num(r, v)) for v in REVIEW_SEVERITIES)
        if num(r, 'open_blocking'):
            verdict, pill = t['r-blocked'], 'closed'
        elif r.get('source') == 'local' and num(r, 'fixed'):
            verdict, pill = t['r-fixed-all'], 'done'
        elif sum(num(r, v) for v in REVIEW_SEVERITIES):
            verdict, pill = t['r-notes'], 'open'
        else:
            verdict, pill = t['r-pass'], 'done'
        pr = f'#{esc(r["pr"])}' if (r.get('pr') or '').isdigit() else f'<span class="dim">{esc((r.get("head") or "-")[:7])}</span>'
        o.append(f'<tr><td class="id">{pr}</td><td class="dim">{esc(r.get("date", ""))}</td>'
                 f'<td>{t["r-ci"] if r.get("source") == "ci" else t["r-local"]}</td><td class="n">{rv} / {f}</td>'
                 f'<td class="n">{round(100 * rv / f) if f else 100}%</td><td class="n">{counts}</td>'
                 f'<td class="n">{num(r, "behavior_changes")}</td><td><span class="pill {pill}">{esc(verdict)}</span></td></tr>')
    o.append('</tbody></table></div>')
    o.append(f'<p class="dim small">{t["r-note"]}</p></div></section>')
    return '\n'.join(o)


def render(cfg, t, items, phases, backlog, prs, prs_source, history, changes, fc, today, commit,
           assumed=(), work='', security=None, review='', review_open=0):
    """The content of the page, shared by the website and the hosted fragment.

    The blocks come one below the other in the order the maker reads them:
    what needs them, progress, what was done, what comes next, how the agent
    worked, code review, security, and every item. A side bar leads to each."""
    tracks = cfg['tracks']
    scope = [i for i in items if i['state'] in STATES]
    totals = collections.Counter(i['state'] for i in scope)
    n_scope, n_done = len(scope), totals['done']
    pct = t.num(100 * n_done / n_scope) if n_scope else '0'
    open_items = [b for b in backlog if b['status'] == 'open']
    current = [p for p in phases if p['status'] == 'in-progress']
    upcoming = current + next_phases(phases)
    slip = (fc['now']['likely'] - fc['plan']['likely']).days
    labels = {k: t[k] for k in STATES}
    scheme = cfg.get('scheme') or SCHEMES[0]
    if scheme not in SCHEMES:
        sys.exit(f'config.toml: scheme must be one of {", ".join(SCHEMES)}')
    urgent = (security['severity']['critical'] + security['severity']['high']) if security else 0
    need = len(assumed) + (1 if review_open else 0) + (1 if urgent else 0)
    blocks = [('need', t['need'], need), ('progress', t['progress'], n_done), ('done', t['just-done'], len(prs)),
              ('next', t['next'], len(open_items)), ('work', t['w-title'], ''), ('rev', t['r-title'], ''),
              ('sec', t['s-title'], ''), ('items', t['items'], len(items))]
    blocks = [b for b in blocks if (b[0] != 'work' or work) and (b[0] != 'rev' or review) and (b[0] != 'sec' or security)]

    o = []
    w = o.append
    w(f'<div class="dk" data-scheme="{scheme}"><aside class="side"><div class="brand">{esc(cfg["title"])}</div>'
      f'<nav aria-label="{t["sections"]}">'
      + ''.join(f'<a class="nav-item" href="#dk-{k}"><span class="dot c{n % 6 + 1}"></span><span class="name">{esc(name)}</span>'
                f'<span class="n">{count}</span></a>' for n, (k, name, count) in enumerate(blocks))
      + f'</nav><div class="side-foot"><span>{t["stamp"].format(date=t.day(today), commit=esc(commit))}</span>'
      f'<a href="#" id="dk-theme" role="button" data-label="{t["theme"]}" data-auto="{t["theme-auto"]}" '
      f'data-light="{t["theme-light"]}" data-dark="{t["theme-dark"]}">{t["theme"]}: {t["theme-dark"]}</a></div></aside><main>')
    slip_text = (t['fc-same'] if slip == 0 else
                 t['fc-later'].format(n=slip) if slip > 0 else t['fc-earlier'].format(n=-slip))
    w(f'<header><h1>{esc(cfg["title"])}</h1><p class="lead">'
      + t['lead'].format(done=n_done, scope=n_scope, target=esc(cfg['target']), pct=pct) + ' '
      + (t['current'].format(phases=esc(', '.join(f'{p["id"]} {p["name"]}' for p in current)))
         if current else t['no-current']) + ' '
      + t['fc-lead'].format(date=t.day(fc['now']['likely']), slip=slip_text) + '</p></header>')

    prev = history[-2] if len(history) > 1 else None
    def since(key, now):
        return t['k-since'].format(n=now - int(prev[key]), date=prev['date']) if prev else ''
    def series(key):
        out = []
        for r in history[-30:]:
            try:
                out.append(int(r[key]))
            except (KeyError, ValueError):
                pass
        return out
    days_left = []
    for r in history[-30:]:
        try:
            days_left.append((datetime.date.fromisoformat(r['forecast']) - datetime.date.fromisoformat(r['date'])).days)
        except (KeyError, ValueError):
            pass
    done_phases = sum(p['status'] == 'done' for p in phases)
    w('<section class="kpis top">')
    w(card_kpi(t['k-done'], f'{n_done} <small>/ {n_scope}</small>', since('done', n_done), 'var(--c2)', series('done')))
    w(card_kpi(t['k-phase'], f'{done_phases} <small>/ {len(phases)}</small>', '', 'var(--c1)'))
    w(card_kpi(t['k-backlog'], len(open_items), since('backlog_open', len(open_items)), 'var(--c5)', series('backlog_open')))
    w(card_kpi(t['k-forecast'], t.day(fc['now']['likely']), slip_text, 'var(--c4)', days_left, cls=' small'))
    if security:
        w(security_kpi(t, security))
    w('</section>')

    # What needs the maker: decisions to confirm, a merge held by the review, a severe finding.
    w(f'<section class="blk" id="dk-need"><h2>{t["need"]}</h2><div class="card pad">')
    if review_open:
        w(f'<p><span class="pill closed">{t["r-blocked"]}</span> {t["need-review"].format(n=review_open)}</p>')
    if urgent:
        w(f'<p><span class="pill closed">{t["sev-high"]}</span> {t["need-security"].format(n=urgent)}</p>')
    if assumed:
        w(f'<h3>{t["assumed"]} ({len(assumed)})</h3>'
          f'<p class="dim small">{t["assumed-note"]}</p><div class="scroll"><table><thead><tr>'
          f'<th>{t["id"]}</th><th>{t["date"]}</th><th>{t["decision"]}</th></tr></thead><tbody>')
        for dec in assumed:
            w(f'<tr><td class="id">{esc(dec["id"])}</td><td class="dim">{esc(dec["date"])}</td>'
              f'<td class="wide">{esc(dec["decision"])}</td></tr>')
        w('</tbody></table></div>')
    if not need:
        w(f'<p class="dim">{t["need-none"]}</p>')
    w('</div></section>')

    # Progress: items done over time, by track, the phases and the forecast.
    w(f'<section class="blk" id="dk-progress"><h2>{t["progress"]}</h2>')
    chart = area(series('done'), 'var(--c2)', (history[-30:][0]['date'], history[-1]['date']), t['history-note'])
    w(f'<div class="card chart"><div class="label">{t["k-done"]} <span class="dim">/ {n_scope}</span></div>'
      f'<div class="big">{n_done} <small>{pct}%</small></div>'
      + (chart or f'<p class="dim small">{t["history-note"]}</p>') + '</div>')
    w(f'<div class="grid2"><div class="card pad"><h3>{t["tracks"]}</h3>{bar(totals, labels)}{legend(totals, labels)}')
    if len(tracks) > 1:
        for key, name in tracks.items():
            c = collections.Counter(i['state'] for i in scope if i['track'] == key)
            n = sum(c[k] for k in STATES)
            w(f'<div class="track"><div class="track-head"><span>{esc(name)}</span><b>{c["done"]} / {n}</b></div>{bar(c, labels)}</div>')
    d = t.day
    w(f'</div><div class="card pad"><h3>{t["forecast"]}</h3>'
      f'<p>{t["fc-plan"].format(date=d(fc["base"]), low=d(fc["plan"]["low"]), high=d(fc["plan"]["high"]), likely=d(fc["plan"]["likely"]))}</p>'
      f'<p>{t["fc-now"].format(low=d(fc["now"]["low"]), high=d(fc["now"]["high"]), likely=d(fc["now"]["likely"]), left=t.num(100 * fc["left"]))}</p>'
      f'<p class="dim small">{t["fc-note"]}</p></div></div>')
    w(f'<div class="card list"><h3>{t["phases"]} <span class="dim">{len(phases)}</span></h3><div class="scroll"><table><thead><tr>'
      f'<th>{t["phase"]}</th><th>{t["delivers"]}</th><th>{t["status"]}</th><th>{t["progress"]}</th>'
      f'<th class="n">{t["days"]}</th><th>{t["dates"]}</th></tr></thead><tbody>')
    for p in phases:
        prog = (f'{bar(p["counts"], labels)}<div class="sub">{p["counts"]["done"]} / {p["total"]}</div>'
                if p['total'] else '<span class="dim">-</span>')
        dates = ' – '.join(x for x in (p['started'], p['ended']) if x and x != '-') or '-'
        w(f'<tr><td class="id">{esc(p["id"])}</td><td class="wide"><b>{esc(p["name"])}</b>'
          f'<div class="sub">{esc(p["delivers"])}</div></td>'
          f'<td><span class="pill {p["status"]}">{esc(t.state(p["status"]))}</span></td>'
          f'<td>{prog}</td><td class="n">{p["days"] if p["days"] is not None else "-"}</td>'
          f'<td class="dim">{esc(dates)}</td></tr>')
    w('</tbody></table></div></div></section>')

    # What was just done: the latest dates of the change log, and the PRs.
    w(f'<section class="blk" id="dk-done"><h2>{t["just-done"]}</h2><div class="grid2"><div class="card pad"><h3>{t["changes"]}</h3>')
    dates = sorted({c['date'] for c in changes}, reverse=True)[:3]
    recent = [c for c in changes if c['date'] in dates]
    if recent:
        w('<ul class="plain">')
        for c in sorted(recent, key=lambda c: (c['date'], c['kind'], c['id']), reverse=True)[:40]:
            before = t['new'] if c['from'] == 'new' else t.state(c['from'], c['kind'])
            w(f'<li><span class="dim">{esc(c["date"])}</span> {esc(t["kind-" + c["kind"]])} '
              f'<b>{esc(c["id"])}</b>: {esc(before)} → {esc(t.state(c["to"], c["kind"]))}</li>')
        w('</ul>')
    else:
        w(f'<p class="dim">{t["no-changes"]}</p>')
    w(f'</div><div class="card pad"><h3>{t["prs"]} <span class="dim small">{t["prs-from"].format(source=prs_source)}</span></h3>')
    if prs:
        w('<ul class="plain">')
        for pr in prs:
            link = f'<a href="{esc(pr["url"])}">#{pr["number"]}</a>' if pr['url'] else f'#{pr["number"]}'
            w(f'<li>{link} {esc(pr["title"])} <span class="pill {esc(pr["state"])}">{esc(pr["state"])}</span> '
              f'<span class="dim">{esc(pr["date"])}</span></li>')
        w('</ul>')
    else:
        w(f'<p class="dim">{t["no-prs"]}</p>')
    w('</div></div></section>')

    # What comes next: phases in progress and the next of each track, then the backlog.
    w(f'<section class="blk" id="dk-next"><h2>{t["next"]}</h2><div class="grid2"><div class="card pad">')
    if not upcoming:
        w(f'<p class="dim">{t["nothing-next"]}</p>')
    for p in upcoming:
        todo = [i for i in items if i['phase'] == p['id'] and i['state'] in STATES and i['state'] != 'done']
        back = [b for b in open_items if b['to_phase'] == p['id']]
        w(f'<div class="next"><h3>{esc(p["id"])} {esc(p["name"])} '
          f'<span class="pill {p["status"]}">{esc(t.state(p["status"]))}</span></h3>'
          f'<p class="dim">{esc(p["delivers"])}</p>')
        if todo:
            w(f'<h4>{t["to-do"]} ({len(todo)})</h4><ul class="plain">'
              + ''.join(f'<li><b>{esc(i["id"])}</b> {esc(i["item"])} <span class="dim">'
                        f'({esc(t[i["state"]])})</span></li>' for i in todo[:30]) + '</ul>')
        if back:
            w(f'<h4>{t["backlog-back"]} ({len(back)})</h4><ul class="plain">'
              + ''.join(f'<li><b>{esc(b["id"])}</b> {esc(b["item"])}</li>' for b in back) + '</ul>')
        w('</div>')
    w(f'</div><div class="card list"><h3>{t["backlog"]} <span class="dim">{len(open_items)}</span></h3>')
    if open_items:
        w(f'<div class="scroll"><table><thead><tr><th>{t["id"]}</th><th>{t["item"]}</th>'
          f'<th>{t["from-to"]}</th></tr></thead><tbody>')
        for b in open_items:
            w(f'<tr><td class="id">{esc(b["id"])}</td><td class="wide">{esc(b["item"])}<div class="sub">{esc(b["reason"])}</div></td>'
              f'<td>{esc(b["from_phase"])} → <b>{esc(b["to_phase"])}</b></td></tr>')
        w('</tbody></table></div>')
    else:
        w(f'<p class="dim pad-x">{t["no-backlog"]}</p>')
    w('</div></div></section>')

    if work:
        w(work)
    if review:
        w(review)
    if security:
        w(security_section(t, security))

    states_all = STATES + ['out', 'na']
    opts = lambda pairs: f'<option value="">{t["all"]}</option>' + ''.join(
        f'<option value="{esc(k)}">{esc(v)}</option>' for k, v in pairs)
    w(f'<section class="blk" id="dk-items"><h2>{t["items"]}</h2><div class="card pad"><div class="filters">'
      f'<select id="dk-track" aria-label="{t["track"]}">{opts(tracks.items())}</select>'
      f'<select id="dk-phase" aria-label="{t["phase"]}">{opts((p["id"], p["id"] + " " + p["name"]) for p in phases)}</select>'
      f'<select id="dk-state" aria-label="{t["status"]}">{opts((s, t[s]) for s in states_all)}</select>'
      f'<input id="dk-q" type="search" placeholder="{t["search"]}" aria-label="{t["search"]}">'
      f'<span class="count" id="dk-count" aria-live="polite"></span></div>'
      f'<div class="scroll box"><table><thead><tr><th>{t["id"]}</th><th>{t["item"]}</th><th>{t["track"]}</th>'
      f'<th>{t["area"]}</th><th>{t["phase"]}</th><th>{t["status"]}</th></tr></thead>'
      f'<tbody id="dk-rows"></tbody></table></div><noscript><p class="dim">{t["no-js"]}</p></noscript></div></section>')

    w('<footer>')
    w(f'<p class="foot">{t["sources"]}'
      + (f' <a href="https://github.com/{esc(cfg["repo"])}">{esc(cfg["repo"])}</a>.' if cfg.get('repo') else '')
      + (f' <a href="{esc(cfg["site"])}">{esc(cfg["site"])}</a>' if cfg.get('site') else '') + '</p>')
    w(f'<p class="foot">{t["credits"]}</p>')
    if review:
        w(f'<p class="foot">{t["credits-review"]}</p>')
    if security:
        w(f'<p class="foot">{t["credits-security"]}</p>')
    w(f'<p class="foot">{t["credits-skills"]}</p>')
    w(f'<p class="foot">{t["credits-kit"]}</p>')
    w('</footer></main></div>')

    data = {'tracks': tracks, 'states': {s: t[s] for s in states_all}, 'of': t['of'],
            'rows': [{k: i[k] for k in ('id', 'track', 'area', 'item', 'phase', 'state', 'note')} for i in items]}
    blob = json.dumps(data, ensure_ascii=False, separators=(',', ':')).replace('</', '<\\/')
    w(f'<script type="application/json" id="dk-data">{blob}</script><script>{JS}</script>')
    return '\n'.join(o)


# The colour sets of `scheme` in config.toml, the first the default; the CSS holds each one.
SCHEMES = ('vivid', 'neutral')

CSS = """
/* The look of a local board: dark by default, cards with a soft glow, a side bar of sections.
   The type is the kit's: Inter or the system's sans, numbers bold with tabular figures. */
:root {
  color-scheme: dark; --bg: #060606; --panel: #0c0c0c; --card: linear-gradient(180deg, #0f0f0f, #090909);
  --line: #1c1c1b; --line2: #262624; --fg: #f3f2ee; --strong: #fff; --dim: #8d8b84; --faint: #6f6d66;
  --track: #141413; --ok: #5fe08a; --okbg: #122016; --bad: #ff6b5b; --badbg: #2a1210; --warn: #f1c96b;
  --warnbg: #2a2412; --nonebg: #161615; --empty: #151514; --tint: .2; --glow: 1; --accent: #9aa5ff;
  --shadow: inset 0 1px 0 rgba(255,255,255,.035), 0 20px 50px rgba(0,0,0,.35);
  --s-done: #5fe08a; --s-review: #2fd4c0; --s-partial: #ffd166; --s-started: #7c8cff; --s-missing: #3a3a37;
  --heat0: #3b2470; --heat1: #7a2c8f; --heat2: #c0306b; --heat3: #ff6b3d; --heat4: #ffd166;
  --sans: Inter, Cantarell, system-ui, -apple-system, "Segoe UI", sans-serif;
}
:root[data-theme="light"] {
  color-scheme: light; --bg: #f5f5f3; --panel: #fff; --card: #fff; --line: #ebeae6; --line2: #dedcd6;
  --fg: #1d1c1a; --strong: #111; --dim: #6b6963; --faint: #85837c; --track: #f2f1ed; --ok: #2f7d3b;
  --okbg: #e8f5e9; --bad: #b4401b; --badbg: #fcebe4; --warn: #946200; --warnbg: #fbf2d7; --nonebg: #f2f1ed;
  --empty: #eeede9; --tint: .12; --glow: .45; --accent: #3d4fd6; --shadow: 0 1px 2px rgba(25,25,15,.05);
  --s-done: #2fa35a; --s-review: #1fa898; --s-partial: #d9a21b; --s-started: #5b6cf0; --s-missing: #d9d7d0;
}
@media (prefers-color-scheme: light) { :root[data-theme="auto"] {
  color-scheme: light; --bg: #f5f5f3; --panel: #fff; --card: #fff; --line: #ebeae6; --line2: #dedcd6;
  --fg: #1d1c1a; --strong: #111; --dim: #6b6963; --faint: #85837c; --track: #f2f1ed; --ok: #2f7d3b;
  --okbg: #e8f5e9; --bad: #b4401b; --badbg: #fcebe4; --warn: #946200; --warnbg: #fbf2d7; --nonebg: #f2f1ed;
  --empty: #eeede9; --tint: .12; --glow: .45; --accent: #3d4fd6; --shadow: 0 1px 2px rgba(25,25,15,.05);
  --s-done: #2fa35a; --s-review: #1fa898; --s-partial: #d9a21b; --s-started: #5b6cf0; --s-missing: #d9d7d0; } }
/* Schemes (scheme in config.toml): the accents of cards and charts. Status colours never change. */
.dk { --c1: #7c8cff; --c2: #5fe08a; --c3: #b26bff; --c4: #2fd4c0; --c5: #ff8a3d; --c6: #ff6fb5; }
.dk[data-scheme="neutral"] { --c1: #a9a7a0; --c2: #c9c7c0; --c3: #8d8b84; --c4: #bdbbb4; --c5: #9a9891; --c6: #d6d4ce; }
:root[data-theme="light"] .dk[data-scheme="neutral"] { --c1: #77756f; --c2: #5e5c55; --c3: #8d8b84; --c4: #6b6963; --c5: #a9a7a0; --c6: #85837c; }
* { box-sizing: border-box; }
body { background: var(--bg); color: var(--fg); font: 15px/1.5 var(--sans); margin: 0; -webkit-font-smoothing: antialiased; }
.dk { display: grid; grid-template-columns: 248px minmax(0, 1fr); min-height: 100vh; background: var(--bg); color: var(--fg);
  font-family: var(--sans); font-variant-numeric: tabular-nums; }
.dk a { color: var(--accent); } .dk code { font-size: .9em; background: var(--track); padding: 1px 5px; border-radius: 5px; }
.side { border-right: 1px solid var(--line); padding: 24px 14px; display: flex; flex-direction: column; gap: 2px;
  position: sticky; top: 0; height: 100vh; }
.brand { font-weight: 700; font-size: 16px; color: var(--strong); padding: 0 10px 20px; }
.nav-item { display: flex; align-items: center; gap: 10px; padding: 8px 10px; border-radius: 10px; color: var(--dim) !important;
  text-decoration: none; font-size: 14px; }
.nav-item:hover, .nav-item:focus-visible { background: var(--track); color: var(--fg) !important; }
.nav-item .name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.nav-item .n { font-size: 12px; color: var(--faint); }
.dot { width: 8px; height: 8px; border-radius: 50%; flex: none; background: var(--c); box-shadow: 0 0 10px var(--c); }
.dot.c1 { --c: var(--c1); } .dot.c2 { --c: var(--c2); } .dot.c3 { --c: var(--c3); } .dot.c4 { --c: var(--c4); }
.dot.c5 { --c: var(--c5); } .dot.c6 { --c: var(--c6); }
.side-foot { margin-top: auto; display: flex; flex-direction: column; gap: 8px; font-size: 12px; color: var(--faint);
  padding: 12px 10px 0; border-top: 1px solid var(--line); }
.side-foot code { background: none; padding: 0; }
#dk-theme { color: var(--dim); text-decoration: none; border: 1px solid var(--line2); border-radius: 9px; padding: 6px 10px; align-self: flex-start; }
#dk-theme:hover { color: var(--fg); background: var(--track); }
main { padding: 28px 32px 56px; min-width: 0; max-width: 1280px; width: 100%; margin: 0 auto; }
.dk h1 { font-size: 28px; line-height: 1.2; margin: 0; color: var(--strong); font-weight: 700; letter-spacing: -.01em; }
.dk h2 { font-size: 20px; margin: 0 0 14px; color: var(--strong); font-weight: 700; }
.dk h3 { font-size: 15px; margin: 0 0 10px; color: var(--strong); font-weight: 700; }
.dk h4 { font-size: 13px; margin: 12px 0 4px; color: var(--dim); }
.dk p { margin: 0 0 8px; }
.dim { color: var(--dim); } .small { font-size: 13px; }
.lead { font-size: 17px; max-width: 80ch; margin: 8px 0 24px !important; color: var(--dim); } .lead b { color: var(--strong); }
.card { background: var(--card); border: 1px solid var(--line); border-radius: 20px; box-shadow: var(--shadow); min-width: 0; margin-bottom: 14px; }
.card.pad { padding: 20px 22px; } .card.list { padding: 20px 0 6px; } .card.list h3 { padding: 0 22px 6px; } .pad-x { padding: 0 22px; }
.card.chart { padding: 20px 24px 16px; }
.blk { margin: 0 0 40px; scroll-margin-top: 16px; }
.kpis { display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 14px; margin-bottom: 14px; }
.kpis.top { margin-bottom: 40px; }
.kpi { padding: 18px 20px 0; position: relative; overflow: hidden; --k: var(--c1); }
.card.kpi { display: flex; flex-direction: column; } .card.kpi > .spark:last-child { margin-top: auto; }
.kpi::after { content: ""; position: absolute; left: 0; right: 0; bottom: 0; height: 75%; pointer-events: none;
  background: radial-gradient(120% 100% at 50% 135%, var(--k), transparent 70%); opacity: var(--tint); }
.kpi .label { display: flex; align-items: center; gap: 8px; color: var(--dim); font-size: 13px; }
.kpi .label::before { content: ""; width: 7px; height: 7px; border-radius: 50%; background: var(--k); box-shadow: 0 0 10px var(--k); }
.kpi .note { color: var(--faint); font-size: 12px; padding-bottom: 16px; position: relative; z-index: 1; }
.kpi .value { font-size: 28px; font-weight: 700; color: var(--strong); white-space: nowrap; margin-top: 4px; }
.kpi .value.small { font-size: 18px; padding: 8px 0 4px; white-space: normal; }
.kpi .value small, .big small { font-size: 15px; font-weight: 400; color: var(--dim); }
.kpi .value.ok { color: var(--ok); } .kpi .value.bad, b.bad { color: var(--bad); }
.kpi .note + .spark { margin-top: -10px; }
.delta { font-size: 12px; font-weight: 600; margin-left: 8px; vertical-align: 6px; } .up { color: var(--ok); } .down { color: var(--bad); }
.spark { display: block; width: calc(100% + 40px); height: 52px; margin: 0 -20px; position: relative; z-index: 1; }
.glow-line { opacity: calc(var(--glow) * .8); } .glow { opacity: calc(var(--glow) * .14); }
.kpis.inner { margin: 8px 0 16px; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); }
.kpis.inner .kpi { border: 1px solid var(--line); border-radius: 14px; padding: 12px 14px; }
.kpis.inner .kpi::after { display: none; } .kpis.inner .kpi .note { padding-bottom: 0; }
.label { color: var(--dim); font-size: 13px; }
.big { font-size: 36px; font-weight: 700; color: var(--strong); line-height: 1.2; margin: 2px 0 10px; }
svg.area { display: block; width: 100%; height: 200px; overflow: visible; }
.base { stroke: var(--line2); }
.spark-ends { display: flex; justify-content: space-between; font-size: 12px; color: var(--faint); margin-top: 6px; }
.grid2 { display: grid; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); gap: 0 14px; align-items: start; }
.card .grid2 + .grid2 { margin-top: 24px; }
.bar { display: flex; height: 10px; border-radius: 6px; overflow: hidden; background: var(--track); gap: 2px; min-width: 100px; }
.seg { min-width: 2px; }
.s-done { background: var(--s-done); } .s-review { background: var(--s-review); } .s-partial { background: var(--s-partial); }
.s-started { background: var(--s-started); } .s-missing { background: var(--s-missing); }
.legend { list-style: none; display: flex; flex-wrap: wrap; gap: 4px 16px; padding: 0; margin: 10px 0 0; font-size: 13px; color: var(--dim); }
.legend b { color: var(--strong); }
.key { display: inline-block; width: 8px; height: 8px; border-radius: 50%; margin-right: 6px; }
.track { margin-top: 16px; } .track-head { display: flex; justify-content: space-between; font-size: 13px; margin-bottom: 6px; }
.scroll { overflow-x: auto; } .box { max-height: 560px; overflow-y: auto; }
.dk table { border-collapse: collapse; width: 100%; font-size: 14px; }
.dk th { text-align: left; color: var(--faint); font-size: 12px; font-weight: 400; padding: 8px 10px; white-space: nowrap; }
.dk td { padding: 11px 10px; border-top: 1px solid var(--line); vertical-align: top; }
.card.list th:first-child, .card.list td:first-child { padding-left: 22px; }
.card.list th:last-child, .card.list td:last-child { padding-right: 22px; }
.dk td.n, .dk th.n { text-align: right; white-space: nowrap; } .dk td.id { font-weight: 700; color: var(--strong); white-space: nowrap; }
.dk td.wide { min-width: 200px; } .dk .sub { color: var(--faint); font-size: 12px; }
.meter { height: 3px; border-radius: 2px; margin-top: 6px; background: linear-gradient(90deg, var(--c2), transparent); }
.pill { display: inline-flex; align-items: center; gap: 6px; border-radius: 999px; padding: 2px 10px; font-size: 12px;
  white-space: nowrap; background: var(--nonebg); color: var(--dim); }
.pill::before { content: ""; width: 6px; height: 6px; border-radius: 50%; background: currentColor; }
.pill .key { display: none; }
.pill.done, .pill.merged { background: var(--okbg); color: var(--ok); }
.pill.closed { background: var(--badbg); color: var(--bad); }
.pill.open, .pill.in-progress { background: var(--warnbg); color: var(--warn); }
.sev { font-weight: 600; } .sev.critical, .sev.high { color: var(--bad); } .sev.medium, .sev.nv { color: var(--warn); }
.plain { margin: 0; padding-left: 18px; display: flex; flex-direction: column; gap: 4px; }
.next + .next { border-top: 1px solid var(--line); margin-top: 16px; padding-top: 16px; }
.filters { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 12px; align-items: center; }
.filters select, .filters input { font: inherit; font-size: 14px; padding: 7px 10px; border-radius: 10px; border: 1px solid var(--line2);
  background: var(--track); color: var(--fg); min-width: 0; max-width: 100%; }
.filters input { flex: 1 1 160px; } .filters .count { color: var(--dim); font-size: 13px; margin-left: auto; }
.hexes { display: block; width: 100%; height: auto; margin-top: 8px; }
.cell-empty { fill: var(--empty); } .heat0 { fill: var(--heat0); } .heat1 { fill: var(--heat1); } .heat2 { fill: var(--heat2); }
.heat3 { fill: var(--heat3); } .heat4 { fill: var(--heat4); }
.heroes { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; margin: 18px 0 8px; }
.heroes .value { font-size: 28px; font-weight: 700; color: var(--strong); } .heroes .note { font-size: 12px; color: var(--faint); }
.fact { display: flex; justify-content: space-between; gap: 12px; padding: 10px 0; border-top: 1px solid var(--line); color: var(--dim); font-size: 14px; }
.fact b { color: var(--strong); }
.cols { display: flex; align-items: flex-end; gap: 4px; height: 110px; margin-top: 8px; border-bottom: 1px solid var(--line2); }
.cols .col { flex: 1; height: 100%; display: flex; align-items: flex-end; }
.cols .col span { display: block; width: 100%; background: var(--c1); border-radius: 4px 4px 0 0; }
.cols .col.stack { flex-direction: column-reverse; justify-content: flex-start; }
.cols .col.stack span { border-radius: 2px; margin-top: 1px; }
.s-critical { background: #e5484d; } .s-high { background: #ff8a3d; } .s-medium { background: var(--s-partial); }
.s-low, .s-info { background: var(--faint); } .s-nv { background: var(--s-started); }
.cols .col.stack span.s-critical { background: #e5484d; } .cols .col.stack span.s-high { background: #ff8a3d; }
.cols .col.stack span.s-medium { background: var(--s-partial); } .cols .col.stack span.s-low { background: var(--faint); }
.o-fixed { background: var(--s-done); } .o-deferred { background: var(--s-started); }
.o-dismissed { background: var(--faint); } .o-open { background: var(--bad); }
footer { margin-top: 8px; } .foot { color: var(--faint); font-size: 12px; max-width: 120ch; }
.foot a { color: var(--dim); }
@media (max-width: 860px) {
  .dk { grid-template-columns: minmax(0, 1fr); }
  .side { position: static; height: auto; flex-direction: row; flex-wrap: wrap; align-items: center; gap: 4px;
    border-right: 0; border-bottom: 1px solid var(--line); padding: 12px; }
  .side nav { display: flex; flex-wrap: wrap; gap: 2px; } .brand { padding: 4px 10px; width: 100%; }
  .side-foot { margin: 0; border: 0; padding: 4px 10px; width: 100%; }
  main { padding: 18px 16px 40px; } .grid2 { grid-template-columns: minmax(0, 1fr); } .big { font-size: 30px; }
}
"""

JS = """
(function () {
  var a = document.getElementById('dk-theme'), root = document.documentElement, order = ['dark', 'light', 'auto'];
  function get() { try { return localStorage.getItem('dk-theme') || 'dark'; } catch (e) { return 'dark'; } }
  // Dark is the default; "automatic" follows the system.
  function show(v) {
    root.setAttribute('data-theme', v);
    if (a) a.textContent = a.dataset.label + ': ' + a.dataset[v];
  }
  show(get());
  if (a) a.addEventListener('click', function (e) {
    e.preventDefault();
    var v = order[(order.indexOf(get()) + 1) % 3];
    try { localStorage.setItem('dk-theme', v); } catch (err) {}
    show(v);
  });
})();
(function () {
  var data = JSON.parse(document.getElementById('dk-data').textContent);
  var body = document.getElementById('dk-rows'), count = document.getElementById('dk-count');
  var f = { track: document.getElementById('dk-track'), phase: document.getElementById('dk-phase'),
            state: document.getElementById('dk-state'), q: document.getElementById('dk-q') };
  function cell(tr, text, cls) { var td = document.createElement('td'); if (cls) td.className = cls; td.textContent = text; tr.appendChild(td); return td; }
  function draw() {
    var q = f.q.value.trim().toLowerCase(), n = 0, frag = document.createDocumentFragment();
    data.rows.forEach(function (r) {
      if (f.track.value && r.track !== f.track.value) return;
      if (f.phase.value && r.phase !== f.phase.value) return;
      if (f.state.value && r.state !== f.state.value) return;
      if (q && (r.id + ' ' + r.item + ' ' + r.area + ' ' + r.note).toLowerCase().indexOf(q) < 0) return;
      n += 1;
      var tr = document.createElement('tr');
      cell(tr, r.id, 'id');
      var td = cell(tr, r.item, 'wide');
      if (r.note && r.note !== '-') { var s = document.createElement('div'); s.className = 'sub'; s.textContent = r.note; td.appendChild(s); }
      cell(tr, data.tracks[r.track] || r.track); cell(tr, r.area); cell(tr, r.phase);
      var p = document.createElement('span'); p.className = 'pill'; p.textContent = data.states[r.state];
      if (r.state !== 'out' && r.state !== 'na') { var k = document.createElement('span'); k.className = 'key s-' + r.state; p.insertBefore(k, p.firstChild); }
      cell(tr, '').appendChild(p);
      frag.appendChild(tr);
    });
    body.replaceChildren(frag);
    count.textContent = n + ' ' + data.of + ' ' + data.rows.length;
  }
  Object.keys(f).forEach(function (k) { f[k].addEventListener(k === 'q' ? 'input' : 'change', draw); });
  draw();
})();
"""


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--out')
    ap.add_argument('--artifact')
    ap.add_argument('--record', action='store_true')
    ap.add_argument('--check', action='store_true')
    ap.add_argument('--date')
    ap.add_argument('--no-prs', action='store_true')
    args = ap.parse_args()

    cfg = tomllib.loads((HERE / 'config.toml').read_text(encoding='utf-8'))
    cfg.setdefault('tracks', {'main': 'Main'})
    cfg.setdefault('title', 'Dashboard')
    cfg.setdefault('target', 'the target')
    t = Page(cfg.get('language', 'en'))
    try:
        tz = zoneinfo.ZoneInfo(cfg.get('timezone') or 'UTC')
    except (zoneinfo.ZoneInfoNotFoundError, ValueError):
        sys.exit(f'config.toml: unknown timezone "{cfg.get("timezone")}"')
    today = datetime.date.fromisoformat(args.date) if args.date else datetime.datetime.now(tz).date()

    items = load_items(cfg['tracks'])
    phases = load_phases(items)
    backlog = read_tsv(ROOT / 'docs' / 'backlog' / 'deferred.tsv')
    fc = forecast(phases, today)
    if args.check:
        print(f'{len(items)} items, {len(phases)} phases, {len(backlog)} backlog rows: the sources agree')
        return
    prs, prs_source = load_prs(cfg.get('repo', ''), not args.no_prs)
    try:
        commit = subprocess.run(['git', '-C', str(ROOT), 'rev-parse', '--short', 'HEAD'],
                                capture_output=True, text=True).stdout.strip() or '-'
    except OSError:                 # git is not installed
        commit = '-'

    totals = collections.Counter(i['state'] for i in items)
    row = {'date': today.isoformat(), 'in_scope': sum(totals[k] for k in STATES),
           **{k: totals[k] for k in STATES},
           'backlog_open': sum(b['status'] == 'open' for b in backlog),
           'forecast': fc['now']['likely'].isoformat()}
    row = {k: str(v) for k, v in row.items()}
    snap = snapshot_now(items, phases, backlog)
    changes, _ = load_changes(snap, today)
    if args.record:
        rows = [r for r in read_tsv(HERE / 'history.tsv') if r['date'] != row['date']] + [row]
        write_tsv(HERE / 'history.tsv', HISTORY_COLUMNS, sorted(rows, key=lambda r: r['date']))
        write_tsv(HERE / 'changes.tsv', ['date', 'kind', 'id', 'from', 'to'], changes)
        write_tsv(HERE / 'snapshot.tsv', ['kind', 'id', 'state'],
                  [{'kind': k, 'id': i, 'state': v} for (k, i), v in sorted(snap.items())])
    # The page always shows today as the last point, recorded or not.
    history = [r for r in read_tsv(HERE / 'history.tsv') if r['date'] < row['date']] + [row]

    import ponytail
    import sessions
    work = work_section(cfg, t, sessions.read_rows(HERE / 'sessions.tsv'), ponytail.shortcuts(ROOT), today, tz)
    reviews = read_tsv(HERE / 'reviews.tsv') if (HERE / 'reviews.tsv').exists() else []
    try:                            # a critical or high finding left open in the last review holds the merge
        review_open = int(reviews[-1].get('open_blocking') or 0) if reviews else 0
    except ValueError:
        review_open = 0
    content = render(cfg, t, items, phases, backlog, prs, prs_source, history, changes, fc, today, commit,
                     assumed_decisions(), work, security_data(today), review_section(t, reviews, today), review_open)
    head = f'<title>{esc(cfg["title"])}</title>\n<style>{CSS}</style>'
    if args.out:
        path = pathlib.Path(args.out)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(
            f'<!doctype html>\n<html lang="{t["html-lang"]}">\n<head>\n<meta charset="utf-8">\n'
            '<meta name="viewport" content="width=device-width, initial-scale=1">\n'
            '<meta name="color-scheme" content="light dark">\n'
            f'{head}\n</head>\n<body>\n{content}\n</body>\n</html>\n', encoding='utf-8')
    if args.artifact:
        path = pathlib.Path(args.artifact)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(head + '\n' + content + '\n', encoding='utf-8')
    print(f'{row["done"]} of {row["in_scope"]} items done; {row["backlog_open"]} backlog items open; '
          f'forecast {row["forecast"]}; pull requests from {prs_source}')


if __name__ == '__main__':
    main()
