"""Executable Linux walkthrough; temporary fixtures, real PTYs, no personal config changes."""
import argparse
import errno
import fcntl
import json
import os
from pathlib import Path
import re
import select
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import time
import traceback

ROOT = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser()
parser.add_argument('--binary', default=str(ROOT / 'target/debug/drunkcodex'))
parser.add_argument('--output', required=True)
parser.add_argument('--only', default='')
args = parser.parse_args()
BINARY = str(Path(args.binary).resolve())
OUT = Path(args.output)
OUT.mkdir(parents=True, exist_ok=True)
TEMP = Path(tempfile.mkdtemp(prefix='drunkcodex-walkthrough-'))
ENV = {k: v for k, v in os.environ.items() if not k.startswith('DRUNKCODEX_') and k != 'NO_COLOR'}
ENV.update(XDG_CONFIG_HOME=str(TEMP / 'config'), TERM='xterm-256color')
(TEMP / 'config').mkdir()
results = []
serial = 0


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def environment(overrides=None):
    return ENV | (overrides or {})


def run(argv, env=None, cwd=None, binary=None):
    global serial
    serial += 1
    cp = subprocess.run([binary or BINARY, *argv], env=environment(env), cwd=cwd or TEMP,
                        capture_output=True, timeout=12)
    (OUT / f'{serial:03d}-pipe.json').write_text(json.dumps({
        'argv': argv, 'returncode': cp.returncode,
        'stdout': cp.stdout.decode(errors='replace'), 'stderr': cp.stderr.decode(errors='replace')}, indent=2))
    return cp


def size(fd, rows, cols):
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack('HHHH', rows, cols, 0, 0))


def pty_run(flags, child=None, command=None, actions=(), env=None, timeout=8, cols=100, rows=30):
    global serial
    serial += 1
    call_id = serial
    master, slave = os.openpty()
    size(slave, rows, cols)
    before = termios.tcgetattr(slave)
    command = command or [sys.executable, '-u', '-c', child]

    def setup():
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)

    proc = subprocess.Popen([BINARY, *flags, *command], stdin=slave, stdout=slave,
                            stderr=slave, env=environment(env), cwd=TEMP, preexec_fn=setup)
    started = time.monotonic()
    data = bytearray()
    chunks = []
    pending = list(actions)
    expired = False
    try:
        while True:
            elapsed = time.monotonic() - started
            while pending and elapsed >= pending[0][0]:
                _, kind, value = pending.pop(0)
                if kind == 'input':
                    os.write(master, value)
                elif kind == 'size':
                    size(slave, *value)
                    os.killpg(proc.pid, signal.SIGWINCH)
                elif kind == 'signal':
                    proc.send_signal(value)
            if elapsed > timeout:
                expired = True
                proc.terminate()
                try:
                    proc.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait(timeout=2)
                break
            readable, _, _ = select.select([master], [], [], .015)
            if readable:
                try:
                    part = os.read(master, 65536)
                except OSError as exc:
                    if exc.errno != errno.EIO:
                        raise
                    break
                if part:
                    data.extend(part)
                    chunks.append({'seconds': round(elapsed, 4), 'text': part.decode(errors='replace')})
            if proc.poll() is not None:
                while select.select([master], [], [], .04)[0]:
                    part = os.read(master, 65536)
                    if not part:
                        break
                    data.extend(part)
                    chunks.append({'seconds': round(time.monotonic() - started, 4), 'text': part.decode(errors='replace')})
                break
        after = termios.tcgetattr(slave)
    finally:
        if proc.poll() is None:
            proc.terminate()
            proc.wait(timeout=4)
        os.close(master)
        os.close(slave)
    text = data.decode(errors='replace')
    result = {'argv': [*flags, *command], 'returncode': proc.returncode,
              'timed_out': expired, 'terminal_restored': before == after,
              'text': text, 'chunks': chunks}
    (OUT / f'{call_id:03d}-pty.json').write_text(json.dumps(result, indent=2))
    require(not expired, f'PTY timed out: {text!r}')
    require(before == after, 'Terminal attributes were not restored')
    return result


def prompts(text):
    clean = re.sub(r'\x1b\[[0-9;]*m', '', text)
    lines = [line.strip()[1:-1].strip() for line in clean.splitlines()
             if line.strip().startswith('|') and line.strip().endswith('|')]
    return [line for line in lines if line != 'drunkcodex']


