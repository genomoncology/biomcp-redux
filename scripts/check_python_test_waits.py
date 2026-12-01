"""Find Python wait arguments and CLI options using Python's own syntax tree."""

import ast
import re
from textwrap import dedent

TIMEOUT_KEY = re.compile(r'^(?:timeout|read_timeout_seconds|deadline_seconds|delay_seconds|'
                         r'(?:command_timeout|sync_timeout|mcp_queue_wait|pdf_slot_wait|transcript_fit|'
                         r'auto_sync_retry|hosted_bundle_recheck|hosted_bundle_refresh_interval)_seconds)$')
CLI_OPTIONS = {'--timeout', '--max-time', '--deadline', '--time-limit'}
REPLAY_FIELDS = {'delay_ms', 'retry_after_ms'}
TIMEOUT_POSITION = {
    'as_completed': 1,
    'Barrier': 2,
    'case_suite': 4,
    'communicate': 1,
    'create_connection': 1,
    'urlopen': 2,
    'wait_for': 1,
}


def called_name(node):
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        return node.attr
    return ''


def is_clock(node):
    return (isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
            and isinstance(node.func.value, ast.Name) and node.func.value.id == 'time'
            and node.func.attr in {'monotonic', 'time', 'perf_counter'})


def is_none(node):
    return isinstance(node, ast.Constant) and node.value is None


def arguments(node):
    if isinstance(node, ast.keyword) and node.arg and TIMEOUT_KEY.fullmatch(node.arg):
        yield node.value, f'{node.arg}='
    if isinstance(node, ast.Call):
        name = called_name(node.func)
        if name in {'sleep', 'settimeout', 'wait', 'join'} and node.args:
            value = node.args[0]
            receiver = node.func.value if isinstance(node.func, ast.Attribute) else None
            string_method = isinstance(receiver, ast.Constant) and isinstance(receiver.value, str)
            path_method = isinstance(receiver, ast.Attribute) and receiver.attr in {'path', 'pathsep'}
            async_wait = name == 'wait' and isinstance(receiver, ast.Name) and receiver.id == 'asyncio'
            join_wait = name != 'join' or (
                isinstance(value, ast.Constant) and isinstance(value.value, (int, float))
                or isinstance(value, ast.Name) and 'timeout' in value.id
                or isinstance(value, ast.Call) and called_name(value.func) == 'machine_wait'
            )
            if join_wait and not (string_method or path_method or async_wait):
                yield value, f'{name}('
        position = TIMEOUT_POSITION.get(name)
        if position is not None and len(node.args) > position:
            yield node.args[position], f'{name}('
        if name == 'add_argument' and node.args and any(is_option(arg) for arg in node.args):
            for keyword in node.keywords:
                if keyword.arg == 'default':
                    yield keyword.value, f'{ast.unparse(node.args[0])} default='
    if isinstance(node, ast.BinOp) and is_clock(node.left):
        if isinstance(node.op, ast.Add) or not isinstance(node.right, ast.Name):
            if isinstance(node.op, (ast.Add, ast.Sub)):
                yield node.right, 'clock + ' if isinstance(node.op, ast.Add) else 'clock - '
    if isinstance(node, (ast.Tuple, ast.List)):
        for option, value in zip(node.elts, node.elts[1:]):
            if is_option(option):
                yield value, f'{ast.unparse(option)} '
    if isinstance(node, ast.Dict):
        for key, value in zip(node.keys, node.values):
            if (isinstance(key, ast.Constant) and isinstance(key.value, str)
                    and TIMEOUT_KEY.fullmatch(key.value)
                    and not isinstance(value, ast.Compare)):
                yield value, f'{key.value}:'


def is_option(node):
    return isinstance(node, ast.Constant) and isinstance(node.value, str) and node.value in CLI_OPTIONS


def python_sites(content, *, embedded=False):
    sites = []
    for node in ast.walk(ast.parse(content)):
        if (not embedded and isinstance(node, ast.Constant) and isinstance(node.value, str)
                and '\n' in node.value
                and re.search(r'(?m)^(?:from|import) [a-zA-Z_]', dedent(node.value))):
            try:
                literal = python_sites(dedent(node.value), embedded=True)
            except SyntaxError:
                pass
            else:
                sites.extend((node.lineno + line - 1, category, expression)
                             for line, category, expression in literal)
        if isinstance(node, ast.Constant) and isinstance(node.value, str):
            if node.value.split('=', 1)[0] in CLI_OPTIONS and '=' in node.value:
                sites.append((node.lineno, 'fixed', node.value))
        if isinstance(node, ast.Dict):
            for key, value in zip(node.keys, node.values):
                if isinstance(key, ast.Constant) and key.value in REPLAY_FIELDS:
                    sites.append((value.lineno, 'virtual', f'{key.value}: {ast.unparse(value)}'))
        for value, prefix in arguments(node):
            if is_none(value):
                continue
            machine = isinstance(value, ast.Call) and called_name(value.func) == 'machine_wait'
            sites.append((value.lineno, 'machine' if machine else 'fixed', prefix + ast.unparse(value)))
    return sorted(sites)
