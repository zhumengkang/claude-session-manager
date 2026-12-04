import { connectCdp, assert } from './cdp.mjs';

const ids = {
  a: '20000000-0000-4000-8000-0000000000a1',
  b: '20000000-0000-4000-8000-0000000000b1',
  c: '20000000-0000-4000-8000-0000000000c1',
};
function session(id, title) {
  return {
    session_id: id,
    provider: 'claude',
    session_kind: 'main',
    project_slug: 'mock-batch',
    project_path: '/mock/batch',
    title,
    message_count: 2,
    message_count_loaded: true,
    updated_at: '刚才',
    updated_at_ts: 100,
    created_at: '今天',
    created_at_ts: 90,
    file_path: `/mock/${id}.jsonl`,
    favorited: false,
  };
}
const sessions = [
  session(ids.a, 'Batch Alpha'),
  session(ids.b, 'Batch Beta'),
  session(ids.c, 'Batch Gamma'),
];
const batchSession = (batchSessionId, title) => ({
  ...sessions.find(item => item.session_id === batchSessionId),
  title,
});
const initialStore = {
  last_batch: {
    id: 'seed-last',
    name: '上次批次',
    saved_at_ts: 1_700_000_000,
    sessions: [batchSession(ids.a, 'Batch Alpha'), batchSession(ids.b, 'Batch Beta')],
  },
  named_batches: [{
    id: 'seed-named',
    name: '前端联调',
    saved_at_ts: 1_700_000_100,
    sessions: [batchSession(ids.a, 'Batch Alpha'), batchSession(ids.b, 'Batch Beta')],
  }],
};