BASE = ['--quiet-after', '150ms', '--repeat-after', '200ms', '--max-prompts', '2', '--color', 'never']
CUSTOM = ['--prompt-mode', 'replace', '--prompt', 'Walkthrough prompt.']
QUIET = "import time; print('READY'); time.sleep(.8); print('RESUMED')"


def smoke():
    cp = run(['--version'])
    require(cp.returncode == 0 and cp.stdout.strip() == b'drunkcodex 0.1.0', 'Version mismatch')
    cp = run(['--help'])
    require(cp.returncode == 0, 'Help failed')
    require(all(x in cp.stdout for x in [b'--quiet-after', b'--prompt-pack', b'--off', b'--show-config']), 'Help controls missing')


def diagnostics():
    cp = run(['--show-config'])
    require(cp.returncode == 0, 'Config inspection failed')
    require(b'prompt pack: drinking' in cp.stdout and b'prompt count: 12' in cp.stdout, 'Default pack/count mismatch')
    marker = TEMP / 'diagnostic-must-not-launch'
    cp = run(['--dry-run', sys.executable, '-c', f"open({str(marker)!r}, 'w').close()", 'value with spaces'])
    require(cp.returncode == 0 and not marker.exists(), 'Dry-run launched child or failed')
    require(b'value with spaces' in cp.stdout, 'Argument missing from diagnostics')
    cp = run(['--dry-run', 'codex', '--help'])
    require(cp.returncode == 0 and b'--help' in cp.stdout, 'Codex dry-run failed')


def first_popup():
    result = pty_run(['--quiet-after', '200ms', '--repeat-after', '2s', '--max-prompts', '1', '--color', 'never'] + CUSTOM,
                     child=QUIET)
    require(result['returncode'] == 0 and prompts(result['text']) == ['Walkthrough prompt.'], 'First popup missing or repeated')
    require(result['text'].index('READY') < result['text'].index('| drunkcodex') < result['text'].index('RESUMED'), 'Popup/output order wrong')
    require('+---------------------+' in result['text'], 'Popup border wrong')


def cadence():
    result = pty_run(['--quiet-after', '300ms', '--repeat-after', '350ms', '--max-prompts', '2', '--color', 'never'] + CUSTOM,
                     child="import time; print('FIRST'); time.sleep(1.2); print('RESET'); time.sleep(1.2); print('END')")
    first, second = result['text'].split('RESET', 1)
    require(len(prompts(first)) == 2 and len(prompts(second)) == 2, 'Cap/reset mismatch')
    events = [(chunk['seconds'], chunk['text']) for chunk in result['chunks']]
    start = next(t for t, s in events if 'FIRST' in s)
    emitted = [t for t, s in events if '| drunkcodex' in s]
    require(len(emitted) == 4 and .26 <= emitted[0] - start <= .6, 'First timing outside tolerance')
    require(.3 <= emitted[1] - emitted[0] <= .6, 'Repeat timing outside tolerance')


def input_isolation():
    result = pty_run(BASE + CUSTOM, child="import sys; print('TYPE HERE'); value=input(); print('RECEIVED:'+repr(value))",
                     actions=[(.6, 'input', b'hello from walkthrough'), (.8, 'input', b'\r')])
    require("RECEIVED:'hello from walkthrough'" in result['text'], 'Child input was changed')
    before_input, after_input = result['text'].split('hello from walkthrough', 1)
    require(len(prompts(before_input)) == 2, 'Expected two prompts before typing')
    require(prompts(after_input), 'No prompt appeared while entered text awaited submission')
    require(result['returncode'] == 0, 'Interactive input child failed')


def resize():
    child = """import os, time
last = None
until = time.monotonic() + 1.7
while time.monotonic() < until:
    dimensions = tuple(os.get_terminal_size())
    if dimensions != last:
        print('SIZE:%s,%s' % dimensions, flush=True)
        last = dimensions
    time.sleep(.02)
"""
    result = pty_run(BASE + CUSTOM, child=child,
                     actions=[(.3, 'size', (40, 120)), (.7, 'size', (12, 35)), (1.1, 'size', (30, 100))])
    for dimensions in ['100,30', '120,40', '35,12']:
        require('SIZE:' + dimensions in result['text'], f'Child never received size {dimensions}')
    require(result['returncode'] == 0 and prompts(result['text']), 'Resize ended session or suppressed all prompts')


