#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Linux para todos os rolês contributors
# SPDX-License-Identifier: 0BSD
"""The deterministic half of the code review: what to review, by which rules, and its record.

Usage:
  scripts/review.py prepare [--base REF] [--rule PATH] [--out DIR]
  scripts/review.py record RESULT.json [--source local|ci] [--pr N]
  scripts/review.py record --ci PR
  scripts/review.py gate [--format plain|cursor|copilot]   (a hook: reads the tool call on stdin)
  scripts/review.py check                                  (the pre-push hook: warns only)

`prepare` lists the files of the change against the main branch and the
review rules of each, with the `ocr` CLI in delegation mode when it is
installed (`npm install -g @alibaba-group/open-code-review`), and with git
and `.opencodereview/rule.json` when it is not. It writes `.review/plan.json`
and `.review/rules.md`. The agent then reviews every file by the
`open-code-review` skill and writes its result as JSON, which `record`
checks and adds to `docs/dashboard/reviews.tsv`. `record --ci` adds the
review that the workflow posted on a pull request.

`gate` runs before every shell command of the agent (the hooks of Claude
Code, Codex, Gemini CLI, Cursor and Copilot): it refuses `gh pr create` and
`gh pr ready` while the change has no review recorded, or a critical or
high finding left open. It never blocks anything else, and an error of its
own lets the command through. `check` says the same before a push, for
every agent and for people, without blocking it.

The change is known by its fingerprint: a hash of its diff against the
merge base, without `docs/` and `HISTORY.md`, so that the records written
after the review do not make it stale while a fix to the code does.
"""
import argparse
import datetime
import fnmatch
import hashlib
import importlib.util
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tomllib
import zoneinfo

ROOT = pathlib.Path(os.environ.get('REVIEW_ROOT') or pathlib.Path(__file__).resolve().parent.parent)  # the CI runs a copy
LEDGER = ROOT / 'docs/dashboard/reviews.tsv'
COLUMNS = ['date', 'source', 'pr', 'head', 'fingerprint', 'engine', 'files', 'reviewed', 'skipped',
           'critical', 'high', 'medium', 'low', 'fixed', 'deferred', 'dismissed', 'open',
           'open_blocking', 'behavior_changes', 'categories']
NOT_REVIEWED = [':(exclude)docs', ':(exclude)HISTORY.md']
PR_COMMAND = re.compile(r'(^|[\s;&|(\'"`])gh(\s+(-R|--repo)\s+\S+|\s+--repo=\S+)?\s+pr\s+(create|ready)\b(?![^;&|]*--undo)')
BLOCKING = ('critical', 'high')
GENERATED = 'docs/dashboard/*.tsv'     # written by the scripts, never reviewed


def project_today():
    """Today in the project's time zone, as the dashboard counts the days (as in security.py)."""
    try:
        cfg = tomllib.loads((ROOT / 'docs' / 'dashboard' / 'config.toml').read_text(encoding='utf-8'))
        tz = zoneinfo.ZoneInfo(cfg.get('timezone') or 'UTC')
    except (OSError, tomllib.TOMLDecodeError, zoneinfo.ZoneInfoNotFoundError, ValueError):
        return datetime.date.today().isoformat()
    return datetime.datetime.now(tz).date().isoformat()

def git(*args, check=True):
    done = subprocess.run(['git', '-C', str(ROOT), *args], capture_output=True, text=True)
    if check and done.returncode:
        raise RuntimeError(f'git {" ".join(args)}: {done.stderr.strip()}')
    return done.stdout if done.returncode == 0 else ''


def report_module():
    """scripts/review-report.py, whose checks of a review result are shared with record."""
    spec = importlib.util.spec_from_file_location('review_report', pathlib.Path(__file__).with_name('review-report.py'))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def base_ref(given=None):
    """The branch the change will merge into: --base, origin's default branch, or main/master."""
    if given:
        return given
    head = git('symbolic-ref', '--quiet', 'refs/remotes/origin/HEAD', check=False).strip()
    if head:
        return head.removeprefix('refs/remotes/')
    for ref in ('origin/main', 'main', 'origin/master', 'master'):
        if git('rev-parse', '--verify', '--quiet', ref + '^{commit}', check=False):
            return ref
    raise RuntimeError('no main branch found; give --base')