const mockSource = `
(() => {
  const sessions = ${JSON.stringify(sessions)};
  const clone = value => JSON.parse(JSON.stringify(value));
  const state = {
    sessions,
    calls: [],
    autostart: false,
    previewMode: 'ready',
    failOpenOnce: false,
    store: ${JSON.stringify(initialStore)},
    namedCounter: 1,
    previewCalls: 0,
    openResult: 'opened',
    delayCodex: false,
    codexRelease: null,
    delaySave: false,
    saveRelease: null,
    delayDelete: false,
    deleteRelease: null,
  };
  window.__mock = state;
  const itemFor = (session, status, reason = '') => ({
    session_id: session.session_id,
    provider: session.provider,
    file_path: session.file_path,
    title: session.title,
    project_path: session.project_path,
    status,
    reason,
  });
  const previewFor = args => {
    state.previewCalls += 1;
    if (state.previewMode === 'error') throw new Error('Synthetic preflight IPC failure');
    if (state.previewMode === 'aliases') {
      const items = args.sessions.map(s => itemFor(
        s,
        s.title === 'Alias Missing' ? 'invalid' : 'ready',
        s.title === 'Alias Missing' ? '会话文件不可用' : ''
      ));
      return {
        items,
        ready: items.filter(item => item.status === 'ready').length,
        already_running: 0,
        invalid: items.filter(item => item.status === 'invalid').length,
        platform_warning: null,
      };
    }
    if (state.previewMode === 'mixed') {
      const items = args.sessions.map(s => {
        if (s.session_id === '${ids.b}') return itemFor(s, 'running', '已在该 Terminal 窗口中运行');
        if (s.session_id === '${ids.c}') return itemFor(s, 'invalid', '会话文件不可用');
        return itemFor(s, 'ready');
      });
      return {
        items,
        ready: items.filter(item => item.status === 'ready').length,
        already_running: items.filter(item => item.status === 'running').length,
        invalid: items.filter(item => item.status === 'invalid').length,
        platform_warning: null,
      };
    }
    const items = args.sessions.map(s => itemFor(s, 'ready'));
    return {
      items,
      ready: items.length,
      already_running: 0,
      invalid: 0,
      platform_warning: state.previewMode === 'warning' ? 'Synthetic accessibility warning' : null,
    };
  };
  window.__TAURI__ = { core: { invoke: async (cmd, args = {}) => {
    state.calls.push({ cmd, args: clone(args) });
    if (cmd === 'get_sessions') {
      if (args.provider === 'codex' && state.delayCodex) {
        state.delayCodex = false;
        await new Promise(resolve => { state.codexRelease = resolve; });
      }
      const providerSessions = args.provider === 'codex'
        ? sessions.map(s => ({ ...s, provider: 'codex', project_path: '/mock/codex', file_path: '/mock/codex-' + s.session_id + '.jsonl' }))
        : state.sessions.filter(s => s.provider === args.provider);
      return clone(providerSessions);
    }
    if (cmd === 'get_codex_message_count') return 0;
    if (cmd === 'get_claude_storage_stats') {
      return { recoverable: 3, history_ids: 0, history_only: 0, subagent_records: 0 };
    }
    if (cmd === 'get_update_settings') {
      return { current_version: '0.1.0', github_repository: '', auto_check: false, dismissed_version: null };
    }
    if (cmd === 'get_autostart_status') return state.autostart;
    if (cmd === 'setup_autostart') { state.autostart = true; return '已设置开机自启'; }
    if (cmd === 'remove_autostart') { state.autostart = false; return '已移除开机自启'; }
    if (cmd === 'get_session_batches') return clone(state.store);
    if (cmd === 'preview_terminal_batch') {
      if (state.previewMode === 'delayed') {
        state.previewMode = 'ready';
        await new Promise(resolve => { state.previewRelease = resolve; });
      }
      return previewFor(args);
    }
    if (cmd === 'open_session') return 'opened';
    if (cmd === 'open_sessions_terminal') {
      if (state.failOpenOnce) {
        state.failOpenOnce = false;
        throw new Error('Synthetic batch launch failure');
      }
      if (state.openResult === 'already') return {
        opened: 0,
        already_running: args.sessions.length,
        items: args.sessions.map(s => itemFor(s, 'skipped', '已在运行')),
      };
      return {
        opened: args.sessions.length,
        already_running: 0,
        items: args.sessions.map(s => itemFor(s, 'opened')),
      };
    }
    if (cmd === 'record_session_batch') {
      state.store.last_batch = {
        id: 'recorded-last',
        name: '上次批次',
        saved_at_ts: 1_700_000_200,
        sessions: clone(args.sessions),
      };
      return clone(state.store);
    }
    if (cmd === 'save_named_session_batch') {
      if (state.delaySave) {
        state.delaySave = false;
        await new Promise(resolve => { state.saveRelease = resolve; });
      }
      const name = String(args.name || '').trim();
      const existing = state.store.named_batches.find(batch => batch.name === name);
      if (existing) {
        existing.sessions = clone(args.sessions);
        existing.saved_at_ts = 1_700_000_300;
      } else {
        state.store.named_batches.push({
          id: 'saved-' + state.namedCounter++,
          name,
          saved_at_ts: 1_700_000_300,
          sessions: clone(args.sessions),
        });
      }
      return clone(state.store);
    }
    if (cmd === 'delete_named_session_batch') {
      if (state.delayDelete) {
        state.delayDelete = false;
        await new Promise(resolve => { state.deleteRelease = resolve; });
      }
      state.store.named_batches = state.store.named_batches.filter(batch => batch.id !== args.id);
      return clone(state.store);
    }
    throw new Error('Unexpected mock command: ' + cmd);
  }}};
})();`;