def interrupt():
    pidfile = TEMP / 'interrupt-child.pid'
    child = f"import os,time; open({str(pidfile)!r},'w').write(str(os.getpid())); print('WAITING'); time.sleep(30)"
    result = pty_run(BASE + CUSTOM, child=child, actions=[(.6, 'input', b'\x03')])
    require(result['returncode'] != 0 and 'WAITING' in result['text'], 'Ctrl-C did not interrupt the child')
    pid = int(pidfile.read_text())
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return
    raise AssertionError(f'Child {pid} survived Ctrl-C')


def off():
    result = pty_run(BASE + CUSTOM + ['--off'], child=QUIET)
    require(not prompts(result['text']) and 'RESUMED' in result['text'] and result['returncode'] == 0, '--off failed')


def color():
    flags = ['--quiet-after', '100ms', '--repeat-after', '2s', '--max-prompts', '1'] + CUSTOM
    for opts, env, styled in [(['--no-color'], {}, False), ([], {'NO_COLOR': '1'}, False),
                              (['--color', 'always'], {'NO_COLOR': '1'}, True), ([], {}, True)]:
        result = pty_run(flags + opts, child=QUIET, env=env)
        require(prompts(result['text']) == ['Walkthrough prompt.'], 'Color test prompt missing')
        require(('\x1b[' in result['text']) == styled, f'Unexpected ANSI behavior: {opts}, {env}')


def packs():
    for pack, count, first in [('drinking', 12, 'Take a sip.'), ('classic', 12, 'Take a sip.'),
                               ('hydration', 8, 'Quiet stretch. Water checkpoint if you want one.'),
                               ('focus', 8, 'Quiet stretch. Review the next small step.')]:
        cp = run(['--prompt-pack', pack, '--show-config'])
        require(f'prompt count: {count}'.encode() in cp.stdout, f'Wrong catalog size: {pack}')
        result = pty_run(['--quiet-after', '50ms', '--repeat-after', '75ms', '--max-prompts', str(count + 1),
                          '--color', 'never', '--prompt-pack', pack],
                         child="import time; print('READY'); time.sleep(1.4)")
        items = prompts(result['text'].split('READY', 1)[1])
        require(len(items) == count + 1 and items[0] == first and items[-1] == first, f'Wrong rotation: {pack}: {items}')
        require(len(set(items[:-1])) == count, f'Duplicate entries: {pack}')


def custom():
    for mode, maximum in [('replace', 2), ('append', 14)]:
        flags = ['--quiet-after', '50ms', '--repeat-after', '75ms', '--max-prompts', str(maximum), '--color', 'never',
                 '--prompt-mode', mode, '--prompt', 'Custom A.', '--prompt', 'Custom B.']
        result = pty_run(flags, child="import time; print('READY'); time.sleep(1.6)")
        items = prompts(result['text'].split('READY', 1)[1])
        require(items[-2:] == ['Custom A.', 'Custom B.'] and len(items) == maximum, f'Custom {mode} mismatch: {items}')


def prompt_files():
    path = TEMP / 'prompts.txt'
    path.write_text('File A.\n\nFile B.\nunsafe\x1b[31m\n')
    flags = BASE + ['--prompt-mode', 'replace', '--prompts-file', str(path)]
    result = pty_run(flags, child=QUIET)
    require(prompts(result['text']) == ['File A.', 'File B.'], 'Prompt file content mismatch')
    require('skipped unsafe prompt line' in result['text'] and '\x1b' not in result['text'], 'Unsafe prompt was not rejected')
    result = pty_run(BASE + ['--prompt-pack', 'focus', '--prompt-mode', 'replace', '--prompts-file', str(TEMP / 'missing.txt')], child=QUIET)
    require('could not be read' in result['text'] and prompts(result['text'])[0].startswith('Quiet stretch. Review'), 'Missing-file fallback failed')


def configuration():
    config_home = TEMP / 'personalization'
    config = config_home / 'drunkcodex/drunkcodex.toml'
    config.parent.mkdir(parents=True)
    config.write_text('[silence]\nquiet_after="150ms"\n[prompts]\nrepeat_after="200ms"\nmax_prompts=2\npack="hydration"\nmode="replace"\ncustom=["From config."]\n[terminal]\ncolor="never"\n')
    env = {'XDG_CONFIG_HOME': str(config_home)}
    cp = run(['--show-config'], env=env)
    require(cp.returncode == 0 and b'quiet after: 150ms' in cp.stdout and b'prompt pack: hydration' in cp.stdout, 'TOML settings missing')
    cp = run(['--show-config'], env=env | {'DRUNKCODEX_QUIET_AFTER': '2s'})
    require(b'quiet after: 2s' in cp.stdout, 'Environment override failed')
    cp = run(['--quiet-after', '3s', '--show-config'], env=env | {'DRUNKCODEX_QUIET_AFTER': '2s'})
    require(b'quiet after: 3s' in cp.stdout, 'CLI precedence failed')
    result = pty_run([], child=QUIET, env=env)
    require(prompts(result['text']) == ['From config.', 'From config.'], 'TOML runtime behavior mismatch')


