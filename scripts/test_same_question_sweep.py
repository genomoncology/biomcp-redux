"""Judge saved same-question sweep logs through the script's --log entry point."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


def gene(*symbols, resolution='resolved'):
    """A gene card reply in the shape `get gene` prints."""
    if resolution == 'resolved':
        answer = {'resolution': 'resolved', 'gene': {'hgnc_id': symbols[0], 'symbol': 'X'},
                  'match': {'kind': 'symbol', 'text': 'X'}}
    else:
        answer = {'resolution': resolution,
                  'candidates': [{'gene': {'hgnc_id': symbol}} for symbol in symbols]}
    return {'schema': 'biomcp.gene-cards/14', 'status': 'complete', 'query': {'input': ['X']},
            'result': {'items': [{'input': 'X', 'status': 'complete', 'answer': answer}]}}


def page(total):
    """A search page reply in the shape `search trial --count-only` prints."""
    return {'schema': 'biomcp.trial-page/18', 'status': 'complete', 'page': {'total': total},
            'result': {'items': []}}


def variant(*records, resolution='resolved', ids=()):
    return {'schema': 'biomcp.variant-card/16', 'status': 'complete', 'page': {'total': len(records)},
            'result': {'resolution': resolution, 'source': 'myvariant',
                       'candidates': [{'identity': {'ids': list(ids)},
                                       'record': {'namespace': 'unknown', 'id': record}}
                                      for record in records]}}


def counts(*values):
    """An aggregate reply in the shape `search adverse-event --aggregate reactions` prints."""
    return {'schema': 'biomcp.adverse-event-page/7', 'status': 'complete',
            'result': {'reaction_counts': {'items': [{'term': f'R{n}', 'count': value}
                                                     for n, value in enumerate(values)]}}}


def drug(record, name_input):
    return {'schema': 'biomcp.drug-card/7', 'status': 'complete', 'query': {'input': record},
            'result': {'header': {'name_resolution': {'input': name_input, 'basis': 'brand'},
                                  'id': record, 'source': 'mychem'}}}


ABSENT = {'schema': 'biomcp.variant-card/16', 'status': 'absent', 'result': {}}
PARTIAL = {'schema': 'biomcp.drug-label-history/1', 'status': 'partial',
           'incomplete': [{'at': '/result/not_opened', 'source': 'drugsfda'}], 'result': {}}
USAGE = {'schema': 'biomcp.error/5', 'status': 'usage',
         'error': {'code': 'usage.retired', 'message': 'search diseases by name'}}

# Each group, its replies in way order, and the verdict the sweep must give.
GROUPS = {
    'gene.agree': ([gene('HGNC:1097'), gene('HGNC:1097'), USAGE], 'agree'),
    'gene.alias-candidates': ([gene('HGNC:7133', 'HGNC:15840', resolution='candidates'),
                               gene('HGNC:7133')], 'agree'),
    'gene.wrong-candidates': ([gene('HGNC:1', 'HGNC:2', resolution='candidates'),
                               gene('HGNC:3')], 'disagree'),
    'trial.totals': ([page(238), page(238), page(262)], 'disagree'),
    'trial.same-totals': ([page(3792), page(3792)], 'agree'),
    'variant.absent': ([variant('chr1:g.1A>G'), ABSENT], 'disagree'),
    'variant.both-absent': ([ABSENT, ABSENT], 'agree'),
    'variant.candidates-overlap': ([variant('chr7:g.1A>T', 'chr7:g.1A>G', resolution='candidates'),
                                    variant('chr7:g.1A>T')], 'agree'),
    'drug.records': ([drug('5384HK7574', 'trastuzumab deruxtecan'), drug('65597-406', 'Enhertu')],
                     'disagree'),
    'drug.partial': ([PARTIAL, PARTIAL], 'unsettled'),
    'drug.total-against-card': ([page(5), drug('DPT0O3T46P', 'x')], 'disagree'),
    'drug.unreadable': (['thread panicked', drug('DPT0O3T46P', 'x')], 'disagree'),
    'drug.names-nothing': ([{'status': 'complete', 'result': {'note': 'x'}}, drug('DPT0O3T46P', 'x')],
                           'disagree'),
    # A record is the same when two replies share any of its IDs, here the ClinVar ID.
    'variant.other-ids': ([variant('chr7:g.55181378C>T', ids=['rs121434569', 'clinvar:16613']),
                           variant('CA090928', ids=['CA090928', 'clinvar:16613'])], 'agree'),
    'ae.counts': ([counts(5, 3), counts(5, 3)], 'agree'),
    'ae.other-counts': ([counts(5, 3), counts(6, 3)], 'disagree'),
}


class SameQuestionSweep(unittest.TestCase):
    def judge(self, groups, sweep=None):
        with tempfile.TemporaryDirectory() as folder:
            log, path = Path(folder) / 'sweep.log', Path(folder) / 'sweep.json'
            lines = ['   Compiling biomcp']
            for name, (replies, _) in groups.items():
                for index, reply in enumerate(replies):
                    lines.append('SQ ' + json.dumps({'g': name, 'i': index, 'args': ['get'], 'exit': 0,
                                                     'reply': reply}))
            log.write_text('\n'.join(lines) + '\n')
            path.write_text(json.dumps(sweep or {name: [['get']] * len(replies)
                                                 for name, (replies, _) in groups.items()}))
            return subprocess.run([sys.executable, str(ROOT / 'scripts/same_question_sweep.py'),
                                   '--log', str(log), str(path)], capture_output=True, text=True)

    def test_each_group_gets_its_verdict_and_the_last_line_names_the_disagreements(self):
        result = self.judge(GROUPS)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        verdicts = {}
        for line in result.stdout.splitlines():
            if line.startswith('SQ-GROUP '):
                _, verdict, name = line.split(':', 1)[0].split(' ')
                verdicts[name] = verdict
        self.assertEqual(verdicts, {name: verdict for name, (_, verdict) in GROUPS.items()})
        failed = [name for name, (_, verdict) in GROUPS.items() if verdict == 'disagree']
        self.assertEqual(result.stdout.splitlines()[-1],
                         f'same-question sweep: {len(failed)} of {len(GROUPS)} groups disagree: '
                         + ', '.join(failed))
        self.assertIn('SQ-GROUP disagree trial.totals: #0 total 238; #1 total 238; #2 total 262',
                      result.stdout)
        self.assertIn('#1 usage usage.retired', result.stdout)

    def test_agreeing_groups_pass(self):
        groups = {name: group for name, group in GROUPS.items() if group[1] != 'disagree'}
        result = self.judge(groups)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(result.stdout.splitlines()[-1],
                         f'same-question sweep: 0 of {len(groups)} groups disagree')

    def test_a_way_without_a_reply_fails_its_group(self):
        groups = {'trial.same-totals': GROUPS['trial.same-totals']}
        result = self.judge(groups, sweep={'trial.same-totals': [['a'], ['b'], ['c']]})
        self.assertEqual(result.returncode, 1)
        self.assertIn('SQ-GROUP disagree trial.same-totals: 2 of 3 ways replied', result.stdout)

    def test_sweep_file_groups_are_one_question_each(self):
        sweep = json.loads((ROOT / 'tests/same-question-sweep.json').read_text())
        for name, ways in sweep.items():
            with self.subTest(group=name):
                self.assertGreaterEqual(len(ways), 2, 'a group compares at least two ways')
                self.assertEqual(len({json.dumps(way) for way in ways}), len(ways), 'repeated way')


if __name__ == '__main__':
    unittest.main()