def fingerprint(base):
    """The hash of the change against the merge base (working tree included), or '' for no change."""
    merge = git('merge-base', base, 'HEAD').strip()
    diff = git('diff', '--no-ext-diff', '--no-textconv', '--no-color', merge, '--', '.', *NOT_REVIEWED)
    return hashlib.sha256(diff.encode()).hexdigest()[:16] if diff.strip() else ''


def ocr_plan(ocr, base, rule):
    """The files and rules of the change, from `ocr delegate`."""
    extra = ['--exclude', GENERATED] + (['--rule', rule] if rule else [])
    run = lambda *a: json.loads(subprocess.run([ocr, 'delegate', *a, '--format', 'json', '--from', base,
                                                '--repo', str(ROOT), *extra],
                                               capture_output=True, text=True, check=True).stdout)
    preview = run('preview')
    paths = [f['path'] for f in preview.get('reviewable_files', [])]
    groups = run('rule', *paths).get('groups', []) if paths else []
    return preview, groups


def git_plan(base, rule):
    """The same without the `ocr` CLI: the files from git, the rules from rule.json by path."""
    merge = git('merge-base', base, 'HEAD').strip()
    status = {'A': 'added', 'M': 'modified', 'D': 'deleted', 'R': 'renamed', 'C': 'copied'}
    files, excluded = [], []
    fields = git('diff', '--name-status', '--no-renames', '-z', merge, 'HEAD').split('\0')
    for code, path in zip(fields[0::2], fields[1::2]):   # -z: names as they are, accents included
        if fnmatch.fnmatch(path, GENERATED):
            excluded.append({'path': path, 'status': 'modified', 'reason': 'generated'})
            continue
        if code[0] == 'D':
            excluded.append({'path': path, 'status': 'deleted', 'reason': 'deleted'})
        else:
            files.append({'path': path, 'status': status.get(code[0], 'modified')})
    rules = []
    try:
        rules = json.loads(pathlib.Path(rule or ROOT / '.opencodereview/rule.json').read_text(encoding='utf-8'))['rules']
    except (OSError, ValueError, KeyError, TypeError):
        pass
    groups = {}
    for f in files:
        # fnmatch's * also crosses /: close enough to the globs of rule.json, which ocr matches exactly.
        globs = lambda r: (str(r.get('path', '')), str(r.get('path', '')).replace('**/', ''))   # **/ may be no folder
        matched = [r for r in rules if isinstance(r, dict) and any(fnmatch.fnmatch(f['path'], g) for g in globs(r))]
        text = '\n\n'.join(r.get('rule', '') for r in matched) or 'The checklist of docs/review.md.'
        groups.setdefault(text, []).append(f['path'])
    preview = {'mode': 'range', 'from': base, 'to': 'HEAD', 'merge_base': merge,
               'reviewable_files': files, 'excluded_files': excluded}
    return preview, [{'group_id': n, 'source': 'rule.json', 'files': p, 'rule': r}
                     for n, (r, p) in enumerate(groups.items(), 1)]


def prepare(args):
    base = base_ref(args.base)
    if git('status', '--porcelain', '--untracked-files=normal', '--', '.', *NOT_REVIEWED).strip():
        print('review: commit the work first; the review covers the commits of the branch.', file=sys.stderr)
        return 1
    ocr = shutil.which('ocr')
    engine = 'ocr'
    try:
        if not ocr:
            raise FileNotFoundError
        preview, groups = ocr_plan(ocr, base, args.rule)
    except (FileNotFoundError, subprocess.CalledProcessError, ValueError) as e:
        if ocr:
            print(f'review: ocr failed ({getattr(e, "stderr", "") or e}); using git instead.', file=sys.stderr)
        engine = 'git'
        preview, groups = git_plan(base, args.rule)
    out = pathlib.Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    plan = {'engine': engine, 'base': base, 'head': git('rev-parse', 'HEAD').strip(),
            'fingerprint': fingerprint(base), 'preview': preview, 'groups': groups}
    (out / 'plan.json').write_text(json.dumps(plan, indent=2, ensure_ascii=False), encoding='utf-8')
    rules = [f'## Group {g.get("group_id")} ({g.get("source", "")})\n\nFiles: '
             + ', '.join(f'`{p}`' for p in g.get('files', [])) + f'\n\n{g.get("rule", "")}\n' for g in groups]
    (out / 'rules.md').write_text('# Review rules by file\n\n' + '\n'.join(rules), encoding='utf-8')
    files = preview.get('reviewable_files', [])
    print(f'review: {len(files)} files to review ({engine}), {len(preview.get("excluded_files", []))} excluded, '
          f'{len(groups)} rule groups; merge base {str(preview.get("merge_base", ""))[:12]}.')
    for f in files:
        print(f'  {f.get("status", ""):9} {f["path"]}')
    print(f'Rules: {out / "rules.md"}. Plan: {out / "plan.json"}.')
    return 0


