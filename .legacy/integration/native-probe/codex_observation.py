import json
import re
from pathlib import Path


def redact_text(text):
    text = text.replace(str(Path.home()), '<HOME>')
    text = re.sub(r'(?i)Bearer\s+\S+', 'Bearer <REDACTED>', text)
    text = re.sub(r'(?i)(?:sk-|sess-)[A-Za-z0-9_-]+', '<REDACTED>', text)
    text = re.sub(r'eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_.-]+', '<REDACTED>', text)
    text = re.sub(r'[\w.+-]+@[\w.-]+\.[A-Za-z]{2,}', '<EMAIL>', text)
    text = re.sub(r'(https?://[^\s?]+)\?\S+', r'\1?<REDACTED>', text)
    text = re.sub(r'(?i)((?:api[_-]?key|token|password|authorization)\s*[:=]\s*)\S+', r'\1<REDACTED>', text)
    text = re.sub(r'[0-9a-fA-F]{8}(?:-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}', '<OPAQUE_ID>', text)
    return text[:1000]


def diagnostic_error(line):
    if line.startswith(('Error:', 'ERROR:', 'error:')):
        return redact_text(line)
    if ' ERROR ' in line:
        return redact_text(line.split(' ERROR ', 1)[1])
    return None


def native_id(value):
    if isinstance(value, str) and re.fullmatch(r'[A-Za-z0-9_.:-]{1,128}', value):
        return value
    return None


def expected_reply(value):
    return isinstance(value, str) and value.strip() == 'ZENRO_OK'


def projected_event(event):
    result = {'type': redact_text(str(event.get('type', '<missing>')))}
    for key in ['thread_id', 'turn_id', 'id']:
        if key in event:
            result[key] = native_id(event[key])
    item = event.get('item')
    if isinstance(item, dict):
        result['item'] = {'id': native_id(item.get('id')), 'type': redact_text(str(item.get('type', '')))[:100]}
        if item.get('type') == 'agent_message':
            result['item']['text'] = 'ZENRO_OK' if expected_reply(item.get('text')) else '<OMITTED>'
    if isinstance(event.get('usage'), dict):
        result['usage'] = {k: v for k, v in event['usage'].items() if isinstance(v, int)}
    if isinstance(event.get('error'), dict):
        result['error'] = {'message': redact_text(str(event['error'].get('message', '')))}
    if 'message' in event:
        result['message'] = redact_text(str(event['message']))
    result['omitted_fields'] = sorted(set(event) - set(result))
    return result


def ordered_turn(events):
    kinds = [event['type'] for event in events]
    try:
        reply_index = next(index for index, event in enumerate(events)
                           if event['type'] == 'item.completed'
                           and event.get('item', {}).get('type') == 'agent_message')
        return kinds.index('thread.started') < kinds.index('turn.started') < reply_index < kinds.index('turn.completed')
    except (ValueError, StopIteration):
        return False


class Observation:
    def __init__(self):
        self.events = []
        self.parse_errors = 0
        self.unexpected_tool = False
        self.reply_matches = []
        self.ids = {'thread_id': set(), 'turn_id': set(), 'item_id': set()}

    def consume(self, line):
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            self.parse_errors += 1
            return
        if not isinstance(event, dict) or not isinstance(event.get('type'), str):
            self.parse_errors += 1
            return
        self.events.append(projected_event(event))
        for key in ['thread_id', 'turn_id']:
            if native_id(event.get(key)):
                self.ids[key].add(event[key])
        item = event.get('item')
        if isinstance(item, dict):
            if native_id(item.get('id')):
                self.ids['item_id'].add(item['id'])
            if item.get('type') not in ['agent_message', 'reasoning']:
                self.unexpected_tool = True
            if event['type'] == 'item.completed' and item.get('type') == 'agent_message':
                self.reply_matches.append(expected_reply(item.get('text')))

    def result(self, exit_code, stop_reason=None):
        types = [event['type'] for event in self.events]
        success = (exit_code == 0 and stop_reason is None and not self.parse_errors
                   and not self.unexpected_tool and len(self.ids['thread_id']) == 1
                   and 'turn.started' in types and types.count('turn.completed') == 1
                   and not any(kind in types for kind in ['turn.failed', 'error'])
                   and self.reply_matches == [True] and ordered_turn(self.events))
        disposition = 'unknown'
        if success:
            disposition = 'passed_local_cli_probe'
        elif stop_reason is None and any(kind in types for kind in ['turn.failed', 'error']):
            disposition = 'native_failure_observed'
        return {'disposition': disposition, 'exit_code': exit_code, 'stop_reason': stop_reason,
                'native_event_types': types, 'native_thread_ids': sorted(self.ids['thread_id']),
                'native_turn_ids': sorted(self.ids['turn_id']), 'native_item_ids': sorted(self.ids['item_id']),
                'expected_reply_observed': self.reply_matches == [True],
                'unexpected_tool_event': self.unexpected_tool, 'parse_errors': self.parse_errors,
                'terminal_events': [event for event in self.events if event['type'] in ['turn.completed', 'turn.failed', 'error']]}
