from codex_observation import expected_reply, native_id, redact_text


class ProbeStop(Exception):
    pass


def required_id(value):
    if not native_id(value):
        raise ProbeStop('missing_or_invalid_native_id')
    return value


class Observation:
    def __init__(self):
        self.events = []
        self.thread_id = None
        self.turn_id = None

    def bind_thread(self, thread):
        self.thread_id = required_id(thread.get('id'))
        self.validate_ids()

    def bind_turn(self, turn):
        self.turn_id = required_id(turn.get('id'))
        self.validate_ids()

    def validate_ids(self):
        for event in self.events:
            for key, expected in [('thread_id', self.thread_id), ('turn_id', self.turn_id)]:
                if expected and key in event and event[key] != expected:
                    raise ProbeStop('mismatched_' + key)

    def consume(self, message):
        method, params = message['method'], message.get('params', {})
        if not isinstance(params, dict):
            raise ProbeStop('invalid_notification_params')
        event = {'method': redact_text(method)}
        if method == 'thread/started':
            event['thread_id'] = required_id(params.get('thread', {}).get('id'))
        elif method in ['turn/started', 'turn/completed']:
            turn = params.get('turn', {})
            event.update(thread_id=required_id(params.get('threadId')),
                         turn_id=required_id(turn.get('id')), status=turn.get('status'))
            if turn.get('error'):
                event['error'] = redact_text(str(turn['error'].get('message', '<native error>')))
            for item in turn.get('items', []):
                self.check_item(item)
        elif method in ['item/started', 'item/completed']:
            item = params.get('item', {})
            self.check_item(item)
            event.update(thread_id=required_id(params.get('threadId')),
                         turn_id=required_id(params.get('turnId')),
                         item_id=required_id(item.get('id')), item_type=item.get('type'))
            if method == 'item/completed' and item.get('type') == 'agentMessage':
                event['text'] = 'ZENRO_OK' if expected_reply(item.get('text')) else '<OMITTED>'
        elif method == 'thread/tokenUsage/updated':
            event['thread_id'] = required_id(params.get('threadId'))
            event['turn_id'] = required_id(params.get('turnId'))
            usage = params.get('tokenUsage', {})
            event['usage'] = {group: {k: v for k, v in usage.get(group, {}).items()
                                      if type(v) is int} for group in ['total', 'last']}
        elif method == 'error':
            event['error'] = redact_text(str(params.get('error', {}).get('message', '<native error>')))
        self.events.append(event)
        self.validate_ids()

    @staticmethod
    def check_item(item):
        if item.get('type') not in ['userMessage', 'agentMessage', 'reasoning']:
            raise ProbeStop('unexpected_tool_or_item')

    def terminal(self):
        return any(event['method'] == 'turn/completed' for event in self.events)

    def result(self):
        kinds = [event['method'] for event in self.events]
        terminal = [event for event in self.events if event['method'] == 'turn/completed']
        replies = [event for event in self.events if event['method'] == 'item/completed'
                   and event.get('item_type') == 'agentMessage']
        ordered = False
        try:
            reply_index = self.events.index(replies[0])
            ordered = (kinds.index('thread/started') < kinds.index('turn/started')
                       < reply_index < kinds.index('turn/completed'))
        except (ValueError, IndexError):
            pass
        success = (self.thread_id is not None and self.turn_id is not None and ordered
                   and kinds.count('thread/started') == 1 and kinds.count('turn/started') == 1
                   and len(terminal) == 1 and terminal[0]['status'] == 'completed'
                   and 'error' not in terminal[0] and 'error' not in kinds
                   and len(replies) == 1 and replies[0].get('text') == 'ZENRO_OK')
        return {'native_thread_id': self.thread_id, 'native_turn_id': self.turn_id,
                'native_terminal': terminal, 'terminal_reply_matches': success,
                'notification_methods': kinds}
