"""Read Rust timing expressions across lines without matching comments or prose."""

from bisect import bisect_right
import re

TOKENS = re.compile(
    r'//[^\n]*|/\*.*?\*/|(?:b|c)?r(?P<hashes>\#*)"(?s:.*?)"(?P=hashes)|'
    r'(?:b|c)?"(?:\\.|[^"\\])*"|b?\'(?:\\.|[^\'\\])\'|'
    r'[a-zA-Z_][a-zA-Z_0-9]*|\d[\w.]*|::|[<>=!]=|&&|\|\||[^\s]',
    re.DOTALL,
)
CLI_EQUALS = re.compile(r'^"--(?:timeout|max-time|deadline|time-limit)=[0-9.]+"$')
OPEN = {'(': ')', '[': ']', '{': '}'}
CLOSE = set(OPEN.values())
DURATION_CALLS = {
    'deadline', 'command_deadline', 'source_command_deadline', 'source_budget',
    'with_budget', 'start', 'bounded_budget', 'budget_for',
    'recv_timeout', 'wait_timeout', 'wait_deadline', 'set_read_timeout', 'set_write_timeout',
    'connect_timeout', 'with_reply_timeout', 'park_timeout', 'sleep', 'sleep_until',
    'timeout_at', 'timeout', 'busy_timeout', 'register_timeout',
}
TIMING_FIELDS = re.compile(
    r'(?:^|_)(?:budget|deadline|deadlines|timeout|timeouts|time_limit)(?:$|_(?:ms|seconds|secs)$)'
    r'|^(?:mcp_queue_wait|pdf_slot_wait|transcript_fit|auto_sync_retry|'
    r'hosted_bundle_recheck|hosted_bundle_refresh_interval)_seconds$'
)
CONFIG_IN_STRING = re.compile(
    r'(?:^|[,{])\s*"([^"]+)"\s*:\s*([0-9.]+)'
)
REPLAY_FIELDS = {'"delay_ms"', '"retry_after_ms"'}
CONSTRUCTORS = {'new', 'from_secs', 'from_millis', 'from_micros', 'from_nanos',
                'from_secs_f32', 'from_secs_f64', 'from_hours', 'from_days'}


def delimiters(tokens):
    pairs = {}
    opened = []
    for index, token in enumerate(tokens):
        if token in OPEN:
            opened.append(index)
        elif token in CLOSE and opened and OPEN[tokens[opened[-1]]] == token:
            pairs[opened.pop()] = index
    return pairs


def attributes(tokens, end):
    index = 0
    while index < len(tokens):
        group = []
        while tokens[index:index + 2] == ['#', '['] and index + 1 in end:
            close = end[index + 1]
            group.append(tokens[index + 2:close])
            index = close + 1
        if group:
            yield index, group
        index += 1


def test_condition(tokens):
    if tokens == ['test']:
        return True
    if len(tokens) < 4 or tokens[0] not in {'all', 'any'} or tokens[1] != '(':
        return False
    end = delimiters(tokens)
    if end.get(1) != len(tokens) - 1:
        return False
    conditions = []
    first = 2
    while first < end[1]:
        stop = value_end(tokens, end, first, {',', ')'})
        conditions.append(test_condition(tokens[first:stop]))
        first = stop + 1
    return bool(conditions) and (any(conditions) if tokens[0] == 'all' else all(conditions))


def test_attributes(group):
    return any(attribute in (['test'], ['tokio', '::', 'test'])
               or (attribute[:2] == ['cfg', '('] and test_condition(attribute[2:-1]))
               for attribute in group)


def test_modules(path, content):
    """Find test-only modules declared in a separate Rust source file."""
    if 'mod' not in content or 'cfg' not in content or 'test' not in content:
        return
    tokens = [match[0] for match in source_tokens(content)]
    end = delimiters(tokens)
    for index, group in attributes(tokens, end):
        if not test_attributes(group):
            continue
        if tokens[index:index + 1] == ['pub']:
            index += 1
            if tokens[index:index + 1] == ['(']:
                index = end[index] + 1
        if tokens[index:index + 1] != ['mod'] or tokens[index + 2:index + 3] != [';']:
            continue
        file = next((attr[2].strip('"') for attr in group
                     if len(attr) == 3 and attr[:2] == ['path', '=']), None)
        if file is not None:
            yield path.parent.joinpath(file).resolve()
            continue
        module = tokens[index + 1]
        parent = path.parent if path.name in {'lib.rs', 'main.rs', 'mod.rs', 'build.rs'} else path.with_suffix('')
        yield parent.joinpath(module + '.rs')
        yield parent.joinpath(module, 'mod.rs')


def test_indexes(path, tokens, end, external):
    if (external or '/tests/' in path or '/biomcp-test-support/' in path
            or path.endswith(('_tests.rs', '/tests.rs', '/native_contracts.rs'))):
        return range(len(tokens))
    selected = set()
    for index, group in attributes(tokens, end):
        if not test_attributes(group):
            continue
        stop = index
        while stop < len(tokens) and tokens[stop] not in ('{', ';'):
            stop = end.get(stop, stop) + 1
        if stop < len(tokens):
            selected.update(range(index, end.get(stop, stop) + 1))
    return sorted(selected)


def value_end(tokens, end, first, stops):
    index = first
    while index < len(tokens) and tokens[index] not in stops:
        index = end.get(index, index) + 1
    return index


