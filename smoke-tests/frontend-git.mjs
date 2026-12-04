import { connectCdp, assert } from './cdp.mjs';

const oidA = 'a'.repeat(40);
const oidB = 'b'.repeat(40);
const oidC = 'c'.repeat(40);
const githubRepo = { owner: 'owner', repo: 'alpha', webUrl: 'https://github.com/owner/alpha' };
const forkRepo = { owner: 'owner', repo: 'fork', webUrl: 'https://github.com/owner/fork' };

function session(id, title, project) {
  return {
    session_id: id,
    provider: 'claude',
    session_kind: 'main',
    project_slug: project.replaceAll('/', '-'),
    project_path: project,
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
  session('30000000-0000-4000-8000-0000000000a1', 'Alpha session', '/mock/alpha'),
  session('30000000-0000-4000-8000-0000000000b1', 'Beta session', '/mock/beta'),
];

const commitA = {
  oid: oidA,
  shortOid: 'aaaaaaaa',
  summary: 'Latest work',
  authorName: 'Alice',
  authoredAt: 1_700_000_200,
  parents: [oidB],
  refs: ['HEAD', 'main', 'tag:v1'],
};
const commitB = {
  oid: oidB,
  shortOid: 'bbbbbbbb',
  summary: 'Second commit',
  authorName: 'Bob',
  authoredAt: 1_700_000_100,
  parents: [oidC],
  refs: ['feature'],
};
const commitC = {
  oid: oidC,
  shortOid: 'cccccccc',
  summary: '<b>Base</b> commit',
  authorName: 'Alice',
  authoredAt: 1_700_000_000,
  parents: [],
  refs: [],
};

const overview = {
  summary: {
    repoRoot: '/mock/alpha',
    isBare: false,
    isWorktree: false,
    isShallow: false,
    head: {
      state: 'branch',
      branch: 'main',
      oid: oidA,
      shortOid: 'aaaaaaaa',
      summary: 'Latest work',
      committedAt: 1_700_000_200,
    },
    github: githubRepo,
    githubAssociation: 'unique',
  },
  upstream: { name: 'origin/main', oid: oidB, shortOid: 'bbbbbbbb', ahead: 2, behind: 1 },
  status: { staged: 1, unstaged: 2, untracked: 3, conflicted: 0 },
  stashCount: 1,
  state: 'clean',
  remotes: [{ name: 'origin', displayUrl: 'https://github.com/owner/alpha', github: githubRepo }],
  remotesTruncated: false,
  remotesError: null,
};

const refs = {
  branches: [
    { name: 'main', oid: oidA, shortOid: 'aaaaaaaa', isHead: true, committedAt: 1_700_000_200 },
    { name: 'feature', oid: oidB, shortOid: 'bbbbbbbb', isHead: false, committedAt: 1_700_000_100 },
  ],
  tags: [{ name: 'v1', oid: oidA, shortOid: 'aaaaaaaa' }],
  truncated: false,
};

function detailFor(commit) {
  const files = commit.oid === oidB
    ? [
        { path: 'src/new-name.js', oldPath: 'src/old-name.js', status: 'renamed' },
        { path: 'README.md', oldPath: null, status: 'added' },
      ]
    : [
        { path: 'src/app.js', oldPath: null, status: 'modified' },
        { path: 'README.md', oldPath: null, status: 'added' },
      ];
  return {
    oid: commit.oid,
    shortOid: commit.shortOid,
    summary: commit.summary,
    message: `${commit.summary}\n\nbody line`,
    authorName: commit.authorName,
    authoredAt: commit.authoredAt,
    committedAt: commit.authoredAt,
    parents: commit.parents,
    files,
    filesTruncated: false,
    githubCommitUrl: `https://github.com/owner/alpha/commit/${commit.oid}`,
  };
}

const mockSource = `
(() => {
  const sessions = ${JSON.stringify(sessions)};
  const overview = ${JSON.stringify(overview)};
  const refs = ${JSON.stringify(refs)};
  const commits = { a: ${JSON.stringify(commitA)}, b: ${JSON.stringify(commitB)}, c: ${JSON.stringify(commitC)} };
  const details = {
    ${JSON.stringify(oidA)}: ${JSON.stringify(detailFor(commitA))},
    ${JSON.stringify(oidB)}: ${JSON.stringify(detailFor(commitB))},
    ${JSON.stringify(oidC)}: ${JSON.stringify(detailFor(commitC))}
  };
  const tips = { head: [${JSON.stringify(oidA)}], feature: [${JSON.stringify(oidB)}], all: [${JSON.stringify(oidA)}, ${JSON.stringify(oidB)}] };
  const page = (items, nextOffset = null, historyTruncated = false, walkTips = tips.head) => ({
    commits: items, nextOffset, historyTruncated, walkTips
  });
  const state = {
    calls: [],
    openedUrls: [],
    clipboard: [],
    failCommitsOnce: false,
    failDetailOnce: new Set(),
    failOverviewPaths: new Set(['/mock/beta']),
    failFullOverviewOnce: false,
    unbornPaths: new Set(),
    forceRefsTruncated: false,
    forceNonUtf8Branch: false,
    forceHistoryTruncated: false,
    forceStatusError: false,
    forceRemoteError: false,
    forceRemoteTruncated: false,
    forceAmbiguousRemotes: false,
    forceAssociatedRemotes: false,
    forceEndpointRemotes: false,
    forcePushOnlyRemote: false,
    associationOverride: '',
    moveHeadBeforeNextPage: false,
    forceNestedTruncated: false,
    blockRefs: false,
    refsResolvers: [],
    nestedByPath: { '/mock/beta': [] }
  };
  window.__mock = state;
  Object.defineProperty(navigator, 'clipboard', { configurable: true, value: {
    writeText: async text => { state.clipboard.push(String(text)); }
  }});
  window.__TAURI__ = { core: { invoke: async (cmd, args = {}) => {
    state.calls.push({ cmd, args: JSON.parse(JSON.stringify(args)) });
    if (cmd === 'get_sessions') return sessions.filter(s => s.provider === args.provider);
    if (cmd === 'get_favorite_sessions') return [];
    if (cmd === 'get_claude_storage_stats') return { recoverable: 2, history_only: 0, subagent_records: 0, history_ids: 2 };
    if (cmd === 'get_codex_message_count') return 0;
    if (cmd === 'get_session_batches') return { last_batch: null, named_batches: [] };
    if (cmd === 'get_autostart_status') return false;
    if (cmd === 'get_update_settings') return { current_version: '0.1.1', github_repository: '', auto_check: false, dismissed_version: null };
    if (cmd === 'should_open_favorites') return false;
    if (cmd === 'toggle_favorite') return false;
    if (cmd === 'reveal_in_finder') return null;
    if (cmd === 'get_messages') {
      return { messages: [], next_offset: 0, total: 0, has_more: false, total_exact: true, snapshot_len: 0, snapshot_token: 'mock' };
    }
    if (cmd === 'get_git_summary') {
      if (state.forcePushOnlyRemote) return {
        ...overview.summary,
        github: null,
        githubAssociation: 'unresolved'
      };
      if (state.forceEndpointRemotes) return {
        ...overview.summary,
        githubAssociation: 'explicit',
        github: ${JSON.stringify(githubRepo)}
      };
      if (state.forceAmbiguousRemotes) return {
        ...overview.summary,
        githubAssociation: state.associationOverride || (state.forceAssociatedRemotes ? 'explicit' : 'unresolved'),
        github: state.forceAssociatedRemotes ? { owner: 'wiselinking', repo: 'wise4api', webUrl: 'https://github.com/wiselinking/wise4api' } : null
      };
      if (!state.forceAmbiguousRemotes && state.associationOverride) return {
        ...overview.summary,
        githubAssociation: state.associationOverride,
        github: null
      };
      return overview.summary;
    }
    if (cmd === 'get_git_overview') {
      if (state.failOverviewPaths.has(args.projectPath)) throw new Error('当前项目不是 Git 仓库');
      if (state.failFullOverviewOnce) {
        state.failFullOverviewOnce = false;
        throw new Error('Synthetic overview timeout');
      }
      if (state.unbornPaths.has(args.projectPath)) {
        return { ...overview, summary: { ...overview.summary, head: { state: 'unborn', branch: 'empty-current', oid: null, shortOid: null, summary: null, committedAt: null } } };
      }
      if (state.forceStatusError) return { ...overview, status: null, statusError: 'Synthetic index read failure' };
      if (state.forcePushOnlyRemote) return {
        ...overview,
        summary: { ...overview.summary, github: null, githubAssociation: 'unresolved' },
        remotes: [{
          name: 'publish',
          displayUrl: 'https://github.com/owner/publish',
          github: null,
          fetchUrls: [],
          pushUrls: [{ url: 'https://github.com/owner/publish', github: ${JSON.stringify({ owner: 'owner', repo: 'publish', webUrl: 'https://github.com/owner/publish' })} }]
        }]
      };
      if (state.forceEndpointRemotes) return {
        ...overview,
        summary: { ...overview.summary, githubAssociation: 'explicit', github: ${JSON.stringify(githubRepo)} },
        remotes: [
          {
            name: 'origin',
            displayUrl: 'https://github.com/owner/alpha',
            github: ${JSON.stringify(githubRepo)},
            fetchUrls: [{ url: 'https://github.com/owner/alpha', github: ${JSON.stringify(githubRepo)} }],
            pushUrls: [
              { url: 'https://github.com/owner/alpha', github: ${JSON.stringify(githubRepo)} },
              { url: 'https://github.com/owner/fork', github: ${JSON.stringify(forkRepo)} }
            ]
          },
          {
            name: 'upstream',
            displayUrl: 'https://github.com/upstream/project',
            github: { owner: 'upstream', repo: 'project', webUrl: 'https://github.com/upstream/project' },
            fetchUrls: [{ url: 'https://github.com/upstream/project', github: { owner: 'upstream', repo: 'project', webUrl: 'https://github.com/upstream/project' } }],
            pushUrls: [{ url: 'https://github.com/upstream/project', github: { owner: 'upstream', repo: 'project', webUrl: 'https://github.com/upstream/project' } }],
            urlsError: '部分远程 URL 无法读取或显示'
          }
        ]
      };
      if (state.forceAmbiguousRemotes) return {
        ...overview,
        summary: { ...overview.summary, githubAssociation: state.associationOverride || (state.forceAssociatedRemotes ? 'explicit' : 'unresolved'), github: state.forceAssociatedRemotes ? { owner: 'wiselinking', repo: 'wise4api', webUrl: 'https://github.com/wiselinking/wise4api' } : null },
        remotes: [
          { name: 'origin', displayUrl: 'https://github.com/dofastted/claude-code', github: { owner: 'dofastted', repo: 'claude-code', webUrl: 'https://github.com/dofastted/claude-code' } },
          { name: 'upstream', displayUrl: 'https://github.com/wiselinking/wise4api', github: { owner: 'wiselinking', repo: 'wise4api', webUrl: 'https://github.com/wiselinking/wise4api' } }
        ]
      };
      if (state.forceRemoteError) return { ...overview, remotes: [], remotesError: 'Synthetic remote decode failure', remotesTruncated: false };
      if (state.forceRemoteTruncated) return { ...overview, remotesTruncated: true };
      if (state.associationOverride) return {
        ...overview,
        summary: { ...overview.summary, githubAssociation: state.associationOverride, github: null }
      };
      return overview;
    }
    if (cmd === 'find_git_repositories') return { candidates: state.nestedByPath[args.projectPath] || [], truncated: state.forceNestedTruncated };
    if (cmd === 'get_git_refs') {
      if (state.blockRefs) {
        // Test-controlled slow refs read: keep the first interactive toolbar alive,
        // then rebuild it after the user has focused the branch selector.
        await new Promise(resolve => state.refsResolvers.push(resolve));
      }
      return {
        ...refs,
        branches: state.forceNonUtf8Branch
          ? [...refs.branches, { name: 'topic-', shortOid: 'dddddddd', oid: 'd'.repeat(40), isHead: false, committedAt: 0, selectable: false }, { name: 'topic-', shortOid: 'eeeeeeee', oid: 'e'.repeat(40), isHead: false, committedAt: 0, selectable: true }]
          : refs.branches,
        truncated: state.forceRefsTruncated
      };
    }
    if (cmd === 'get_git_commits') {
      if (state.failCommitsOnce) {
        state.failCommitsOnce = false;
        throw new Error('Synthetic commit read failure');
      }
      if (state.moveHeadBeforeNextPage && Number(args.offset) >= 2) {
        return Array.isArray(args.walkTips)
          ? page([commits.c], null, false, args.walkTips)
          : page([commits.a, commits.b], null, false, []);
      }
      if (state.unbornPaths.has(args.projectPath)) {
        return args.branch === '*'
          ? page([commits.b], null, false, tips.feature)
          : page([], null, false, []);
      }
      if (state.forceHistoryTruncated) return page([commits.a, commits.b], null, true);
      if (args.branch === 'feature') return page([commits.b], null, false, tips.feature);
      if (args.branch === '*') return page([commits.a, commits.b, commits.c], null, false, tips.all);
      if (Number(args.offset) >= 2) return page([commits.c]);
      return page([commits.a, commits.b], 2);
    }
    if (cmd === 'get_git_commit') {
      if (state.failDetailOnce.delete(args.oid)) throw new Error('Synthetic detail read failure');
      if (state.forceAmbiguousRemotes || state.forceRemoteError || state.forcePushOnlyRemote) return { ...details[args.oid], githubCommitUrl: null };
      return details[args.oid];
    }
    if (cmd === 'open_external_url') {
      state.openedUrls.push(args.url);
      return null;
    }
    throw new Error('Unexpected mock command: ' + cmd);
  }}};
})();`;

const c = await connectCdp(Number(process.env.CSM_CDP_PORT || 9223));
const pageUrl = new URL('../src/index.html', import.meta.url).href;
const click = selector => c.evaluate(`document.querySelector(${JSON.stringify(selector)}).click()`);
const gitCallCount = (cmd = null) => c.evaluate(
  `window.__mock.calls.filter(call => call.cmd.startsWith('get_git_') && ${cmd ? `call.cmd === ${JSON.stringify(cmd)}` : 'true'}).length`
);
const openGitFor = path => c.evaluate(`(() => {
  const header = [...document.querySelectorAll('.proj-header')].find(element => element.dataset.path === ${JSON.stringify(path)});
  header.querySelector('.proj-git').click();
  return true;
})()`);
const lastCommitArgs = () => c.evaluate(
  `window.__mock.calls.filter(call => call.cmd === 'get_git_commits').at(-1)?.args || null`
);

try {
  await c.send('Page.addScriptToEvaluateOnNewDocument', { source: mockSource });
  await c.navigate(pageUrl);
  await c.waitFor(`window.__mock && providerStates.claude.loaded && document.querySelectorAll('.session-item').length === 2`);
  await click('[data-filter="proj"]');
  await c.waitFor(`document.querySelectorAll('.proj-header').length === 2`);

  assert(await c.evaluate(`document.querySelectorAll('.proj-git').length`) === 2, 'Each project header exposes a Git entry point');
  const projectGitUi = await c.evaluate(`(() => {
    const button = document.querySelector('.proj-git');
    return { text: button.textContent.trim(), icon: Boolean(button.querySelector('svg use[href="#i-git-branch"]')) };
  })()`);
  assert(projectGitUi.text === 'Git 提交' && projectGitUi.icon === true, 'The project Git entry is labelled and carries a branch icon');
  assert(await gitCallCount() === 0, 'Startup performs no Git repository reads');

  await c.evaluate(`window.__mock.blockRefs = true; window.__mock.refsResolvers.length = 0; true`);
  await openGitFor('/mock/alpha');
  await c.waitFor(`!document.getElementById('git-modal').hidden && document.querySelectorAll('.git-commit').length === 2`);
  assert((await c.evaluate(`document.getElementById('git-dialog-title').textContent`)).includes('Git'), 'Git dialog opens for the selected project');
  assert((await c.evaluate(`document.getElementById('git-dialog-description').textContent`)).includes('只读'), 'Git dialog states the read-only boundary');
  assert(await c.evaluate(`document.activeElement.id`) === 'git-close', 'Opening the Git dialog moves focus to its close button');
  // Regression: the refs response rebuilds the toolbar after the overview has already
  // exposed an interactive branch selector. That rebuild must preserve its focus.
  await c.waitFor(`window.__mock.refsResolvers.length === 1 && Boolean(document.getElementById('git-branch'))`);
  assert(await c.evaluate(`(() => { document.getElementById('git-branch').focus(); return document.activeElement.id === 'git-branch'; })()`), 'The branch selector can take focus while refs are loading');
  await c.evaluate(`(() => { window.__mock.blockRefs = false; window.__mock.refsResolvers.splice(0).forEach(resolve => resolve()); return true; })()`);
  await c.waitFor(`document.querySelectorAll('#git-branch option').length === 4`);
  assert(await c.evaluate(`document.activeElement.id === 'git-branch'`), 'An async refs rebuild preserves focus on the branch selector instead of dropping to body');
  const epochLabels = await c.evaluate(`({ git: gitTimeLabel(0), batch: batchTimeLabel(0), invalid: gitTimeLabel('not-a-time'), empty: gitTimeLabel(null) })`);
  assert(epochLabels.git && epochLabels.batch && !epochLabels.invalid && !epochLabels.empty, 'Epoch zero is rendered while null and malformed timestamps remain empty');

  const toolbarText = await c.evaluate(`document.getElementById('git-toolbar').textContent`);
  assert(toolbarText.includes('main') && toolbarText.includes('aaaaaaaa'), 'Overview shows the current branch and short HEAD');
  assert(toolbarText.includes('↑2 ↓1'), 'Overview shows upstream ahead and behind counts');
  assert(toolbarText.includes('6 项变更') && toolbarText.includes('暂存 1') && toolbarText.includes('未跟踪 3'), 'Overview classifies staged, unstaged and untracked counts');
  assert(toolbarText.includes('stash 1'), 'Overview shows the stash count');
  assert(toolbarText.includes('https://github.com/owner/alpha'), 'Overview shows the sanitized remote URL');

  await c.waitFor(`document.querySelectorAll('#git-branch option').length === 4`);
  const branchOptions = await c.evaluate(`[...document.querySelectorAll('#git-branch option')].map(option => option.value)`);
  assert(JSON.stringify(branchOptions) === JSON.stringify(['', '*', 'main', 'feature']), 'Branch selector lists HEAD, all branches and local branches');

  const firstRow = await c.evaluate(`(() => { const row = document.querySelector('.git-commit'); return { oid: row.dataset.gitCommit, text: row.textContent }; })()`);
  assert(firstRow.oid === oidA, 'Commit list is newest first');
  assert(firstRow.text.includes('Latest work') && firstRow.text.includes('Alice'), 'Commit row shows summary and author');
  assert(await c.evaluate(`document.querySelector('.git-commit.active')?.dataset.gitCommit`) === oidA, 'The first commit is selected on open');

  await c.waitFor(`document.querySelector('#git-detail h3')?.textContent === 'Latest work'`);
  const detailText = await c.evaluate(`document.getElementById('git-detail').textContent`);
  assert(detailText.includes('body line'), 'Commit detail shows the full message body');
  assert(await c.evaluate(`document.querySelectorAll('#git-detail .git-file').length`) === 2, 'Commit detail lists changed files');
  assert(detailText.includes('M 修改') && detailText.includes('A 新增'), 'File changes carry readable status labels');
  assert(await c.evaluate(`Boolean(document.querySelector('[data-git-url="https://github.com/owner/alpha/commit/${oidA}"]'))`), 'Commit detail offers a validated GitHub commit link');
  assert(await gitCallCount('get_git_commit') === 1, 'Opening the dialog reads exactly one commit detail');

  await c.evaluate(`window.__mock.moveHeadBeforeNextPage = true; true`);
  // Regression: activating load-more synchronously rebuilds the list and destroys the
  // focused button. Focus must stay inside the dialog throughout the request.
  const loadMoreFocus = await c.evaluate(`(() => {
    const button = document.querySelector('.git-more');
    button.focus();
    const focusedBefore = document.activeElement === button;
    button.click();
    const active = document.activeElement;
    return { focusedBefore, inside: document.getElementById('git-modal').contains(active), isBody: active === document.body, id: active.id };
  })()`);
  assert(loadMoreFocus.focusedBefore === true, 'The Git load-more button can take focus');
  assert(loadMoreFocus.inside && !loadMoreFocus.isBody, 'Loading older Git commits keeps focus inside the dialog when the button is rebuilt');
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 3`);
  const nextPageArgs = await lastCommitArgs();
  assert(nextPageArgs.offset === 2, 'Loading older commits requests the next offset');
  assert(JSON.stringify(nextPageArgs.walkTips) === JSON.stringify([oidA]), 'A later page sends the original resolved HEAD tip');
  assert(await c.evaluate(`new Set([...document.querySelectorAll('.git-commit')].map(row => row.dataset.gitCommit)).size`) === 3, 'Moving HEAD between pages neither duplicates nor omits visible commits');
  await c.evaluate(`window.__mock.moveHeadBeforeNextPage = false; true`);
  assert(await c.evaluate(`!document.querySelector('.git-more')`), 'The load-more control disappears at the end of history');

  await c.evaluate(`document.querySelector('.git-commit[data-git-commit="${oidC}"]').click()`);
  await c.waitFor(`document.querySelector('#git-detail h3')?.textContent === '<b>Base</b> commit'`);
  assert(await c.evaluate(`document.querySelector('.git-commit.active')?.dataset.gitCommit`) === oidC, 'Selecting a commit updates the active row');
  assert(await c.evaluate(`!document.querySelector('.git-commit-summary b') && [...document.querySelectorAll('.git-commit-summary')].some(element => element.textContent.includes('<b>Base</b>'))`), 'Commit summaries are HTML-escaped');

  await c.evaluate(`(() => {
    const select = document.getElementById('git-branch');
    select.value = 'feature';
    select.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  })()`);
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 1 && document.querySelector('.git-commit')?.dataset.gitCommit === '${oidB}'`);
  let args = await lastCommitArgs();
  assert(args.branch === 'feature' && args.offset === 0, 'Changing the branch reloads commits from offset zero');

  await c.evaluate(`(() => {
    const select = document.getElementById('git-branch');
    select.value = '*';
    select.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  })()`);
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 3`);
  args = await lastCommitArgs();
  assert(args.branch === '*', 'All-local-branches scope is passed to the backend');

  const overviewCallsBeforeRefresh = await gitCallCount('get_git_overview');
  await click('[data-git-action="refresh"]');
  await c.waitFor(`window.__mock.calls.filter(call => call.cmd === 'get_git_overview').length === ${overviewCallsBeforeRefresh + 1}`);
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 3`);
  assert(await gitCallCount('get_git_overview') === overviewCallsBeforeRefresh + 1, 'Refresh re-reads the overview');
  assert(await c.evaluate(`document.getElementById('git-branch').value`) === '*', 'Refresh preserves the selected branch scope');

  // Regression (code-review #4): refresh rebuilds the toolbar via innerHTML, which
  // destroys the focused Refresh button. Focus must land on a stable control inside
  // the dialog (git-close lives in the header, outside the rebuilt toolbar) instead of
  // dropping to <body>, so the modal Tab trap keeps working. The focus move is
  // synchronous inside refreshGitPanel, so it is observable right after .click().
  const refreshFocus = await c.evaluate(`(() => {
    const refresh = document.querySelector('[data-git-action="refresh"]');
    refresh.focus();
    const focusedBefore = document.activeElement === refresh;
    refresh.click();
    const active = document.activeElement;
    const modal = document.getElementById('git-modal');
    return { focusedBefore, activeId: active.id, insideDialog: modal.contains(active), notBody: active !== document.body };
  })()`);
  assert(refreshFocus.focusedBefore === true, 'Refresh button holds keyboard focus before refresh');
  assert(refreshFocus.activeId === 'git-close' && refreshFocus.insideDialog && refreshFocus.notBody,
    'Refresh keeps focus inside the Git dialog on git-close instead of dropping to body');
  await c.waitFor(`window.__mock.calls.filter(call => call.cmd === 'get_git_overview').length === ${overviewCallsBeforeRefresh + 2}`);
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 3`);

  await click('[data-git-url="https://github.com/owner/alpha"]');
  assert((await c.evaluate(`window.__mock.openedUrls`)).includes('https://github.com/owner/alpha'), 'GitHub repository button uses the allowed external URL command');

  await c.waitFor(`Boolean(document.querySelector('[data-git-url="https://github.com/owner/alpha/commit/${oidA}"]'))`);
  await click(`[data-git-url="https://github.com/owner/alpha/commit/${oidA}"]`);
  assert((await c.evaluate(`window.__mock.openedUrls`)).includes(`https://github.com/owner/alpha/commit/${oidA}`), 'GitHub commit button opens the exact commit URL');

  await c.waitFor(`Boolean(document.querySelector('[data-git-copy="${oidA}"]'))`);
  await click(`[data-git-copy="${oidA}"]`);
  await c.waitFor(`window.__mock.clipboard.length === 1`);
  assert((await c.evaluate(`window.__mock.clipboard[0]`)) === oidA, 'Copy commit ID copies the full object id');

  const trapped = await c.evaluate(`(() => {
    const modal = document.getElementById('git-modal');
    const focusable = [...modal.querySelectorAll('button:not(:disabled), select:not(:disabled)')]
      .filter(element => element.getClientRects().length > 0);
    focusable[focusable.length - 1].focus();
    modal.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true }));
    const wrappedForward = document.activeElement === focusable[0];
    modal.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true, cancelable: true }));
    const wrappedBackward = document.activeElement === focusable[focusable.length - 1];
    return wrappedForward && wrappedBackward;
  })()`);
  assert(trapped === true, 'Git dialog traps Tab focus in both directions');

  const gitButtonFocusedAfterClose = await c.evaluate(`(() => {
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
    const modalClosed = document.getElementById('git-modal').hidden;
    return modalClosed && document.activeElement.classList.contains('proj-git');
  })()`);
  assert(gitButtonFocusedAfterClose === true, 'Escape closes the dialog and returns focus to its Git button');

  await c.evaluate(`window.__mock.failDetailOnce.add('${oidB}')`);
  await openGitFor('/mock/alpha');
  await c.waitFor(`!document.getElementById('git-modal').hidden && document.querySelectorAll('.git-commit').length === 2`);
  await c.evaluate(`document.querySelector('.git-commit[data-git-commit="${oidB}"]').click()`);
  await c.waitFor(`Boolean(document.querySelector('#git-detail .git-error'))`);
  assert((await c.evaluate(`document.querySelector('#git-detail .git-error').textContent`)).includes('Synthetic detail read failure'), 'A failed detail read stays inside the detail pane');
  await click('[data-git-action="retry-detail"]');
  await c.waitFor(`document.querySelector('#git-detail h3')?.textContent === 'Second commit'`);
  assert((await c.evaluate(`document.getElementById('git-detail').textContent`)).includes('old-name.js'), 'Retrying a detail read recovers the commit and shows rename context');

  await c.evaluate(`window.__mock.failCommitsOnce = true; true`);
  await c.evaluate(`(() => {
    const select = document.getElementById('git-branch');
    select.value = '*';
    select.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  })()`);
  await c.waitFor(`Boolean(document.querySelector('.git-error [data-git-action="retry-commits"]'))`);
  assert((await c.evaluate(`document.getElementById('git-commit-list').textContent`)).includes('Synthetic commit read failure'), 'A failed commit page shows a local retry action');
  const commitCallsBeforeRetry = await gitCallCount('get_git_commits');
  const retryCommitsFocus = await c.evaluate(`(() => {
    const button = document.querySelector('[data-git-action="retry-commits"]');
    button.focus();
    button.click();
    const active = document.activeElement;
    return { inside: document.getElementById('git-modal').contains(active), isBody: active === document.body };
  })()`);
  assert(retryCommitsFocus.inside && !retryCommitsFocus.isBody, 'Retrying a failed commit page keeps focus inside the dialog when the retry button is rebuilt');
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 3`);
  assert(await gitCallCount('get_git_commits') === commitCallsBeforeRetry + 1, 'Retrying the commit page issues one new read');

  await click('#git-close');
  await c.waitFor(`document.getElementById('git-modal').hidden`);
  await c.evaluate(`window.__mock.forceNestedTruncated = true; true`);
  await openGitFor('/mock/beta');
  await c.waitFor(`!document.getElementById('git-modal').hidden && Boolean(document.querySelector('#git-commit-list .git-error'))`);
  await c.waitFor(`window.__mock.calls.some(call => call.cmd === 'find_git_repositories' && call.args.projectPath === '/mock/beta')`);
  await c.waitFor(`document.getElementById('git-commit-list').textContent.includes('项目内（最多向下 3 层）没有发现 Git 仓库')`);
  const notRepositoryText = await c.evaluate(`document.getElementById('git-commit-list').textContent`);
  assert(notRepositoryText.includes('不是 Git 仓库'), 'A non-repository project shows a clear empty state');
  assert(notRepositoryText.includes('不会初始化'), 'The empty state explains the read-only boundary');
  assert(notRepositoryText.includes('扫描已达到安全上限，或部分目录无法读取') && notRepositoryText.includes('结果可能不完整'), 'A partial nested scan is not presented as exhaustive');
  const notRepositoryToolbar = await c.evaluate(`document.getElementById('git-toolbar').textContent`);
  assert(!notRepositoryToolbar.includes('读取失败'), 'A non-repository state does not claim a read failure');
  assert(notRepositoryToolbar.includes('未发现仓库'), 'A non-repository state labels the toolbar neutrally');
  assert(await c.evaluate(`window.__mock.calls.filter(call => call.cmd === 'get_git_commits' && call.args.projectPath === '/mock/beta').length`) === 0, 'A failed overview does not request commits');
  await c.evaluate(`window.__mock.nestedByPath['/mock/beta'] = [{ path: '/mock/beta/partial', name: 'partial', branch: 'main', shortOid: 'aaaaaaaa', hasCommits: true }]; true`);
  await click('[data-git-action="retry-overview"]');
  await c.waitFor(`document.querySelectorAll('[data-git-action="nested-repo"]').length === 1`);
  assert(await c.evaluate(`window.__mock.calls.every(call => call.cmd !== 'get_git_overview' || call.args.projectPath !== '/mock/beta/partial')`), 'A partial scan never auto-selects its only commit-bearing candidate');
  const partialChoiceText = await c.evaluate(`document.getElementById('git-commit-list').textContent`);
  assert(partialChoiceText.includes('/mock/beta/partial') && partialChoiceText.includes('结果可能不完整'), 'The partial candidate remains an explicit, clearly labelled choice');
  await c.evaluate(`window.__mock.forceNestedTruncated = false; true`);

  await c.evaluate(`window.__mock.nestedByPath['/mock/beta'] = [{ path: '/mock/beta/nested', name: 'nested', branch: 'main', shortOid: 'aaaaaaaa', hasCommits: true }]; true`);
  await click('[data-git-action="retry-overview"]');
  await c.waitFor(`window.__mock.calls.filter(call => call.cmd === 'get_git_overview').at(-1)?.args.projectPath === '/mock/beta/nested'`);
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 2`);
  const nestedDescription = await c.evaluate(`document.getElementById('git-dialog-description').textContent`);
  assert(nestedDescription.includes('原项目') && nestedDescription.includes('嵌套仓库') && nestedDescription.includes('/mock/beta/nested'), 'A single nested repository is opened automatically and named in the dialog');
  const nestedToolbar = await c.evaluate(`document.getElementById('git-toolbar').textContent`);
  assert(nestedToolbar.includes('嵌套仓库'), 'The toolbar marks a repository opened from a project child directory');
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);
  assert(await c.evaluate(`document.activeElement.classList.contains('proj-git')`), 'Closing an auto-opened nested repository returns focus to the project Git button');

  await c.evaluate(`window.__mock.nestedByPath['/mock/beta'] = [{ path: '/mock/beta/empty', name: 'empty', hasCommits: false }, { path: '/mock/beta/real', name: 'real', branch: 'main', shortOid: 'aaaaaaaa', hasCommits: true }]; true`);
  await openGitFor('/mock/beta');
  await c.waitFor(`window.__mock.calls.filter(call => call.cmd === 'get_git_overview').at(-1)?.args.projectPath === '/mock/beta/real'`);
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 2`);
  assert((await c.evaluate(`document.getElementById('git-dialog-description').textContent`)).includes('/mock/beta/real'), 'An empty nested repository does not hide another nested repository that has commits');
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);

  await c.evaluate(`window.__mock.nestedByPath['/mock/beta'] = [{ path: '/mock/beta/one', name: 'one', branch: 'main', shortOid: 'aaaaaaaa', hasCommits: true }, { path: '/mock/beta/two', name: 'two', branch: 'dev', shortOid: 'bbbbbbbb', hasCommits: true }]; true`);
  await openGitFor('/mock/beta');
  await c.waitFor(`document.querySelectorAll('[data-git-action="nested-repo"]').length === 2`);
  const chooserText = await c.evaluate(`document.getElementById('git-commit-list').textContent`);
  assert(chooserText.includes('/mock/beta/one') && chooserText.includes('/mock/beta/two'), 'Multiple nested repositories are listed for an explicit choice');
  await c.evaluate(`document.querySelector('[data-git-action="nested-repo"]').click()`);
  await c.waitFor(`window.__mock.calls.filter(call => call.cmd === 'get_git_overview').at(-1)?.args.projectPath === '/mock/beta/one'`);
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 2`);
  assert((await c.evaluate(`document.getElementById('git-dialog-description').textContent`)).includes('/mock/beta/one'), 'Choosing a nested repository switches the read-only panel to it');
  assert((await c.evaluate(`document.getElementById('git-toolbar').textContent`)).includes('选择仓库 (2)'), 'An auto-selected repository retains the number of available choices');

  await click('[data-git-action="toggle-repository-choices"]');
  await c.waitFor(`document.querySelectorAll('[data-git-action="nested-repo"]').length === 2`);
  assert(await c.evaluate(`document.activeElement.id`) === 'git-manual-path', 'Reopening the repository chooser focuses its manual path input');
  // Regression: toggling back to commits rebuilds the focused toolbar button. The
  // equivalent new button should receive focus rather than leaving it on <body>.
  const chooserReturnFocus = await c.evaluate(`(() => {
    const button = document.querySelector('[data-git-action="toggle-repository-choices"]');
    button.focus();
    button.click();
    const active = document.activeElement;
    return { action: active.dataset?.gitAction || '', inside: document.getElementById('git-modal').contains(active), isBody: active === document.body };
  })()`);
  assert(chooserReturnFocus.action === 'toggle-repository-choices' && chooserReturnFocus.inside && !chooserReturnFocus.isBody,
    'Returning from the repository chooser restores focus to the rebuilt toggle button');
  await click('[data-git-action="toggle-repository-choices"]');
  await c.waitFor(`document.querySelectorAll('[data-git-action="nested-repo"]').length === 2`);
  await c.evaluate(`document.querySelector('[data-git-path="/mock/beta/two"]').click()`);
  await c.waitFor(`window.__mock.calls.filter(call => call.cmd === 'get_git_overview').at(-1)?.args.projectPath === '/mock/beta/two'`);
  assert((await c.evaluate(`document.getElementById('git-dialog-description').textContent`)).includes('/mock/beta/two'), 'The chooser can switch an already opened nested repository to another candidate');

  await click('[data-git-action="toggle-repository-choices"]');
  await c.evaluate(`(() => {
    const input = document.getElementById('git-manual-path');
    input.value = '/mock/manual';
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    return true;
  })()`);
  await c.waitFor(`window.__mock.calls.filter(call => call.cmd === 'get_git_overview').at(-1)?.args.projectPath === '/mock/manual'`);
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 2`);
  assert((await c.evaluate(`document.getElementById('git-dialog-description').textContent`)).includes('/mock/manual'), 'Enter opens a manually entered repository path');
  assert(await c.evaluate(`Boolean(document.querySelector('[data-git-action="toggle-repository-choices"]'))`), 'A manual repository retains navigation back to the original candidates');

  await click('[data-git-action="toggle-repository-choices"]');
  await c.evaluate(`(() => {
    const input = document.getElementById('git-manual-path');
    input.value = '/mock/manual ';
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    return true;
  })()`);
  await c.waitFor(`window.__mock.calls.filter(call => call.cmd === 'get_git_overview').at(-1)?.args.projectPath === '/mock/manual '`);
  assert(await c.evaluate(`window.__mock.calls.filter(call => call.cmd === 'get_git_overview').at(-1).args.projectPath`) === '/mock/manual ', 'A manually entered path preserves significant trailing whitespace');

  await click('[data-git-action="toggle-repository-choices"]');
  await c.evaluate(`window.__mock.failOverviewPaths.add('/mock/manual-missing'); window.__mock.nestedByPath['/mock/manual-missing'] = []; true`);
  await c.evaluate(`(() => {
    const input = document.getElementById('git-manual-path');
    input.value = '/mock/manual-missing';
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    return true;
  })()`);
  await c.waitFor(`window.__mock.calls.filter(call => call.cmd === 'find_git_repositories').at(-1)?.args.projectPath === '/mock/manual-missing'`);
  assert(await c.evaluate(`window.__mock.calls.filter(call => call.cmd === 'find_git_repositories').at(-1).args.projectPath`) === '/mock/manual-missing', 'A failed manual path scans that path rather than the original project');
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);

  await c.evaluate(`window.__mock.nestedByPath['/mock/beta'] = [{ path: '/mock/beta/unborn', name: 'unborn', branch: 'feature', shortOid: 'bbbbbbbb', hasCommits: true }]; window.__mock.unbornPaths.add('/mock/beta/unborn'); true`);
  await openGitFor('/mock/beta');
  await c.waitFor(`window.__mock.calls.filter(call => call.cmd === 'get_git_commits').at(-1)?.args.projectPath === '/mock/beta/unborn' && window.__mock.calls.filter(call => call.cmd === 'get_git_commits').at(-1)?.args.branch === '*'`);
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 1`);
  assert(await c.evaluate(`document.getElementById('git-branch').value`) === '*', 'An unborn HEAD with other local branches automatically reads all local branches');
  assert((await c.evaluate(`document.getElementById('git-toolbar').textContent`)).includes('当前分支 empty-current 无提交'), 'Unborn HEAD messaging does not claim the whole repository is empty');
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);

  await c.evaluate(`window.__mock.forceRefsTruncated = true; window.__mock.forceHistoryTruncated = true; window.__mock.forceStatusError = true; true`);
  await openGitFor('/mock/alpha');
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 2 && document.getElementById('git-toolbar').textContent.includes('工作区状态不可用')`);
  const degradedText = await c.evaluate(`document.getElementById('git-toolbar').textContent + document.getElementById('git-commit-list').textContent`);
  assert(degradedText.includes('分支或标签较多') && degradedText.includes('引用标记可能不完整'), 'A truncated branch or tag list and its partial commit badges are disclosed in the toolbar');
  assert(degradedText.includes('提交分页安全上限'), 'Reaching the commit offset safety limit is disclosed');
  assert(await c.evaluate(`!document.querySelector('[data-git-action="more"]')`), 'A truncated history does not offer a load-more action that would repeat a page');
  assert(degradedText.includes('工作区状态不可用') && (await c.evaluate(`document.querySelectorAll('.git-commit').length`)) === 2, 'A status read failure leaves commit history available');
  await c.evaluate(`window.__mock.forceRefsTruncated = false; window.__mock.forceHistoryTruncated = false; window.__mock.forceStatusError = false; true`);
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);

  await c.evaluate(`window.__mock.forceNonUtf8Branch = true; true`);
  await openGitFor('/mock/alpha');
  await c.waitFor(`document.querySelectorAll('#git-branch option').length === 6`);
  assert(await c.evaluate(`document.querySelectorAll('#git-branch option[disabled]').length === 1 && document.querySelector('#git-branch option[disabled]').textContent.includes('编码不受支持')`), 'A non-UTF8 branch is visibly disabled instead of submitting its lossy name');
  assert(await c.evaluate(`document.getElementById('git-toolbar').textContent.includes('部分分支名称不是 UTF-8') && [...document.querySelectorAll('#git-branch option')].filter(option => option.value === 'topic-' && !option.disabled).length === 1`), 'A real replacement-character branch remains selectable beside the disabled raw-name entry');
  await c.evaluate(`window.__mock.forceNonUtf8Branch = false; true`);
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);

  await c.evaluate(`window.__mock.forceRemoteError = true; true`);
  await openGitFor('/mock/alpha');
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 2 && document.getElementById('git-toolbar').textContent.includes('远程状态不可用')`);
  const failedRemoteText = await c.evaluate(`document.getElementById('git-toolbar').textContent`);
  assert(!failedRemoteText.includes('没有配置远程仓库') && failedRemoteText.includes('Synthetic remote decode failure'), 'A remote read failure is not misreported as an empty remote configuration');
  await c.waitFor(`document.querySelector('#git-detail h3')?.textContent === 'Latest work'`);
  assert(await c.evaluate(`!document.querySelector('#git-detail [data-git-url]') && document.getElementById('git-detail').textContent.includes('远程清单无法完整读取') && document.getElementById('git-detail').textContent.includes('未生成提交链接')`), 'An unreadable remote inventory explains why the commit link is absent');
  await c.evaluate(`window.__mock.forceRemoteError = false; window.__mock.forceRemoteTruncated = true; true`);
  await click('[data-git-action="refresh"]');
  await c.waitFor(`document.getElementById('git-toolbar').textContent.includes('远程数量较多')`);
  const truncatedRemoteText = await c.evaluate(`document.getElementById('git-toolbar').textContent`);
  assert(truncatedRemoteText.includes('最多显示 32 个') && truncatedRemoteText.includes('origin 仅为排序保留规则') && truncatedRemoteText.includes('https://github.com/owner/alpha'), 'Remote truncation is disclosed without presenting origin as the push target');
  await c.waitFor(`document.querySelector('#git-detail h3')?.textContent === 'Latest work'`);
  assert(await c.evaluate(`Boolean(document.querySelector('#git-detail [data-git-url="https://github.com/owner/alpha/commit/${oidA}"]')) && !document.getElementById('git-detail').textContent.includes('未生成提交链接')`), 'A display-truncated remote list does not suppress a uniquely determined commit link');
  await c.evaluate(`window.__mock.forceRemoteTruncated = false; true`);
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);

  await c.evaluate(`window.__mock.forceAmbiguousRemotes = true; true`);
  await openGitFor('/mock/alpha');
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 2 && document.querySelectorAll('.git-remotes .git-remote').length === 2`);
  assert(await c.evaluate(`Boolean(document.querySelector('.git-remotes [data-git-url="https://github.com/dofastted/claude-code"]'))`), 'The origin remote retains only its own GitHub repository link');
  assert(await c.evaluate(`Boolean(document.querySelector('.git-remotes [data-git-url="https://github.com/wiselinking/wise4api"]'))`), 'The upstream remote exposes its own distinct GitHub repository link');
  assert(await c.evaluate(`!document.querySelector('#git-toolbar > [data-git-url]')`), 'No default repository button is invented for ambiguous remotes');
  const ambiguousRemoteText = await c.evaluate(`document.getElementById('git-toolbar').textContent`);
  assert(ambiguousRemoteText.includes('存在多个 GitHub 远程') && ambiguousRemoteText.includes('无法确定唯一关联仓库'), 'Ambiguous remotes are explained instead of treating origin as the push destination');
  await c.waitFor(`document.querySelector('#git-detail h3')?.textContent === 'Latest work'`);
  assert(await c.evaluate(`!document.querySelector('#git-detail [data-git-url]') && document.getElementById('git-detail').textContent.includes('未生成提交链接')`), 'No commit URL is guessed between different GitHub repositories');
  await c.evaluate(`window.__mock.associationOverride = 'unreadable'; true`);
  await click('[data-git-action="refresh"]');
  await c.waitFor(`document.getElementById('git-toolbar').textContent.includes('显式远程配置不可读')`);
  assert(await c.evaluate(`!document.getElementById('git-toolbar').textContent.includes('无法确定唯一关联仓库') && !document.querySelector('#git-toolbar > [data-git-url]')`), 'Unreadable explicit association is not mislabeled as an absent configuration or guessed from origin');
  await c.waitFor(`document.querySelector('#git-detail h3')?.textContent === 'Latest work'`);
  assert((await c.evaluate(`document.getElementById('git-detail').textContent`)).includes('显式远程配置不可读'), 'Commit detail explains the unreadable explicit association');
  await c.evaluate(`window.__mock.associationOverride = 'explicit'; true`);
  await click('[data-git-action="refresh"]');
  await c.waitFor(`document.getElementById('git-toolbar').textContent.includes('该远程没有确定唯一的 GitHub 仓库地址')`);
  assert((await c.evaluate(`document.getElementById('git-detail').textContent`)).includes('显式远程没有确定唯一的 GitHub 仓库地址'), 'An explicit destination without a unique GitHub repository is distinguished from an unreadable configuration');
  await c.evaluate(`window.__mock.associationOverride = ''; true`);
  await click('.git-remotes [data-git-url="https://github.com/wiselinking/wise4api"]');
  assert((await c.evaluate(`window.__mock.openedUrls`)).includes('https://github.com/wiselinking/wise4api'), 'The upstream button opens exactly the upstream repository URL');
  await c.evaluate(`window.__mock.forceAssociatedRemotes = true; true`);
  await click('[data-git-action="refresh"]');
  await c.waitFor(`Boolean(document.querySelector('#git-toolbar > [data-git-url="https://github.com/wiselinking/wise4api"]'))`);
  assert((await c.evaluate(`document.querySelector('#git-toolbar > [data-git-url]').textContent`)).includes('wiselinking/wise4api'), 'An explicitly associated remote is named directly on the default repository button');
  assert(await c.evaluate(`!document.querySelector('#git-toolbar > [data-git-url="https://github.com/dofastted/claude-code"]')`), 'The associated upstream replaces rather than merely relabels the origin destination');
  assert((await c.evaluate(`document.getElementById('git-toolbar').textContent`)).includes('当前分支明确关联的远程'), 'The associated-remote explanation distinguishes configuration from guessing');
  await c.waitFor(`document.querySelector('#git-detail h3')?.textContent === 'Latest work'`);
  await c.evaluate(`window.__copyChecks = { explicitAssociated: (() => {
    const text = document.getElementById('git-detail').textContent;
    return text.includes('存在多个 GitHub 仓库，无法仅凭本地提交判断') && !text.includes('显式远程没有确定唯一的 GitHub 仓库地址');
  })() }; true`);
  await c.evaluate(`window.__mock.forceAmbiguousRemotes = false; window.__mock.forceAssociatedRemotes = false; true`);
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);

  await c.evaluate(`window.__mock.forceEndpointRemotes = true; true`);
  await openGitFor('/mock/alpha');
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 2 && document.querySelectorAll('.git-remotes .git-remote').length === 2`);
  const endpointChecks = await c.evaluate(`(() => {
    const rows = [...document.querySelectorAll('.git-remotes .git-remote')];
    const origin = rows.find(row => row.querySelector('.git-remote-name')?.textContent === 'origin');
    const upstream = rows.find(row => row.querySelector('.git-remote-name')?.textContent === 'upstream');
    return {
      originLabels: [...(origin?.querySelectorAll('.git-remote-direction') || [])].map(node => node.textContent),
      originHasFetchPush: Boolean(origin?.querySelector('[data-git-url="https://github.com/owner/alpha"]')),
      originHasSecondPush: Boolean(origin?.querySelector('[data-git-url="https://github.com/owner/fork"]')),
      upstreamWarning: (upstream?.textContent || '').includes('部分远程 URL 无法读取或显示'),
      multipleRepoWarning: document.getElementById('git-toolbar').textContent.includes('存在多个 GitHub 远程或同一远程的多个 GitHub 地址')
    };
  })()`);
  console.log(`ENDPOINT_CHECK_OBSERVED ${JSON.stringify(endpointChecks)}`);
  assert(endpointChecks.originLabels.includes('fetch / push') && endpointChecks.originLabels.includes('push'), 'A remote with a shared fetch/push URL and an additional push URL labels both destinations');
  assert(endpointChecks.originHasFetchPush && endpointChecks.originHasSecondPush, 'Every configured GitHub endpoint keeps its own repository button');
  assert(endpointChecks.upstreamWarning, 'A partially unreadable remote URL is disclosed on its own row');
  assert(endpointChecks.multipleRepoWarning, 'Push-only endpoints contribute to the multiple-GitHub-repository warning');
  await c.evaluate(`window.__mock.forceEndpointRemotes = false; true`);
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);

  await c.evaluate(`window.__mock.forcePushOnlyRemote = true; true`);
  await openGitFor('/mock/alpha');
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 2 && document.querySelectorAll('.git-remotes .git-remote').length === 1`);
  await c.waitFor(`document.querySelector('#git-detail h3')?.textContent === 'Latest work'`);
  const pushOnlyChecks = await c.evaluate(`(() => {
    const row = document.querySelector('.git-remotes .git-remote');
    return {
      direction: row?.querySelector('.git-remote-direction')?.textContent || '',
      hasButton: Boolean(row?.querySelector('[data-git-url="https://github.com/owner/publish"]')),
      noTopButton: !document.querySelector('#git-toolbar > [data-git-url]'),
      detailExplains: document.getElementById('git-detail').textContent.includes('无法从完整远程清单确定唯一的 GitHub 仓库')
        && document.getElementById('git-detail').textContent.includes('未生成提交链接')
    };
  })()`);
  assert(pushOnlyChecks.direction === 'push' && pushOnlyChecks.hasButton, 'A pushurl-only remote is shown as a push destination with its own GitHub entry');
  assert(pushOnlyChecks.noTopButton && pushOnlyChecks.detailExplains, 'A pushurl-only remote is not promoted to the branch association and explains why the commit link is absent');
  await c.evaluate(`window.__mock.forcePushOnlyRemote = false; true`);
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);

  await c.evaluate(`window.__mock.associationOverride = 'unreadable'; true`);
  await openGitFor('/mock/alpha');
  await c.waitFor(`document.getElementById('git-toolbar').textContent.includes('显式远程配置不可读') && document.querySelector('#git-detail [data-git-url]')`);
  await c.evaluate(`window.__copyChecks.uniqueUnreadable = (() => {
    const toolbar = document.getElementById('git-toolbar').textContent;
    return !document.querySelector('#git-toolbar > [data-git-url]')
      && toolbar.includes('提交链接只在完整远程清单能确认唯一 GitHub 仓库时生成')
      && !toolbar.includes('也未生成提交链接');
  })(); true`);
  await c.evaluate(`window.__mock.associationOverride = 'explicit'; true`);
  await click('[data-git-action="refresh"]');
  await c.waitFor(`document.getElementById('git-toolbar').textContent.includes('该远程没有确定唯一的 GitHub 仓库地址') && document.querySelector('#git-detail [data-git-url]')`);
  await c.evaluate(`window.__copyChecks.uniqueExplicit = (() => {
    const toolbar = document.getElementById('git-toolbar').textContent;
    return toolbar.includes('提交链接只在完整远程清单能确认唯一 GitHub 仓库时生成') && !toolbar.includes('也未生成提交链接');
  })(); true`);
  await c.evaluate(`window.__mock.associationOverride = ''; true`);
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);
  const copyChecks = await c.evaluate(`window.__copyChecks`);
  console.log(`COPY_CHECK_OBSERVED ${JSON.stringify(copyChecks)}`);
  assert(copyChecks.explicitAssociated, 'An explicit GitHub association with ambiguous commit attribution is not mislabeled as a non-GitHub destination');
  assert(copyChecks.uniqueUnreadable, 'Unreadable branch configuration does not falsely deny an independently unique commit link');
  assert(copyChecks.uniqueExplicit, 'An explicit non-GitHub branch destination does not falsely deny an independently unique commit link');

  await c.evaluate(`window.__mock.forceAmbiguousRemotes = true; window.__mock.failFullOverviewOnce = true; true`);
  await openGitFor('/mock/alpha');
  await c.waitFor(`document.querySelectorAll('.git-commit').length === 2 && document.getElementById('git-toolbar').textContent.includes('完整概览读取失败')`);
  assert(await c.evaluate(`window.__mock.calls.some(call => call.cmd === 'get_git_summary' && call.args.projectPath === '/mock/alpha' && call.args.forceRefresh === true)`), 'A failed full overview falls back to a fresh, non-cached repository summary');
  assert((await c.evaluate(`document.getElementById('git-toolbar').textContent`)).includes('工作区、上游和远程状态未确认'), 'The degraded overview does not invent clean status or missing remotes');
  assert(await c.evaluate(`document.querySelectorAll('.git-commit').length`) === 2, 'A full overview timeout still exposes readable commit history');
  await c.waitFor(`document.querySelector('#git-detail h3')?.textContent === 'Latest work'`);
  assert(await c.evaluate(`!document.querySelector('#git-detail [data-git-url]') && document.getElementById('git-detail').textContent.includes('远程清单无法完整读取') && document.getElementById('git-detail').textContent.includes('未生成提交链接')`), 'A degraded remote inventory explains why an ambiguous commit link is absent');
  await c.evaluate(`window.__mock.forceAmbiguousRemotes = false; true`);
  await click('[data-git-action="retry-overview"]');
  await c.waitFor(`document.getElementById('git-toolbar').textContent.includes('6 项变更') && !document.getElementById('git-toolbar').textContent.includes('完整概览读取失败')`);
  assert(true, 'Retrying a degraded overview restores the complete repository state');
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);

  // Detail-header and context-menu Git entry points.
  await c.evaluate(`(() => {
    const header = [...document.querySelectorAll('.proj-header')].find(element => element.dataset.path === '/mock/alpha');
    const arrow = header.querySelector('.proj-arrow');
    if (arrow.getAttribute('aria-expanded') !== 'true') arrow.click();
    return true;
  })()`);
  await c.waitFor(`Boolean(document.querySelector('.session-item[data-id="30000000-0000-4000-8000-0000000000a1"]'))`);
  await c.evaluate(`document.querySelector('.session-item[data-id="30000000-0000-4000-8000-0000000000a1"] .s-body').click()`);
  await c.waitFor(`getComputedStyle(document.getElementById('session-git-btn')).display !== 'none'`);
  assert((await c.evaluate(`document.getElementById('session-git-btn').textContent`)).includes('Git 提交'), 'The session detail header exposes a labelled Git entry');
  await click('#session-git-btn');
  await c.waitFor(`!document.getElementById('git-modal').hidden && document.getElementById('git-dialog-title').textContent.includes('alpha')`);
  assert(await c.evaluate(`window.__mock.calls.filter(call => call.cmd === 'get_git_overview').at(-1).args.projectPath`) === '/mock/alpha', 'The detail Git entry opens the active session project');
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);
  assert(await c.evaluate(`document.activeElement.id`) === 'session-git-btn', 'Closing the detail Git entry returns focus to it');

  await c.evaluate(`(() => {
    const row = document.querySelector('.session-item[data-id="30000000-0000-4000-8000-0000000000a1"]');
    row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 120 }));
    return true;
  })()`);
  await c.waitFor(`getComputedStyle(document.getElementById('ctx-menu')).display !== 'none'`);
  assert((await c.evaluate(`document.getElementById('ctx-git').textContent`)).includes('Git 提交'), 'The session context menu exposes a Git entry');
  await click('#ctx-git');
  await c.waitFor(`!document.getElementById('git-modal').hidden && document.getElementById('git-dialog-title').textContent.includes('alpha')`);
  assert(await c.evaluate(`window.__mock.calls.filter(call => call.cmd === 'get_git_overview').at(-1).args.projectPath`) === '/mock/alpha', 'The context-menu Git entry opens the session project');
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);
  assert(await c.evaluate(`document.activeElement.classList.contains('session-item')`), 'Closing the context-menu Git entry returns focus to the session row');

  await openGitFor('/mock/alpha');
  await c.waitFor(`!document.getElementById('git-modal').hidden && document.querySelectorAll('.git-commit').length === 2`);
  const selectionBeforeModalKeys = await c.evaluate(`selectedIds.size`);
  const sessionReadsBeforeModalKeys = await c.evaluate(`window.__mock.calls.filter(call => call.cmd === 'get_sessions').length`);
  await c.evaluate(`document.getElementById('git-close').dispatchEvent(new KeyboardEvent('keydown', { key: 'a', metaKey: true, bubbles: true, cancelable: true }))`);
  assert(await c.evaluate(`selectedIds.size`) === selectionBeforeModalKeys, 'Cmd/Ctrl+A inside Git does not change background session selection');
  await c.evaluate(`document.getElementById('git-close').dispatchEvent(new KeyboardEvent('keydown', { key: 'r', bubbles: true, cancelable: true }))`);
  assert(await c.evaluate(`window.__mock.calls.filter(call => call.cmd === 'get_sessions').length`) === sessionReadsBeforeModalKeys, 'R inside Git does not refresh the obscured session list');
  await c.evaluate(`document.getElementById('git-close').dispatchEvent(new KeyboardEvent('keydown', { key: 'f', metaKey: true, bubbles: true, cancelable: true }))`);
  assert(await c.evaluate(`document.getElementById('git-modal').contains(document.activeElement)`), 'Cmd/Ctrl+F inside Git does not move focus behind the modal');

  await c.evaluate(`openBatchModal('failure', { title: 'Synthetic batch result', description: '', body: '', actions: '<button type="button" class="btn btn-primary" id="synthetic-batch-close">关闭</button>' }); true`);
  await c.waitFor(`!document.getElementById('batch-modal').hidden`);
  assert(await c.evaluate(`document.getElementById('git-modal').hidden && document.getElementById('batch-modal').contains(document.activeElement)`), 'Opening a batch result closes Git and leaves only the visible batch dialog focused');
  await c.evaluate(`openGitPanel('/mock/alpha'); true`);
  await c.waitFor(`!document.getElementById('git-modal').hidden`);
  assert(await c.evaluate(`document.getElementById('batch-modal').hidden && document.getElementById('git-modal').contains(document.activeElement)`), 'Opening Git closes a visible batch dialog instead of stacking two modals');
  await c.evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
  await c.waitFor(`document.getElementById('git-modal').hidden`);

  assert(await c.evaluate(`window.__mock.calls.filter(call => call.cmd.startsWith('get_git_')).length > 0`), 'Git reads happen only after explicit user clicks');
  assert(c.errors.length === 0, `No browser JavaScript exceptions (${c.errors.length})`);
  const external = c.requests.filter(url => /^https?:\/\//.test(url));
  assert(external.length === 0, `No external HTTP resources are requested (${external.length})`);
  console.log('FRONTEND_GIT_OK');
} catch (error) {
  console.error(error.stack || error);
  try { await c.screenshot('/tmp/csm-git-ui-failure.png'); } catch {}
  process.exitCode = 1;
} finally {
  await c.close();
}
