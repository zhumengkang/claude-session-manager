import fs from 'node:fs';
import path from 'node:path';
import { spawn, execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { connectCdp, assert } from '../cdp.mjs';

const configPath = path.resolve(process.argv[2] || '');
const appPath = path.resolve(process.argv[3] || '');
const mode = process.argv[4] || '';
if (process.platform !== 'win32' || !fs.existsSync(configPath) || !fs.existsSync(appPath)
  || !['expect-unconfirmed', 'expect-open'].includes(mode)) {
  throw new Error('Usage: windows-ps1-smoke.mjs FIXTURE_JSON CSM_APP_EXE expect-unconfirmed|expect-open');
}
const config = JSON.parse(fs.readFileSync(configPath, 'utf8'));
const here = path.dirname(fileURLToPath(import.meta.url));
const port = Number(process.env.CSM_WINDOWS_CDP_PORT || 19437);
const ps1Directory = path.join(config.root, "ps1 provider space;&'A");
const ps1Path = path.join(ps1Directory, 'claude.ps1');
const ps1Log = path.join(config.root, 'ps1-provider-log.json');
fs.mkdirSync(ps1Directory, { recursive: true });
fs.writeFileSync(ps1Path, String.raw`param([Parameter(ValueFromRemainingArguments=$true)][string[]]$CsmArgs)
$sessionId = if ($CsmArgs.Count -gt 0) { $CsmArgs[-1] } else { '' }
$record = [ordered]@{
  pid = $PID
  provider = 'claude'
  sessionId = $sessionId
  arguments = $CsmArgs
  cwd = (Get-Location).Path
  claudeConfigDir = $env:CLAUDE_CONFIG_DIR
  fixtureLog = $env:CSM_PS1_FIXTURE_LOG
  executionPolicy = (Get-ExecutionPolicy -Scope Process).ToString()
  script = $PSCommandPath
}
$record | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $env:CSM_PS1_FIXTURE_LOG -Encoding UTF8
while ($true) { Start-Sleep -Milliseconds 200 }
`);
const env = {
  ...process.env,
  PATH: `${config.cliDir};${config.nodeHome};${process.env.PATH}`,
  CLAUDE_CONFIG_DIR: config.claudeDir,
  CODEX_HOME: config.codexDir,
  CSM_CACHE_DIR: config.cacheDir,
  CSM_DEBUG_LOG: config.debugLog,
  CSM_UPDATE_CONFIG_DIR: config.updateConfigDir,
  CSM_FIXTURE_CONFIG: configPath,
  CSM_FIXTURE_TOKEN: config.token,
  CSM_CLAUDE_CLI: ps1Path,
  CSM_PS1_FIXTURE_LOG: ps1Log,
  WEBVIEW2_USER_DATA_FOLDER: config.webviewDir,
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
};
const captureBaseline = name => {
  const output = path.join(config.root, `${name}.json`);
  execFileSync('powershell.exe', [
    '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(here, 'terminal-baseline.ps1'),
    '-OutputPath', output,
  ], { encoding: 'utf8', timeout: 45000, windowsHide: true });
  return JSON.parse(fs.readFileSync(output, 'utf8').replace(/^﻿/, ''));
};
const baselineBefore = captureBaseline('terminal-external-baseline-before');
if (process.env.CSM_TEST_EXCLUDE_TERMINAL_HWND) {
  assert(baselineBefore.exclusion_source === 'environment' && baselineBefore.excluded_terminal_window,
    'Parallels console-owner Terminal is excluded from the PS1 baseline');
}
const appLog = fs.openSync(path.join(config.root, 'app-process.log'), 'a');
const app = spawn(appPath, [], { env, stdio: ['ignore', appLog, appLog], windowsHide: false });
fs.closeSync(appLog);
let appSpawnError;
app.once('error', error => { appSpawnError = error; });
let cdp;
let failure;
let batchAttempted = false;
let providerLog = null;
let native = null;
const appExited = () => app.exitCode !== null || app.signalCode !== null;
const waitForAppExit = timeoutMs => new Promise(resolve => {
  if (appExited()) return resolve(true);
  const timer = setTimeout(() => resolve(appExited()), timeoutMs);
  app.once('exit', () => { clearTimeout(timer); resolve(true); });
});
const providerAlive = pid => {
  try { process.kill(pid, 0); return true; } catch (error) { return error.code === 'EPERM'; }
};
try {
  let connected = false;
  for (let attempt = 0; attempt < 120 && !connected; attempt++) {
    try {
      const response = await fetch(`http://127.0.0.1:${port}/json/list`);
      if (response.ok && (await response.json()).some(target => target.type === 'page')) connected = true;
    } catch {}
    if (appSpawnError) break;
    if (!connected) await new Promise(resolve => setTimeout(resolve, 250));
  }
  if (appSpawnError) throw appSpawnError;
  assert(connected, 'Actual Windows WebView2 exposes the isolated PS1 CDP port');
  cdp = await connectCdp(port, 45000);
  await cdp.waitFor(`typeof providerStates !== 'undefined' && providerStates.claude.loaded && document.querySelectorAll('.session-item').length === 3`, 30000);
  const session = await cdp.evaluate(`providerStates.claude.allSessions.find(item => item.title.endsWith('Alpha'))`);
  assert(session?.session_id, 'Synthetic Claude Alpha session is available');
  batchAttempted = true;
  const outcome = await cdp.evaluate(`(async () => {
    try {
      const result = await invoke('open_sessions_terminal', { sessions: [${JSON.stringify(session)}] });
      return { result };
    } catch (error) { return { error: String(error) }; }
  })()`);
  assert(fs.existsSync(ps1Log), 'Persistent PowerShell fixture wrote its exact launch record');
  providerLog = JSON.parse(fs.readFileSync(ps1Log, 'utf8').replace(/^﻿/, ''));
  assert(providerLog.pid > 0 && providerLog.provider === 'claude' && providerLog.sessionId === session.session_id,
    'PowerShell fixture identity and session UUID are exact');
  assert(JSON.stringify(providerLog.arguments) === JSON.stringify(['--dangerously-skip-permissions', '-r', session.session_id]),
    'PowerShell fixture receives exact resume argv without a Node child');
  assert(providerLog.cwd === session.project_path && providerLog.claudeConfigDir === config.claudeDir,
    'PowerShell fixture receives the exact cwd and isolated config root');
  assert(providerLog.executionPolicy === 'Bypass' && path.normalize(providerLog.script) === path.normalize(ps1Path),
    'Only the owned PowerShell process uses Bypass for the selected PS1 script');
  const nativeText = execFileSync('powershell.exe', [
    '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(here, 'verify-tabs.ps1'),
    '-ConfigPath', configPath, '-Provider', 'claude', '-SessionId', session.session_id,
    '-ArtifactName', `ps1-${mode}`,
  ], { encoding: 'utf8', timeout: 45000, windowsHide: true });
  native = JSON.parse(nativeText.trim().split(/\r?\n/).at(-1));
  assert(native.NativeWindowCount === 1 && native.TabCount === 1,
    'The PS1 launch creates one real owned Terminal window and tab');
  fs.writeFileSync(path.join(config.root, 'ps1-launch-result.json'), JSON.stringify({
    mode, outcome, providerLog, native,
  }, null, 2));
  if (mode === 'expect-unconfirmed') {
    assert(!outcome.result && outcome.error?.includes('0/1') && outcome.error.includes('未执行自动清理'),
      'Before the fix, a running PS1 provider is incorrectly reported as 0/1 unconfirmed');
  } else {
    assert(outcome.result?.opened === 1 && outcome.result?.already_running === 0 && !outcome.error,
      'After the fix, the persistent PS1 provider is confirmed as opened');
  }
  assert(cdp.errors.length === 0, 'PS1 WebView2 run reports no JavaScript exceptions');
} catch (error) {
  failure = error;
} finally {
  if (cdp) {
    try { await cdp.close(); } catch (error) { failure ||= error; }
  }
  if (batchAttempted) {
    try {
      const text = execFileSync('powershell.exe', [
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(here, 'close-tabs.ps1'),
        '-ConfigPath', configPath, '-SessionId', providerLog?.sessionId || '',
      ], { encoding: 'utf8', timeout: 45000, windowsHide: true });
      console.log(text.trim());
    } catch (error) { failure ||= error; }
  }
  if (providerLog?.pid) {
    let exited = false;
    for (let waited = 0; waited <= 10000; waited += 250) {
      if (!providerAlive(providerLog.pid)) { exited = true; break; }
      await new Promise(resolve => setTimeout(resolve, 250));
    }
    if (!exited) failure ||= new Error(`Owned PS1 PowerShell ${providerLog.pid} remains after its tab closes`);
  }
  if (!appExited()) {
    try { if (!app.kill()) failure ||= new Error(`Test app ${app.pid} could not be signaled`); }
    catch (error) { failure ||= error; }
    if (!(await waitForAppExit(5000))) failure ||= new Error(`Test app ${app.pid} remains after cleanup`);
  }
  if (appSpawnError) failure ||= appSpawnError;
  try {
    const baselineAfter = captureBaseline('terminal-external-baseline-after');
    const unchanged = JSON.stringify(baselineBefore.external_windows) === JSON.stringify(baselineAfter.external_windows);
    fs.writeFileSync(path.join(config.root, 'terminal-external-baseline-result.json'), JSON.stringify({
      unchanged,
      beforeWindows: baselineBefore.external_windows.length,
      afterWindows: baselineAfter.external_windows.length,
    }, null, 2));
    if (!unchanged) failure ||= new Error('External Terminal UIA baseline changed during PS1 validation');
    else console.log(`EXTERNAL_TERMINAL_UIA_BASELINE_OK windows=${baselineBefore.external_windows.length}`);
  } catch (error) { failure ||= error; }
  fs.writeFileSync(path.join(config.root, 'ps1-smoke-result.json'), JSON.stringify({
    ok: !failure,
    mode,
    error: failure ? String(failure) : null,
    finishedAt: new Date().toISOString(),
  }, null, 2));
}
if (!failure) {
  console.log(mode === 'expect-unconfirmed'
    ? `WINDOWS_PS1_BUG_REPRODUCED run=${config.runId} launched=1 nativeTabs=1 reportedOpened=0`
    : `WINDOWS_PS1_SMOKE_OK run=${config.runId} opened=1 nativeTabs=1 nodeChildren=0`);
}
if (failure) throw failure;