const c = await connectCdp(Number(process.env.CSM_CDP_PORT || 9223));
const pageUrl = new URL('../src/index.html', import.meta.url).href;
const click = selector => c.evaluate(`document.querySelector(${JSON.stringify(selector)}).click()`);
const callCount = cmd => c.evaluate(`window.__mock.calls.filter(call => call.cmd === ${JSON.stringify(cmd)}).length`);
const lastCall = cmd => c.evaluate(`window.__mock.calls.filter(call => call.cmd === ${JSON.stringify(cmd)}).at(-1)`);
const modalTitle = () => c.evaluate(`document.getElementById('batch-dialog-title').textContent`);
const modalOpen = () => c.evaluate(`!document.getElementById('batch-modal').hidden`);
try {
  await c.send('Page.addScriptToEvaluateOnNewDocument', { source: mockSource });
  await c.navigate(pageUrl);
  await c.waitFor(`window.__mock && providerStates.claude.loaded && document.querySelectorAll('.session-item').length === 3`);
  await c.waitFor(`!document.getElementById('btn-last-batch').hidden`);

  assert(
    (await c.evaluate(`document.getElementById('btn-autostart').title`)).includes('只启动管理器，不恢复 Terminal'),
    'Autostart title states that login only starts the manager'
  );
  assert(
    (await c.evaluate(`document.getElementById('btn-autostart').getAttribute('aria-label')`)).includes('不恢复 Terminal'),
    'Autostart ARIA label states that login does not restore Terminal'
  );
  await click('#btn-autostart');
  await c.waitFor(`autostartOn && !document.getElementById('btn-autostart').disabled`);
  assert(await c.evaluate(`document.getElementById('btn-autostart').getAttribute('aria-pressed')`) === 'true', 'Autostart enabled state is reflected in ARIA');
  assert(
    (await c.evaluate(`document.getElementById('btn-autostart').title`)).includes('只启动管理器，不恢复 Terminal'),
    'Enabled autostart title keeps the no-Terminal-restore wording'
  );
  await click('#btn-autostart');
  await c.waitFor(`!autostartOn && !document.getElementById('btn-autostart').disabled`);

  assert(
    (await c.evaluate(`document.getElementById('btn-last-batch').textContent`)).includes('上次 2 个'),
    'Saved last batch is exposed in the sidebar after startup'
  );

  await c.evaluate(`window.__mock.previewMode = 'mixed'; true`);
  await click('#btn-selall');
  assert(await c.evaluate(`selectedIds.size`) === 3, 'Select-all selects the three synthetic sessions');
  await click('#btn-terminal');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批量打开预检'`);
  assert(await callCount('preview_terminal_batch') === 1, 'Batch open runs preflight before launching');
  assert(await callCount('open_sessions_terminal') === 0, 'A preflight with invalid items does not launch immediately');
  assert(await c.evaluate(`document.querySelectorAll('#batch-modal .batch-row').length`) === 3, 'Preflight lists every candidate');
  assert(
    (await c.evaluate(`document.querySelector('#batch-modal .batch-row.invalid .batch-status').textContent`)) === '不可用',
    'Invalid preflight row is labelled as unavailable'
  );
  assert(await c.evaluate(`document.querySelector('#batch-modal .batch-row.invalid input.batch-check').disabled`), 'Invalid row cannot be selected');
  assert(await c.evaluate(`document.querySelectorAll('#batch-modal input.batch-check:checked').length`) === 2, 'Valid and running rows are selected by default');
  assert((await c.evaluate(`document.getElementById('batch-confirm').textContent`)) === '打开 2 个', 'Preflight confirm counts only selectable rows');
  await c.evaluate(`document.querySelector('#batch-modal .batch-check[data-key*="${ids.b}"]').click()`);
  assert((await c.evaluate(`document.getElementById('batch-confirm').textContent`)) === '打开 1 个', 'Unchecking a running row updates the confirm count');
  await click('#batch-confirm');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次结果'`);
  const firstOpen = await lastCall('open_sessions_terminal');
  assert(firstOpen.args.sessions.length === 1 && firstOpen.args.sessions[0].session_id === ids.a, 'Confirming preflight launches only the remaining selected session');
  assert(await callCount('preview_terminal_batch') === 1, 'Confirming preflight skips a duplicate preflight');
  assert(await callCount('record_session_batch') === 1, 'A successful batch is recorded as the last batch');
  assert(
    (await c.evaluate(`document.getElementById('batch-dialog-description').textContent`)).includes('已在一个新 Terminal 窗口中打开 1 个标签页'),
    'Result dialog summarizes the opened tab count'
  );
  assert(await c.evaluate(`document.querySelectorAll('#batch-modal .batch-row.result').length`) === 1, 'Result dialog lists the opened session');
  assert(await c.evaluate(`document.querySelector('#batch-modal .batch-status.opened').textContent === '已打开'`), 'Result row is marked opened');
  assert(
    (await c.evaluate(`document.getElementById('batch-modal-body').textContent`)).includes('已自动更新“上次批次”'),
    'Result dialog explains that the last batch was updated'
  );

  await c.evaluate(`document.getElementById('batch-result-name').value = '联调批次'; true`);
  await click('#batch-result-save');
  await c.waitFor(`window.__mock.store.named_batches.some(batch => batch.name === '联调批次')`);
  const savedCall = await lastCall('save_named_session_batch');
  assert(savedCall.args.name === '联调批次' && savedCall.args.sessions.length === 1 && savedCall.args.sessions[0].session_id === ids.a, 'Saving from the result dialog persists the launched batch');
  assert((await c.evaluate(`document.getElementById('toast').textContent`)).includes('已保存批次「联调批次」'), 'Saving a named batch confirms success');
  await click('#batch-result-close');
  await c.waitFor(`document.getElementById('batch-modal').hidden`);

  await click('#btn-batch-manager');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次管理'`);
  assert((await c.evaluate(`document.getElementById('batch-modal-body').textContent`)).includes('前端联调'), 'Batch manager lists the seeded named batch');
  assert((await c.evaluate(`document.getElementById('batch-modal-body').textContent`)).includes('联调批次'), 'Batch manager lists the newly saved named batch');
  const namedRestoreSelector = `#batch-modal [data-batch-restore]:not([data-batch-restore="last"])`;
  await click(namedRestoreSelector);
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次结果'`);
  const restoreOpen = await lastCall('open_sessions_terminal');
  assert(restoreOpen.args.sessions.length === 2, 'Restoring a named batch reopens its two saved sessions');
  assert(restoreOpen.args.sessions.every(s => s.session_id === ids.a || s.session_id === ids.b), 'Restored named batch preserves provider and session identities');
  await click('#batch-result-close');
  await c.waitFor(`document.getElementById('batch-modal').hidden`);

  await click('#btn-batch-manager');
  await c.waitFor(`document.getElementById('batch-dialog-title').textContent === '批次管理'`);
  const namedRowsBeforeDelete = await c.evaluate(`document.querySelectorAll('#batch-modal [data-batch-delete]').length`);
  assert(namedRowsBeforeDelete === 2, 'Batch manager exposes delete actions for both named batches');
  await click(`#batch-modal [data-batch-delete]`);
  await c.waitFor(`window.__mock.store.named_batches.length === 1`);
  assert(await callCount('delete_named_session_batch') === 1, 'Deleting a named batch calls the backend command');
  assert((await c.evaluate(`document.getElementById('toast').textContent`)).includes('已删除批次'), 'Batch manager confirms deletion without touching session files');
  assert(await c.evaluate(`document.querySelectorAll('#batch-modal [data-batch-delete]').length`) === 1, 'Deleted batch row disappears without closing the manager');
  await click('#batch-manager-close');
  await c.waitFor(`document.getElementById('batch-modal').hidden`);

  // Regression (code-review #3): a manager delete/save re-renders the dialog while it is
  // already open. openBatchModal must keep the original sidebar opener as the return-focus
  // target instead of re-capturing a modal button that the innerHTML rebuild detaches;
  // otherwise closeBatchModal finds no connected target and focus drops to <body>.
  await c.evaluate(`(() => { const b = document.getElementById('btn-batch-manager'); b.focus(); b.click(); return true; })()`);
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次管理'`);
  assert(await c.evaluate(`document.activeElement.id`) !== 'btn-batch-manager', 'Opening the manager moves focus into the dialog');
  const namedBeforeFocusDelete = await c.evaluate(`window.__mock.store.named_batches.length`);
  assert(namedBeforeFocusDelete >= 1, 'A named batch exists to delete for the return-focus regression');
  await click('#batch-modal [data-batch-delete]');
  await c.waitFor(`window.__mock.store.named_batches.length === ${namedBeforeFocusDelete - 1}`);
  assert(await modalOpen() && (await modalTitle()) === '批次管理', 'Deleting re-renders the manager without closing it');
  await click('#batch-manager-close');
  await c.waitFor(`document.getElementById('batch-modal').hidden`);
  assert(await c.evaluate(`document.activeElement === document.getElementById('btn-batch-manager')`),
    'Closing a re-rendered manager restores focus to the original sidebar opener, not a detached modal button');

  if (!(await c.evaluate(`selectedIds.size === 3`))) await click('#btn-selall');
  assert(await c.evaluate(`selectedIds.size`) === 3, 'Select-all restores the three-session selection');
  await click('#btn-batch-manager');
  await c.waitFor(`document.getElementById('batch-dialog-title').textContent === '批次管理'`);
  await c.evaluate(`document.getElementById('batch-manager-name').value = '全选批次'; true`);
  await click('#batch-manager-save');
  await c.waitFor(`window.__mock.store.named_batches.some(batch => batch.name === '全选批次')`);
  const managerSave = await lastCall('save_named_session_batch');
  assert(managerSave.args.name === '全选批次' && managerSave.args.sessions.length === 3, 'Batch manager saves the current three-session selection');

  await c.evaluate(`window.__mock.delaySave = true; document.getElementById('batch-manager-name').value = '延迟保存'; true`);
  await click('#batch-manager-save');
  await c.waitFor(`typeof window.__mock.saveRelease === 'function'`);
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('batch-modal').hidden`);
  await c.evaluate(`window.__mock.saveRelease(); true`);
  await c.waitFor(`window.__mock.store.named_batches.some(batch => batch.name === '延迟保存')`);
  await c.evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  assert(!(await modalOpen()), 'A late save response does not reopen a dismissed batch manager');

  await click('#btn-batch-manager');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次管理'`);
  const beforeDelayedDelete = await c.evaluate(`window.__mock.store.named_batches.length`);
  await c.evaluate(`window.__mock.delayDelete = true; true`);
  await click('#batch-modal [data-batch-delete]');
  await c.waitFor(`typeof window.__mock.deleteRelease === 'function'`);
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('batch-modal').hidden`);
  await c.evaluate(`openBatchModal('failure', { title: '新批次视图', description: '', body: '', actions: '' }); window.__mock.deleteRelease(); true`);
  await c.waitFor(`window.__mock.store.named_batches.length === ${beforeDelayedDelete - 1}`);
  await c.evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  assert(await modalOpen() && (await modalTitle()) === '新批次视图', 'A late delete response does not replace a newer batch dialog mode');
  await c.evaluate(`closeBatchModal(); true`);
  await c.waitFor(`document.getElementById('batch-modal').hidden`);

  await click('#btn-batch-manager');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次管理'`);
  await click('#batch-manager-close');
  await c.waitFor(`document.getElementById('batch-modal').hidden`);

  assert(!(await c.evaluate(`document.getElementById('btn-last-batch').hidden`)), 'Last-batch button remains visible after recording');
  assert(
    (await c.evaluate(`document.getElementById('btn-last-batch').textContent`)).includes('上次 2 个'),
    'Restoring a named batch also records it as the last batch'
  );
  await click('#btn-last-batch');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次结果'`);
  const lastOpen = await lastCall('open_sessions_terminal');
  assert(lastOpen.args.sessions.length === 2, 'Last-batch button restores the most recently opened batch');
  await click('#batch-result-close');
  await c.waitFor(`document.getElementById('batch-modal').hidden`);

  await c.evaluate(`window.__mock.previewMode = 'warning'; window.__mock.failOpenOnce = false; true`);
  await click('#btn-terminal');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批量打开预检'`);
  assert(
    (await c.evaluate(`document.querySelector('#batch-modal .batch-warning').textContent`)) === 'Synthetic accessibility warning',
    'Platform warnings surface in the preflight dialog even without invalid rows'
  );
  const opensBeforeCancel = await callCount('open_sessions_terminal');
  await click('#batch-cancel');
  await c.waitFor(`document.getElementById('batch-modal').hidden`);
  assert(await callCount('open_sessions_terminal') === opensBeforeCancel, 'Cancelling preflight does not launch Terminal');

  await c.evaluate(`window.__mock.previewMode = 'ready'; window.__mock.failOpenOnce = true; true`);
  await click('#btn-terminal');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次未确认'`);
  assert((await c.evaluate(`document.querySelector('#batch-modal .batch-error').textContent`)).includes('Synthetic batch launch failure'), 'Failed batch launch shows the backend error');
  assert(await c.evaluate(`document.querySelectorAll('#batch-modal .batch-status.failed').length`) === 3, 'Failed batch marks every candidate as unconfirmed');
  await click('#batch-failure-retry');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次结果'`);
  assert(await c.evaluate(`document.querySelectorAll('#batch-modal .batch-status.opened').length`) === 3, 'Retrying after a failure preflights and opens the batch');
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', {key:'Escape', bubbles:true}))`);

  await c.evaluate(`document.querySelector('#batch-modal').dispatchEvent(new KeyboardEvent('keydown', {key:'Escape', bubbles:true}))`);
  await c.waitFor(`document.getElementById('batch-modal').hidden`);
  assert(!(await modalOpen()), 'Escape closes the batch dialog');

  const opensBeforePreflightError = await callCount('open_sessions_terminal');
  await c.evaluate(`window.__mock.previewMode = 'error'; true`);
  await click('#btn-terminal');
  await c.waitFor(`document.getElementById('toast').textContent.includes('批量预检失败')`);
  assert(await callCount('open_sessions_terminal') === opensBeforePreflightError, 'A preflight IPC failure aborts instead of launching without safety review');
  assert((await c.evaluate(`document.getElementById('toast').textContent`)).includes('Synthetic preflight IPC failure'), 'The preflight failure is surfaced to the user');
  await c.evaluate(`window.__mock.previewMode = 'ready'; true`);

  await c.evaluate(`window.__mock.previewMode = 'delayed'; true`);
  await click('#btn-terminal');
  await c.waitFor(`typeof window.__mock.previewRelease === 'function'`);
  await c.evaluate(`doOpen(window.__mock.sessions[0]); true`);
  await c.evaluate(`window.__mock.previewRelease(); true`);
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次结果'`);
  assert(await callCount('open_session') === 0, 'A single-open request cannot slip through while batch preflight owns the session key');
  const delayedOpen = await lastCall('open_sessions_terminal');
  assert(delayedOpen.args.sessions.length === 3, 'The delayed preflight launches its reserved candidates exactly once');

  // Regression (code-review #5): the result-save handler captures the name input before
  // awaiting the backend. If the result body is replaced while the save is in flight (here
  // the result dialog's own "批次管理" button closes it and opens the manager), the input is
  // detached. Clearing it must be guarded by isConnected so the resumed handler does not
  // throw a TypeError on a null getElementById result.
  const errorsBeforeSaveRace = c.errors.length;
  await c.evaluate(`window.__mock.delaySave = true; document.getElementById('batch-result-name').value = '飞行中保存'; true`);
  await click('#batch-result-save');
  await c.waitFor(`typeof window.__mock.saveRelease === 'function'`);
  await click('#batch-result-manager');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次管理'`);
  assert(await c.evaluate(`document.getElementById('batch-result-name') === null`), 'Opening the manager mid-save detaches the result name input');
  await c.evaluate(`window.__mock.saveRelease(); true`);
  await c.waitFor(`window.__mock.store.named_batches.some(batch => batch.name === '飞行中保存')`);
  await c.evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  assert(c.errors.length === errorsBeforeSaveRace, 'A save completing after its input was detached does not throw');
  assert((await c.evaluate(`document.getElementById('toast').textContent`)).includes('已保存批次「飞行中保存」'), 'The in-flight save still persists and confirms after the body was replaced');
  await click('#batch-manager-close');
  await c.waitFor(`document.getElementById('batch-modal').hidden`);

  const recordsBeforeZeroOpen = await callCount('record_session_batch');
  await c.evaluate(`window.__mock.openResult = 'already'; window.__mock.store.last_batch.id = 'zero-open-sentinel'; true`);
  await click('#btn-terminal');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次结果'`);
  assert(await callCount('record_session_batch') === recordsBeforeZeroOpen, 'An operation that opens zero sessions does not overwrite the last-opened batch');
  assert(await c.evaluate(`window.__mock.store.last_batch.id`) === 'zero-open-sentinel', 'The previous last batch survives an all-already-running result');
  await click('#batch-result-close');
  await c.waitFor(`document.getElementById('batch-modal').hidden`);
  await c.evaluate(`window.__mock.openResult = 'opened'; true`);

  const exactIdentity = await c.evaluate(`(async () => {
    const saved = { ...window.__mock.sessions[0], file_path: '/mock/removed.jsonl', project_path: '/mock/original' };
    const resolved = await resolveSavedBatchSessions({ sessions: [saved] });
    return resolved[0];
  })()`);
  assert(exactIdentity.file_path === '/mock/removed.jsonl' && exactIdentity.project_path === '/mock/original', 'Saved-batch recovery never substitutes a same-UUID transcript from another file');

  await c.evaluate(`(() => {
    const original = window.__mock.sessions[0];
    window.__mock.aliasMissing = { ...original, title: 'Alias Missing', file_path: '/mock/missing/' + original.session_id + '.jsonl' };
    window.__mock.aliasValid = { ...original, title: 'Alias Valid', file_path: '/mock/valid/' + original.session_id + '.jsonl' };
    window.__mock.previewMode = 'aliases';
    doTerminal([window.__mock.aliasMissing, window.__mock.aliasValid]);
    return true;
  })()`);
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批量打开预检'`);
  assert(await c.evaluate(`document.querySelectorAll('#batch-modal .batch-row').length`) === 2, 'Preflight retains both the invalid and valid same-UUID file identities');
  assert(await c.evaluate(`document.querySelector('#batch-modal .batch-check:not(:disabled)').checked`), 'The valid second file remains selected when the first same-UUID file is invalid');
  await click('#batch-cancel');
  await c.waitFor(`document.getElementById('batch-modal').hidden`);

  await c.evaluate(`(() => {
    window.__mock.aliasFirst = { ...window.__mock.aliasValid, title: 'Alias First', file_path: '/mock/first/' + window.__mock.aliasValid.session_id + '.jsonl' };
    window.__mock.aliasSecond = { ...window.__mock.aliasValid, title: 'Alias Second', file_path: '/mock/second/' + window.__mock.aliasValid.session_id + '.jsonl' };
    doTerminal([window.__mock.aliasFirst, window.__mock.aliasSecond]);
    return true;
  })()`);
  await c.waitFor(`!document.getElementById('batch-modal').hidden`);
  assert((await modalTitle()) === '批量打开预检', 'Two valid same-UUID files require an explicit alias choice instead of silent launch deduplication');
  assert(await c.evaluate(`document.querySelectorAll('#batch-modal .batch-check:checked').length`) === 1, 'Only one same-UUID file is selected by default');
  assert(await c.evaluate(`document.querySelectorAll('#batch-modal .batch-check')[1].checked`) === false, 'The second valid file is available but not selected by default');
  await c.evaluate(`document.querySelectorAll('#batch-modal .batch-check')[1].click()`);
  assert(await c.evaluate(`document.querySelectorAll('#batch-modal .batch-check:checked').length === 1 && document.querySelectorAll('#batch-modal .batch-check')[1].checked`), 'Choosing the second valid file deselects its same-UUID alias');
  await click('#batch-confirm');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次结果'`);
  const aliasOpen = await lastCall('open_sessions_terminal');
  assert(aliasOpen.args.sessions.length === 1 && aliasOpen.args.sessions[0].file_path === '/mock/second/' + ids.a + '.jsonl', 'Alias confirmation launches only the explicitly selected second file');
  await click('#batch-result-close');
  await c.waitFor(`document.getElementById('batch-modal').hidden`);
  await c.evaluate(`window.__mock.previewMode = 'ready'; true`);

  await click('#btn-batch-manager');
  await c.waitFor(`!document.getElementById('batch-modal').hidden && document.getElementById('batch-dialog-title').textContent === '批次管理'`);
  const opensBeforeCancelledRestore = await callCount('open_sessions_terminal');
  await c.evaluate(`(() => {
    window.__mock.delayCodex = true;
    const saved = { ...window.__mock.sessions[0], provider: 'codex', project_path: '/mock/codex', file_path: '/mock/codex-' + window.__mock.sessions[0].session_id + '.jsonl' };
    restoreSavedBatch({ sessions: [saved] });
    return true;
  })()`);
  await c.waitFor(`typeof window.__mock.codexRelease === 'function'`);
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('batch-modal').hidden`);
  await c.evaluate(`window.__mock.codexRelease(); true`);
  await c.waitFor(`currentProvider === 'codex' && providerStates.codex.loaded`);
  await c.evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  assert(await callCount('open_sessions_terminal') === opensBeforeCancelledRestore, 'Closing the manager cancels a pending cross-provider restore before Terminal launch');
  assert(!(await modalOpen()), 'A cancelled restore leaves the batch manager closed');

  assert(c.errors.length === 0, `No browser JavaScript exceptions (${c.errors.length})`);
  const external = c.requests.filter(url => /^https?:\/\//.test(url));
  assert(external.length === 0, `No external HTTP resources are requested (${external.length})`);
  console.log('FRONTEND_BATCH_OK');
} catch (error) {
  console.error(error.stack || error);
  try { await c.screenshot('/tmp/csm-batch-failure.png'); } catch {}
  process.exitCode = 1;
} finally {
  await c.close();
}
