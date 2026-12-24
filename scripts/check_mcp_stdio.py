import json
import subprocess
import sys
from pathlib import Path

exe = Path(sys.argv[1]).resolve(strict=True)
requests = [
    {'jsonrpc': '2.0', 'id': 1, 'method': 'initialize', 'params': {'protocolVersion':'2024-11-05','capabilities':{},'clientInfo':{'name':'p0-check','version':'1'}}},
    {'jsonrpc': '2.0', 'method': 'notifications/initialized'},
    {'jsonrpc': '2.0', 'id': 2, 'method': 'tools/list'},
    {'jsonrpc': '2.0', 'id': 3, 'method': 'tools/call', 'params': {'name':'health','arguments':{}}},
    {'jsonrpc': '2.0', 'id': 4, 'method': 'tools/call', 'params': {'name':'approve','arguments':{}}},
]
p = subprocess.run([str(exe)], input=''.join(json.dumps(x)+'\n' for x in requests), text=True, capture_output=True, timeout=20, check=True)
responses = {x['id']: x for x in map(json.loads, p.stdout.splitlines())}
assert set(responses) == {1,2,3,4}, responses
assert responses[1]['result']['protocolVersion'] == '2024-11-05'
assert [x['name'] for x in responses[2]['result']['tools']] == ['health']
health = json.loads(responses[3]['result']['content'][0]['text'])
assert health['ok'] and health['app'] == 'Player Notes'
assert responses[4]['error']['code'] == -32602
print('MCP STDIO process: initialize, list, health, approve rejection PASS')