def read_ledger():
    if not LEDGER.exists():
        return []
    lines = [l for l in LEDGER.read_text(encoding='utf-8').splitlines() if l and not l.startswith('#')]
    head = lines[0].split('\t') if lines else COLUMNS
    return [dict(zip(head, l.split('\t'))) for l in lines[1:]]


def append(row):
    if not LEDGER.exists():
        LEDGER.write_text('\t'.join(COLUMNS) + '\n', encoding='utf-8')
    tidy = lambda v: re.sub(r'[\t\r\n]', ' ', str(v))
    with LEDGER.open('a', encoding='utf-8') as f:
        f.write('\t'.join(tidy(row.get(c, '')) for c in COLUMNS) + '\n')


def summarise(data):
    """The counts of a checked review result, as a row of the ledger."""
    findings = data['findings']
    count = lambda key, value: sum(f.get(key, 'open') == value for f in findings)
    cats = {}
    for f in findings:
        cats[f['category']] = cats.get(f['category'], 0) + 1
    cov = data['coverage']
    return {'files': len(cov['reviewed']) + len(cov['skipped']), 'reviewed': len(cov['reviewed']),
            'skipped': len(cov['skipped']),
            **{s: count('severity', s) for s in ('critical', 'high', 'medium', 'low')},
            **{o: count('outcome', o) for o in ('fixed', 'deferred', 'dismissed', 'open')},
            'open_blocking': sum(f['severity'] in BLOCKING and f.get('outcome', 'open') == 'open' for f in findings),
            'behavior_changes': len(data.get('behavior_changes', [])),
            'categories': ','.join(f'{k}:{v}' for k, v in sorted(cats.items()))}


def record_ci(pr):
    """Adds the review that the workflow posted on pull request PR, read with the GitHub CLI."""
    config = (ROOT / 'docs/dashboard/config.toml').read_text(encoding='utf-8')
    repo = re.search(r'^repo\s*=\s*"([^"]+)"', config, re.M)
    if not repo:
        raise RuntimeError('docs/dashboard/config.toml names no repo')
    # Only the workflow's own comment counts: anyone can write a comment that looks like it.
    jq = ('.[] | select(.user.login == "github-actions[bot]" and (.body | startswith("<!-- automatic-review -->")))'
          ' | .body')
    out = subprocess.run(['gh', 'api', f'repos/{repo[1]}/issues/{int(pr)}/comments', '--paginate', '--jq', jq],
                         capture_output=True, text=True, check=True).stdout
    found = re.findall(r'<!-- review-data (\{[^<>]*\}) -->', out)
    if not found:
        raise RuntimeError(f'pull request #{pr} has no automatic review yet')
    data = json.loads(found[-1])
    row = {k: data.get(k, '') for k in COLUMNS} | {'open_blocking': int(data.get('critical', 0)) + int(data.get('high', 0)),
                                                   'source': 'ci', 'pr': int(pr), 'engine': data.get('engine', 'ocr'),
                                                   'date': project_today()}
    if any(r.get('source') == 'ci' and r.get('pr') == str(pr) and r.get('head') == row['head'] for r in read_ledger()):
        print(f'review: the review of #{pr} at {row["head"]} is already recorded.')
        return 0
    append(row)
    print(f'review: recorded the automatic review of #{pr}.')
    return 0


