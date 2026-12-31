#!/usr/bin/env python3
"""Record and publish CI test-count badges divided by test type."""
import argparse
import json
import os
from pathlib import Path
import re

from publish_benchmark_badges import badge_svg

RUST_MANIFEST_RE = re.compile(r'^(rust-[a-z0-9-]+): (\d+)/(\d+) passed \(')
RUST_HOSTED_RE = re.compile(r'^(rust-[a-z0-9-]+): (\d+)/(\d+) installed checks passed\b')
UNIT_RESULT_RE = re.compile(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;')
PA_PASS_RE = re.compile(r'^(pa\d+(?:\s+tests(?:/[a-z0-9_-]+)?)?):\s+PASS\s+\((\d+)/(\d+)\)')
PA_FAIL_RE = re.compile(r'^pa\d+(?:\s+tests(?:/[a-z0-9_-]+)?)?:\s+FAIL\b')

PENDING_BADGES = (
    ('rust', 'Rust compliance tests', 'Rust'),
    ('rust-hosted', 'Rust hosted and cross-target tests', 'Rust hosted'),
    ('cpp', 'C++ compliance tests', 'C++'),
    ('c-arch', 'C, AArch64, and i386 tests', 'C & Arch'),
    ('unit', 'Workspace unit and doc tests', 'Unit'),
)


def _provenance(environment):
    revision = environment['GITHUB_SHA']
    if not re.fullmatch('[0-9a-f]{40}', revision):
        raise ValueError('source revision must be a full commit hash')
    server = environment['GITHUB_SERVER_URL']
    repo = environment['GITHUB_REPOSITORY']
    return dict(
        revision=revision,
        run_number=int(environment['GITHUB_RUN_NUMBER']),
        run_attempt=int(environment['GITHUB_RUN_ATTEMPT']),
        run_url=f"{server}/{repo}/actions/runs/{environment['GITHUB_RUN_ID']}",
    )


def _commit_url(result, revision):
    match = re.match(r'^(https://[^/]+/[^/]+/[^/]+)/actions/runs/\d+$', result.get('run_url', ''))
    base = match.group(1) if match else 'https://github.com/urustc/urustc'
    return f'{base}/commit/{revision}'


def sized_badge(label, left_label, message, color='15803d'):
    left_width = max(42, len(left_label) * 8 + 16)
    right_width = max(48, len(message) * 8 + 18)
    return badge_svg(dict(
        label=label,
        left_label=left_label,
        message=message,
        color=color,
        width=left_width + right_width,
        left_width=left_width,
    ))


def seed_pending(directory):
    """Write pending placeholder badges and overview report for a fresh badge branch."""
    directory = Path(directory)
    directory.mkdir(parents=True, exist_ok=True)
    (directory / 'tests.svg').write_text(badge_svg(dict(
        label='Internal assignment tests', message='pending', color='475569')))
    (directory / 'report.md').write_text('# Internal tests\n\nAwaiting the first successful main run.\n')
    for slug, title, left in PENDING_BADGES:
        (directory / f'{slug}.svg').write_text(sized_badge(title, left, 'pending', color='475569'))
        (directory / f'{slug}.md').write_text(f'# {title}\n\nAwaiting the first successful main run.\n')


def record(log, environment):
    matches = re.findall(r'^===== ALL TESTS PASSED SUCCESSFULLY! \((\d+) / (\d+)\) =====$',
                         log, re.MULTILINE)
    if not matches:
        raise ValueError('missing successful final assignment summary')
    passed, total = map(int, matches[-1])
    if passed != total or total <= 0:
        raise ValueError('assignment report is not a complete success')
    return dict(passed=passed, total=total, **_provenance(environment))


def record_rust_course(log, environment):
    manifest = {}
    hosted = {}
    for line in log.splitlines():
        m = RUST_MANIFEST_RE.match(line.strip())
        if m:
            name, passed, total = m.group(1), int(m.group(2)), int(m.group(3))
            if passed != total or total <= 0:
                raise ValueError(f'incomplete Rust manifest lesson {name}: {passed}/{total}')
            if name in manifest:
                raise ValueError(f'duplicate Rust manifest lesson {name}')
            manifest[name] = total
            continue
        h = RUST_HOSTED_RE.match(line.strip())
        if h:
            name, passed, total = h.group(1), int(h.group(2)), int(h.group(3))
            if passed != total or total <= 0:
                raise ValueError(f'incomplete Rust hosted lesson {name}: {passed}/{total}')
            if name in hosted:
                raise ValueError(f'duplicate Rust hosted lesson {name}')
            hosted[name] = total
    if not manifest or not hosted:
        raise ValueError('missing Rust manifest or hosted lesson summaries')
    return dict(
        manifest=dict(passed=sum(manifest.values()), total=sum(manifest.values()), suites=manifest),
        hosted=dict(passed=sum(hosted.values()), total=sum(hosted.values()), suites=hosted),
        **_provenance(environment),
    )


def _sum_cargo_results(log, label):
    passed = 0
    ignored = 0
    seen = 0
    for line in log.splitlines():
        m = UNIT_RESULT_RE.match(line.strip())
        if not m:
            continue
        seen += 1
        status, p, f, i = m.group(1), int(m.group(2)), int(m.group(3)), int(m.group(4))
        if status != 'ok' or f != 0:
            raise ValueError(f'{label} cargo test reported failures: {line.strip()}')
        passed += p
        ignored += i
    if seen == 0 or passed <= 0:
        raise ValueError(f'missing passing {label} cargo test summary')
    return passed, ignored


def record_unit(doc_log, lib_log, environment):
    doc_passed, doc_ignored = _sum_cargo_results(doc_log, 'doc')
    lib_passed, lib_ignored = _sum_cargo_results(lib_log, 'workspace')
    total = doc_passed + lib_passed
    return dict(
        passed=total,
        total=total,
        doc_passed=doc_passed,
        lib_passed=lib_passed,
        ignored=doc_ignored + lib_ignored,
        **_provenance(environment),
    )


def record_pa_suite(log, suite_name, environment):
    groups = {}
    for line in log.splitlines():
        stripped = line.strip()
        if PA_FAIL_RE.match(stripped):
            raise ValueError(f'{suite_name} reported a failure: {stripped}')
        m = PA_PASS_RE.match(stripped)
        if not m:
            continue
        key, passed, total = m.group(1), int(m.group(2)), int(m.group(3))
        if passed != total or total <= 0:
            raise ValueError(f'incomplete {suite_name} group {key}: {passed}/{total}')
        if key in groups:
            raise ValueError(f'duplicate {suite_name} group {key}')
        groups[key] = total
    if not groups:
        raise ValueError(f'missing passing summaries for {suite_name}')
    total = sum(groups.values())
    return dict(suite=suite_name, passed=total, total=total, groups=groups, **_provenance(environment))


def _check_fresh(previous_path, result, revision):
    if result['revision'] != revision:
        raise ValueError('artifact source revision differs from this workflow')
    order = lambda value: (value['run_number'], value['run_attempt'])
    if previous_path.exists() and order(json.loads(previous_path.read_text())) > order(result):
        return False
    return True


def _write_category(directory, slug, title, left, passed, total, result, revision, description, rows=None):
    count_str = f'{passed:,}'
    ratio_str = f'{passed:,} / {total:,}'
    source = _commit_url(result, revision)
    (directory / f'{slug}.svg').write_text(sized_badge(title, left, count_str))
    (directory / f'{slug}.json').write_text(json.dumps(result, indent=2) + '\n')
    lines = [
        f'# {title}',
        '',
        f'{ratio_str} passed.',
        '',
        f"Compiler: [`{revision[:9]}`]({source}) · [CI report]({result['run_url']})",
        '',
        description,
    ]
    if rows:
        lines += ['', '| Suite | Passed |', '| --- | ---: |']
        for name, count in rows:
            lines.append(f'| `{name}` | {count:,} |')
    (directory / f'{slug}.md').write_text('\n'.join(lines) + '\n')


def publish(result, target, revision):
    if result['revision'] != revision:
        raise ValueError('artifact source revision differs from this workflow')
    if result['passed'] != result['total'] or result['total'] <= 0:
        raise ValueError('only a complete successful report may be published')
    directory = Path(target) / 'internal-tests'
    previous = directory / 'results.json'
    if not _check_fresh(previous, result, revision):
        return False
    directory.mkdir(parents=True, exist_ok=True)
    previous.write_text(json.dumps(result, indent=2) + '\n')
    count = f"{result['passed']:,} / {result['total']:,}"
    (directory / 'tests.svg').write_text(badge_svg(dict(
        label='Internal assignment tests', message=count, color='15803d')))
    desc = (
        'This is the strict `make test-report-nobuild` run with GCC on Ubuntu 26.04. '
        'The count covers the required C++ assignment suites on Linux. Optional target '
        'features, debug information, macOS and self-host checks have separate CI jobs.'
    )
    _write_category(directory, 'cpp', 'C++ compliance tests', 'C++',
                    result['passed'], result['total'], result, revision, desc)
    source = _commit_url(result, revision)
    (directory / 'report.md').write_text(
        '# Internal assignment tests\n\n' + count + ' passed.\n\n' +
        f"Compiler: [`{revision[:9]}`]({source}) · [CI report]({result['run_url']})\n\n" +
        desc + '\n')
    return True


def publish_all(artifact_dir, target, revision):
    artifact_dir = Path(artifact_dir)
    directory = Path(target) / 'internal-tests'
    directory.mkdir(parents=True, exist_ok=True)

    summary_rows = []
    published_any = False

    cpp_row = None
    cpp_path = artifact_dir / 'internal-tests.json'
    if cpp_path.is_file():
        cpp = json.loads(cpp_path.read_text())
        if publish(cpp, target, revision):
            published_any = True
        cpp_row = ('C++ compliance', 'cpp.md', cpp['passed'], cpp['total'])

    rust_path = artifact_dir / 'rust-tests.json'
    if rust_path.is_file():
        rust = json.loads(rust_path.read_text())
        for key in ('manifest', 'hosted'):
            part = rust[key]
            if part['passed'] != part['total'] or part['total'] <= 0:
                raise ValueError(f'incomplete Rust {key} result')
        if _check_fresh(directory / 'rust.json', rust, revision):
            published_any = True
            _write_category(
                directory, 'rust', 'Rust compliance tests', 'Rust',
                rust['manifest']['passed'], rust['manifest']['total'],
                dict(passed=rust['manifest']['passed'], total=rust['manifest']['total'],
                     suites=rust['manifest']['suites'], revision=rust['revision'],
                     run_number=rust['run_number'], run_attempt=rust['run_attempt'],
                     run_url=rust['run_url']),
                revision,
                'Manifest compliance cases across the 38 Rust course lessons (`test.pl --all-lessons`).',
                rows=list(rust['manifest']['suites'].items()),
            )
            _write_category(
                directory, 'rust-hosted', 'Rust hosted and cross-target tests', 'Rust hosted',
                rust['hosted']['passed'], rust['hosted']['total'],
                dict(passed=rust['hosted']['passed'], total=rust['hosted']['total'],
                     suites=rust['hosted']['suites'], revision=rust['revision'],
                     run_number=rust['run_number'], run_attempt=rust['run_attempt'],
                     run_url=rust['run_url']),
                revision,
                'Hosted and cross-target Rust checks over the compiled standard library across Linux x86-64, Arm64, WASI, macOS, and Windows, plus Cargo and incremental builds.',
                rows=list(rust['hosted']['suites'].items()),
            )
        summary_rows.append(('Rust compliance (manifests)', 'rust.md',
                             rust['manifest']['passed'], rust['manifest']['total']))
        summary_rows.append(('Rust hosted & cross-target', 'rust-hosted.md',
                             rust['hosted']['passed'], rust['hosted']['total']))
    if cpp_row is not None:
        summary_rows.append(cpp_row)

    c_i386_path = artifact_dir / 'c-i386-tests.json'
    aarch64_path = artifact_dir / 'aarch64-tests.json'
    if c_i386_path.is_file() and aarch64_path.is_file():
        c_i386 = json.loads(c_i386_path.read_text())
        aarch64 = json.loads(aarch64_path.read_text())
        for item in (c_i386, aarch64):
            if item['revision'] != revision:
                raise ValueError('artifact source revision differs from this workflow')
            if item['passed'] != item['total'] or item['total'] <= 0:
                raise ValueError('incomplete C/Arch suite result')
        combined_groups = {**c_i386['groups'], **aarch64['groups']}
        combined_total = c_i386['total'] + aarch64['total']
        combined = dict(
            passed=combined_total,
            total=combined_total,
            groups=combined_groups,
            revision=revision,
            run_number=max(c_i386['run_number'], aarch64['run_number']),
            run_attempt=max(c_i386['run_attempt'], aarch64['run_attempt']),
            run_url=c_i386['run_url'],
        )
        if _check_fresh(directory / 'c-arch.json', combined, revision):
            published_any = True
            _write_category(
                directory, 'c-arch', 'C, AArch64, and i386 tests', 'C & Arch',
                combined_total, combined_total, combined, revision,
                'C frontend and ABI suite (`pa38`), AArch64 native backend suite (`pa39`), and i386 Linux backend suite (`pa40`).',
                rows=list(combined_groups.items()),
            )
        summary_rows.append(('C, AArch64, and i386', 'c-arch.md', combined_total, combined_total))

    unit_path = artifact_dir / 'unit-tests.json'
    if unit_path.is_file():
        unit = json.loads(unit_path.read_text())
        if unit['passed'] != unit['total'] or unit['total'] <= 0:
            raise ValueError('incomplete unit test result')
        if _check_fresh(directory / 'unit.json', unit, revision):
            published_any = True
            _write_category(
                directory, 'unit', 'Workspace unit and doc tests', 'Unit',
                unit['passed'], unit['total'], unit, revision,
                'Rust workspace unit, integration, and doc tests (`cargo test --workspace --locked --doc` and `--lib --bins --tests --release`).',
                rows=[
                    ('cargo test --lib --bins --tests --release', unit['lib_passed']),
                    ('cargo test --doc', unit['doc_passed']),
                ],
            )
        summary_rows.append(('Workspace unit & doc tests', 'unit.md', unit['passed'], unit['total']))

    if published_any and summary_rows:
        ref_result = json.loads(cpp_path.read_text()) if cpp_path.is_file() else json.loads(rust_path.read_text())
        source = _commit_url(ref_result, revision)
        grand_passed = sum(r[2] for r in summary_rows)
        grand_total = sum(r[3] for r in summary_rows)
        lines = [
            '# Internal test suites',
            '',
            f'**{grand_passed:,} / {grand_total:,}** passed across all published test categories.',
            '',
            f"Compiler: [`{revision[:9]}`]({source}) · [CI report]({ref_result['run_url']})",
            '',
            '| Category | Passed | Report |',
            '| --- | ---: | --- |',
        ]
        for name, link, passed, total in summary_rows:
            lines.append(f'| {name} | {passed:,} / {total:,} | [{link}]({link}) |')
        (directory / 'report.md').write_text('\n'.join(lines) + '\n')

    return published_any


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)

    item = sub.add_parser('record')
    item.add_argument('log', type=Path)
    item.add_argument('output', type=Path)

    rust_cmd = sub.add_parser('record-rust')
    rust_cmd.add_argument('log', type=Path)
    rust_cmd.add_argument('output', type=Path)

    unit_cmd = sub.add_parser('record-unit')
    unit_cmd.add_argument('doc_log', type=Path)
    unit_cmd.add_argument('lib_log', type=Path)
    unit_cmd.add_argument('output', type=Path)

    pa_cmd = sub.add_parser('record-pa')
    pa_cmd.add_argument('suite')
    pa_cmd.add_argument('log', type=Path)
    pa_cmd.add_argument('output', type=Path)

    pub = sub.add_parser('publish')
    pub.add_argument('artifact', type=Path)
    pub.add_argument('target', type=Path)
    pub.add_argument('--revision', required=True)

    pub_all = sub.add_parser('publish-all')
    pub_all.add_argument('artifact_dir', type=Path)
    pub_all.add_argument('target', type=Path)
    pub_all.add_argument('--revision', required=True)

    args = parser.parse_args()
    if args.command == 'record':
        args.output.write_text(json.dumps(record(args.log.read_text(), os.environ), indent=2) + '\n')
    elif args.command == 'record-rust':
        args.output.write_text(json.dumps(record_rust_course(args.log.read_text(), os.environ), indent=2) + '\n')
    elif args.command == 'record-unit':
        args.output.write_text(json.dumps(
            record_unit(args.doc_log.read_text(), args.lib_log.read_text(), os.environ), indent=2) + '\n')
    elif args.command == 'record-pa':
        args.output.write_text(json.dumps(
            record_pa_suite(args.log.read_text(), args.suite, os.environ), indent=2) + '\n')
    elif args.command == 'publish':
        publish(json.loads(args.artifact.read_text()), args.target, args.revision)
    else:
        publish_all(args.artifact_dir, args.target, args.revision)


if __name__ == '__main__':
    main()