def invalid():
    marker = TEMP / 'invalid-must-not-launch'
    command = [sys.executable, '-c', f"open({str(marker)!r},'w').close()"]
    for flags in [['--quiet-after', '0s'], ['--quiet-after', 'bad'], ['--repeat-after', '-1s'],
                  ['--max-prompts', '0'], ['--prompt-pack', 'missing'], ['--prompt-mode', 'missing'],
                  ['--prompt', 'bad\x1btext']]:
        cp = run(flags + command)
        require(cp.returncode != 0 and cp.stderr and not marker.exists(), f'Invalid flags accepted: {flags}')
    home = TEMP / 'invalid-config'
    path = home / 'drunkcodex/drunkcodex.toml'
    path.parent.mkdir(parents=True)
    path.write_text('[prompts\n')
    cp = run(command, env={'XDG_CONFIG_HOME': str(home)})
    require(cp.returncode != 0 and cp.stderr and not marker.exists(), 'Malformed config launched child')
    cp = run(['not-a-real-command-drunkcodex-uat'])
    require(cp.returncode != 0 and b'PATH' in cp.stderr and b'attempted command' in cp.stderr, 'Missing-command guidance absent')


def forwarding():
    values = ['value with spaces', '--off', "literal'quote", '', '$(literal)']
    code = "import json,os,sys; print(json.dumps({'args':sys.argv[1:], 'cwd':os.getcwd(), 'env':os.environ['UAT_VALUE']})); sys.exit(37)"
    for delimiter in [[], ['--']]:
        cp = run(delimiter + [sys.executable, '-c', code, *values], env={'UAT_VALUE': 'walkthrough-only'})
        data = json.loads(cp.stdout)
        require(cp.returncode == 37 and data == {'args': values, 'cwd': str(TEMP), 'env': 'walkthrough-only'}, 'Launch contract mismatch')


def fallback():
    cp = run(BASE + CUSTOM + [sys.executable, '-u', '-c', "import sys,time; print('OUT'); print('ERR',file=sys.stderr); time.sleep(.8); print('DONE'); sys.exit(17)"])
    require(cp.returncode == 17 and cp.stdout == b'OUT\nDONE\n' and cp.stderr == b'ERR\n', 'Redirected output contaminated or exit code lost')


CASES = [(1, 'Version and help', smoke), (2, 'Config and dry-run', diagnostics),
         (4, 'First popup', first_popup), (5, 'Timing cap reset', cadence),
         (6, 'Input isolation', input_isolation), (8, 'Resize relay', resize),
         (9, 'Ctrl-C and terminal restoration', interrupt), (10, 'Off', off),
         (11, 'Color controls', color), (12, 'Packs and full rotation', packs),
         (13, 'Custom append and replace', custom), (14, 'Prompt files', prompt_files),
         (15, 'Config precedence and runtime', configuration), (16, 'Invalid input', invalid),
         (17, 'Argument environment exit forwarding', forwarding), (18, 'Redirected fallback', fallback)]
selected = {int(n) for n in args.only.split(',') if n}
for number, name, test in CASES:
    if selected and number not in selected:
        continue
    first = serial + 1
    start = time.monotonic()
    try:
        test()
        record = {'test': number, 'name': name, 'result': 'pass'}
    except Exception as exc:
        record = {'test': number, 'name': name, 'result': 'issue', 'error': str(exc), 'traceback': traceback.format_exc()}
    record.update(seconds=round(time.monotonic() - start, 3), evidence_calls=list(range(first, serial + 1)))
    results.append(record)
    (OUT / 'results.json').write_text(json.dumps({'binary': BINARY, 'fixtures': str(TEMP), 'results': results}, indent=2))
    print(json.dumps({k: v for k, v in record.items() if k not in ['traceback', 'evidence_calls']}), flush=True)
sys.exit(1 if any(row['result'] != 'pass' for row in results) else 0)