def record(args):
    if args.ci:
        return record_ci(args.ci)
    if not args.result:
        print('review: give RESULT.json, or --ci PR', file=sys.stderr)
        return 2
    try:
        data = report_module().parse(pathlib.Path(args.result).read_text(encoding='utf-8'), outcomes=True)
    except (OSError, ValueError) as e:
        print(f'review: the result is not usable: {e}', file=sys.stderr)
        return 2
    base = base_ref(args.base)
    plan_path = ROOT / '.review/plan.json'
    if not plan_path.exists():
        print('review: no plan; run python3 scripts/review.py prepare first.', file=sys.stderr)
        return 1
    plan = json.loads(plan_path.read_text(encoding='utf-8'))
    # The plan must be of this branch: made on an ancestor of HEAD, from the same merge base.
    merge = git('merge-base', base, 'HEAD').strip()
    if subprocess.run(['git', '-C', str(ROOT), 'merge-base', '--is-ancestor', plan.get('head', '') or 'x', 'HEAD'],
                              capture_output=True).returncode \
            or plan.get('preview', {}).get('merge_base', merge) != merge:
        print('review: the plan is of another branch or base; run python3 scripts/review.py prepare again.', file=sys.stderr)
        return 1
    planned = {f['path'] for f in plan['preview'].get('reviewable_files', [])}
    seen = set(data['coverage']['reviewed']) | {s['path'] for s in data['coverage']['skipped']}
    if planned - seen:
        print('review: not every file of the plan is reviewed or skipped with a reason: '
              + ', '.join(sorted(planned - seen)), file=sys.stderr)
        return 1
    engine = plan.get('engine', '')
    row = summarise(data) | {'date': project_today(), 'source': args.source, 'pr': args.pr or '',
                             'head': git('rev-parse', '--short=12', 'HEAD').strip(), 'fingerprint': fingerprint(base),
                             'engine': engine}
    append(row)
    left = row['open_blocking']
    print(f'review: recorded {len(data["findings"])} findings, {row["reviewed"]}/{row["files"]} files reviewed'
          + (f'; {left} critical or high still open: fix them or move them to the backlog' if left else '') + '.')
    return 0


def verdict(base=None):
    """None when the change may go to a pull request, else the reason why not."""
    print_ = fingerprint(base_ref(base))
    if not print_:
        return None
    rows = [r for r in read_ledger() if r.get('source') == 'local' and r.get('fingerprint') == print_]
    if not rows:
        return ('this change has no code review recorded. Follow the open-code-review skill: '
                'python3 scripts/review.py prepare, review every file, then python3 scripts/review.py record RESULT.json. '
                'A change made after the review needs a new one.')
    if int(rows[-1].get('open_blocking') or 0):
        return ('the last review of this change left findings open; fix every critical or high one, '
                'or move it to the backlog (defer-work), and record the review again.')
    return None


def command_of(payload):
    """The shell command in the hook input of Claude Code, Codex, Gemini CLI, Cursor or Copilot."""
    if not isinstance(payload, dict):
        return ''
    args = payload.get('tool_input') or payload.get('toolArgs') or {}
    if isinstance(args, str):
        try:
            args = json.loads(args)
        except ValueError:
            args = {'command': args}
    command = (args.get('command') if isinstance(args, dict) else '') or payload.get('command') or ''
    return ' '.join(map(str, command)) if isinstance(command, list) else str(command)


def gate(args):
    try:
        raw = sys.stdin.read() if not sys.stdin.isatty() else ''
        command = command_of(json.loads(raw)) if raw.strip() else ''
        if not PR_COMMAND.search(command) or os.environ.get('KIT_REVIEW_GATE') == 'off':
            return 0
        why = verdict()
    except Exception:                         # the gate never blocks by its own mistake
        return 0
    if not why:
        return 0
    message = f'Pull request refused: {why}'
    if args.format == 'cursor':
        print(json.dumps({'permission': 'deny', 'user_message': message, 'agent_message': message}))
    elif args.format == 'copilot':
        print(json.dumps({'permissionDecision': 'deny', 'permissionDecisionReason': message}))
    print(message, file=sys.stderr)
    return 2


def check(_args):
    try:
        why = verdict()
    except Exception:
        return 0
    if why:
        print(f'review: warning: {why}', file=sys.stderr)
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest='cmd', required=True)
    p = sub.add_parser('prepare')
    p.add_argument('--base')
    p.add_argument('--rule', help='rule.json to use instead of the repository one (the CI passes the base branch copy)')
    p.add_argument('--out', default=str(ROOT / '.review'))
    r = sub.add_parser('record')
    r.add_argument('result', nargs='?')
    r.add_argument('--source', choices=['local', 'ci'], default='local')
    r.add_argument('--pr')
    r.add_argument('--ci', metavar='PR', help='record the automatic review posted on this pull request')
    r.add_argument('--base')
    g = sub.add_parser('gate')
    g.add_argument('--format', choices=['plain', 'cursor', 'copilot'], default='plain')
    sub.add_parser('check')
    args = parser.parse_args()
    try:
        return {'prepare': prepare, 'record': record, 'gate': gate, 'check': check}[args.cmd](args)
    except (RuntimeError, subprocess.CalledProcessError) as e:
        print(f'review: {getattr(e, "stderr", "") or e}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
