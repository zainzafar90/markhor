import random

KINDS = ['text', 'code', 'tool', 'diff', 'error', 'compaction', 'artifact']
WORDS = ['session', 'durable', 'cursor', 'stream', 'review', 'queue', 'workspace',
         'checkpoint', 'render', 'approval', 'observe', 'history', 'سلام', '東京', '🪷']


def message(seed, number):
    rng = random.Random(seed + number * 7919)
    kind = KINDS[number % len(KINDS)]
    length = rng.choices([18, 60, 160, 300], [50, 32, 15, 3])[0]
    text = ' '.join(rng.choices(WORDS, k=length))
    if kind == 'code':
        text = '```ts\nconst cursor = "stable";\n' + text + '\n```'
    elif kind == 'diff':
        text = '@@ transcript.ts @@\n- loadEntireHistory()\n+ readRecentPage(cursor)\n' + text
    elif kind == 'tool':
        text = 'Tool output incomplete · ' + text
    elif kind == 'error':
        text = 'Fixture error: interrupted output · ' + text
    elif kind == 'compaction':
        text = 'Observed native compaction marker · display history retained.'
    elif kind == 'artifact':
        text = 'Deleted artifact reference · unavailable; no replacement fabricated.'
    if number % 97 == 0:
        text += '\n```partial fence'
    return kind, text[:3800]


def asset_lines(asset):
    if asset == 'code':
        for number in range(10000):
            yield f'export const checkpoint{number} = {{ cursor: {number}, label: "سلام 🪷" }};'
    elif asset == 'diff':
        for number in range(20000):
            prefix = '+' if number % 2 else '-'
            yield f'{prefix} line {number}: preserve cursor, ownership and durable history'
    elif asset == 'single-line':
        yield 'enormous single line: ' + 'x' * 128000