def call_end(tokens, end, index):
    name = tokens[index]
    if tokens[index + 1] != '(' or index + 1 not in end:
        return None
    previous = tokens[index - 2:index]
    if name == 'start' and previous not in (['Deadline', '::'], ['CommandDeadline', '::']):
        return None
    if name == 'deadline' and (not previous or previous[-1] != '.'):
        return None
    if tokens[index - 1] == 'fn' or tokens[index + 2] in (')', 'None'):
        return None
    return end[index + 1] + 1


def timing_span(tokens, end, index):
    name = tokens[index]
    next_token = tokens[index + 1]
    if name == 'machine_wait' and next_token == '(' and tokens[index - 1] != 'fn':
        return end[index + 1] + 1
    if name in DURATION_CALLS and next_token == '(':
        return call_end(tokens, end, index)
    if name == 'source_deadlines' and tokens[index + 1:index + 4] == ['.', 'insert', '(']:
        return end[index + 3] + 1
    if CLI_EQUALS.match(name):
        return index + 1
    if name in {'"--timeout"', '"--time-limit"', '"--deadline"', '"--max-time"'} and next_token == ',':
        return value_end(tokens, end, index + 2, {',', '}', ']', ')', ';'})
    if name in REPLAY_FIELDS and tokens[index + 1:index + 3] == [']', '=']:
        return value_end(tokens, end, index + 3, {';', '}'})
    if name in REPLAY_FIELDS and next_token == ':':
        return value_end(tokens, end, index + 2, {',', '}', ';'})
    if name == 'Duration' and next_token == '::':
        constructor = tokens[index + 2]
        if constructor in CONSTRUCTORS and tokens[index + 3] == '(':
            return end[index + 3] + 1
        if constructor in {'ZERO', 'MAX'}:
            return index + 3
    if TIMING_FIELDS.search(name.strip('"')) and next_token == ':':
        if tokens[index + 2] == 'None':
            return None
        if tokens[index + 2] in {'Duration', 'Option', 'bool', 'i32', 'i64', 'u32', 'u64', 'usize',
                                  'NonZeroU32', 'NonZeroU64', 'HashMap', 'BTreeMap'} and (
                tokens[index + 3] != '::' or tokens[index + 4] not in CONSTRUCTORS | {'ZERO', 'MAX'}):
            return None
        return value_end(tokens, end, index + 2, {',', '}', ')', ';'})
    return None


def is_machine_wait(tokens, end, index, stop):
    name = tokens[index]
    if name == 'machine_wait':
        return True
    first = index + 2
    last = stop if tokens[index + 1] == ':' else stop - 1
    if name in {'start', 'timeout', 'timeout_at'} and tokens[index + 1] == '(':
        last = min(last, value_end(tokens, end, first, {',', ')'}))
    if name in {'source_budget', 'source_command_deadline'}:
        first = value_end(tokens, end, first, {','}) + 1
    if name == 'source_deadlines' and tokens[index + 1] == '.':
        first = value_end(tokens, end, index + 4, {','}) + 1
    if last > first and tokens[last - 1] == ',':
        last -= 1
    if tokens[first:first + 2] == ['Some', '('] and end[first + 1] == last - 1:
        first += 2
        last -= 1
    for module in ('biomcp_test_support', 'wait'):
        if tokens[first:first + 2] == [module, '::']:
            first += 2
    if name == 'source_deadlines' and first < last and tokens[first] == '[':
        suffix = tokens[end[first] + 1:last]
        return suffix in ([], ['.', 'into', '(', ')']) and all(
            source_deadline_waits(tokens, end, first))
    return machine_value(tokens, end, first, last)


def machine_value(tokens, end, first, last):
    return (tokens[first:first + 2] == ['machine_wait', '(']
            and end.get(first + 1) == last - 1)


def source_deadline_waits(tokens, end, array):
    index = array + 1
    while index < end[array]:
        if tokens[index] != '(':
            yield False
            return
        close = end[index]
        duration = value_end(tokens, end, index + 1, {','}) + 1
        yield machine_value(tokens, end, duration, close)
        index = close + 1 + (tokens[close + 1] == ',')


def const_start(tokens, index):
    first = index
    while first >= 2 and tokens[first - 1] == '::':
        first -= 2
    if first >= 5 and tokens[first - 2:first] == ['Duration', '=']:
        type_start = first - 2
        while type_start >= 2 and tokens[type_start - 1] == '::':
            type_start -= 2
        if type_start >= 3 and tokens[type_start - 3] == 'const':
            return type_start - 3
    return index


def source_tokens(content):
    return [match for match in TOKENS.finditer(content) if not match[0].startswith(('//', '/*'))]


def rust_sites(path, content, *, external=False):
    matches = source_tokens(content)
    tokens = [match[0] for match in matches]
    end = delimiters(tokens)
    lines = [match.start() for match in re.finditer(r'\n', content)]
    covered = -1
    for index in test_indexes(path, tokens, end, external):
        if index < covered or index + 4 >= len(tokens):
            continue
        line = bisect_right(lines, matches[index].start()) + 1
        stop = timing_span(tokens, end, index)
        if stop is None or stop <= index:
            token = tokens[index].replace('\"', '"')
            for setting in CONFIG_IN_STRING.finditer(token):
                if TIMING_FIELDS.search(setting[1]):
                    yield line + token.count('\n', 0, setting.start()), 'fixed', ' '.join(setting.groups())
            continue
        covered = stop
        first = const_start(tokens, index) if tokens[index] == 'Duration' else index
        expression_tokens = tokens[first:stop]
        category = 'fixed'
        if tokens[index] in REPLAY_FIELDS:
            category = 'virtual'
        elif is_machine_wait(tokens, end, index, stop):
            category = 'machine'
        yield line, category, ' '.join(expression_tokens)
