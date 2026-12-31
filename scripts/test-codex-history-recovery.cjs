'use strict';
// Offline tests only. No Codex/Hub process, app-server or model requests.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { test } = require('node:test');
const root = path.resolve(__dirname, '..');
const runtimeSource = fs.readFileSync(path.join(root, 'assets/codex-repair/history-recovery.js'), 'utf8');
const adapt = vm.runInNewContext(fs.readFileSync(path.join(root, 'assets/codex-repair/history-adapter.js'), 'utf8'));
const blocked = () => ({ status: 'not-ready', reason: 'execution-config-loading' });
const flush = async () => { for (let n = 0; n < 25; n++) await Promise.resolve(); };

function setup(options = {}) {
  let now = 0, id = 0, valid = true, activityRoute = '/thread/a', listener, unsubscribed = 0;
  const timers = new Map();
  const context = vm.createContext({
    __CODEXHUB_ENHANCED_MODE__: { activity: {}, historyRecoveryEnabled: options.enabled !== false, modelControlsEnabled: false },
    location: { href: 'app://-/thread/a' },
    Date: { now: () => now },
    setInterval(fn, ms) { timers.set(++id, { fn, ms, at: now + ms }); return id; },
    clearInterval(id) { timers.delete(id); },
  });
  vm.runInContext(runtimeSource, context);
  const manager = {
    getHostId: () => options.host || 'local',
    getWindowActivity: () => ({ routePath: activityRoute }),
    settings: { subscribeExecutionSettingsChanged(fn) { listener = fn; return () => { listener = null; unsubscribed++; }; } },
    logger: { info() {} },
  };
  const api = context.__CODEXHUB_HISTORY_RECOVERY__;
  return { context, api, manager, timers,
    args: { manager, conversationId: 'a', source: options.source || 'view', isCurrent: () => valid },
    signal() { listener?.(); },
    cancel() { valid = false; },
    navigate() { activityRoute = '/thread/b'; context.location.href = 'app://-/thread/b'; },
    unsubscribed: () => unsubscribed,
    async advance(ms) {
      await flush(); const target = now + ms;
      for (;;) {
        const due = [...timers.values()].filter(t => t.at <= target).sort((a, b) => a.at - b.at)[0];
        if (!due) break;
        now = due.at; due.at += due.ms; due.fn(); await flush();
      }
      now = target; await flush();
    },
  };
}

test('delayed configuration automatically resumes the same preparation with original model/permissions', async () => {
  const t = setup(); let ready = false, calls = 0;
  const input = { model: 'synthetic-model', permissions: { approval_policy: 'on-request' }, workspaceRoots: ['synthetic-workspace'] };
  const success = { start: { model: input.model }, requestOptions: { priority: 'critical' } };
  const product = { async prepare(args) { calls++; assert.equal(args, input); return ready ? success : blocked(); }, complete: true };
  const wrapped = t.api.product(product, t.args);
  const promise = wrapped.prepare(input); await flush();
  assert.equal(t.api.stats.waiting, 1); assert.equal(wrapped.complete, true);
  ready = true; t.signal(); await flush();
  assert.equal(await promise, success); assert.equal(calls, 2);
  assert.equal(t.api.stats.recovered, 1); assert.equal(t.api.stats.waiting, 0);
  assert.equal(t.context.__CODEXHUB_ENHANCED_MODE__.activity.historyConfigRecovered, true);
  assert.equal(t.unsubscribed(), 1); assert.equal(t.timers.size, 0);
});

test('poll fallback works without an execution-settings subscription', async () => {
  const t = setup(); t.manager.settings = {}; let calls = 0;
  const p = t.api.product({ prepare: async () => ++calls < 3 ? blocked() : { start: {} } }, t.args).prepare({});
  await t.advance(1000); assert.ok((await p).start); assert.equal(calls, 3); assert.equal(t.timers.size, 0);
});

test('persistent configuration loading stops at 15 seconds and a later explicit retry can succeed', async () => {
  const t = setup(); let ready = false, calls = 0;
  const product = { prepare: async () => { calls++; return ready ? { start: {} } : blocked(); } };
  const wrapped = t.api.product(product, t.args); const p = wrapped.prepare({});
  await t.advance(15000); assert.equal((await p).reason, 'execution-config-loading');
  assert.ok(calls <= 31); const stoppedCalls = calls;
  await t.advance(20000); assert.equal(calls, stoppedCalls);
  assert.equal(t.api.stats.timedOut, 1); assert.equal(t.timers.size, 0);
  ready = true; assert.ok((await wrapped.prepare({})).start);
});

test('a subsequent hung preparation is also bounded, without an unhandled rejection or late resume', async () => {
  const t = setup(); let calls = 0, rejectRead;
  const p = t.api.product({ prepare: async () => ++calls === 1 ? blocked() : new Promise((_, reject) => { rejectRead = reject; }) }, t.args).prepare({});
  await t.advance(15000); assert.equal((await p).reason, 'execution-config-loading');
  rejectRead(Error('late read failure')); await flush();
  assert.equal(t.api.stats.recovered, 0); assert.equal(t.timers.size, 0);
});

for (const mode of ['navigate', 'cancel']) test(`${mode} cancels waiting before another preparation or resume`, async () => {
  const t = setup(); let calls = 0;
  const p = t.api.product({ prepare: async () => { calls++; return blocked(); } }, t.args).prepare({});
  await flush(); t[mode](); await t.advance(100);
  assert.equal((await p).reason, 'canceled'); assert.equal(calls, 1);
  assert.equal(t.api.stats.canceled, 1); assert.equal(t.unsubscribed(), 1); assert.equal(t.timers.size, 0);
});

test('navigation during an outstanding preparation cannot publish its late success', async () => {
  const t = setup(); let calls = 0, resolveRead;
  const p = t.api.product({ prepare: async () => ++calls === 1 ? blocked() : new Promise(resolve => { resolveRead = resolve; }) }, t.args).prepare({});
  await t.advance(500); t.navigate(); resolveRead({ start: {} }); await flush();
  assert.equal((await p).reason, 'canceled'); assert.equal(t.api.stats.recovered, 0);
});

test('identical active conversation preparations share one promise and clean up after completion', async () => {
  const t = setup(); let ready = false, calls = 0;
  const product = { prepare: async () => { calls++; return ready ? { start: {} } : blocked(); } };
  const one = t.api.product(product, t.args).prepare({});
  const two = t.api.product(product, t.args).prepare({});
  assert.equal(one, two); await flush(); ready = true; t.signal();
  await one; assert.equal(calls, 2);
  await t.api.product(product, t.args).prepare({}); assert.equal(calls, 3);
});

for (const options of [{ enabled: false }, { host: 'durable' }, { host: 'remote-control:fixture' }, { source: 'executor' }, { source: 'recovery' }]) {
  test(`unmanaged/remote/executor preparation stays native: ${JSON.stringify(options)}`, () => {
    const t = setup(options), product = { prepare: async () => blocked() };
    assert.equal(t.api.product(product, t.args), product); assert.equal(t.timers.size, 0);
  });
}

test('unrelated not-ready reasons and ordinary exceptions are never retried', async () => {
  const t = setup(); let calls = 0;
  const failure = Error('EBADF');
  const p = t.api.product({ prepare: async () => { calls++; throw failure; } }, t.args);
  await assert.rejects(p.prepare({}), error => error === failure);
  const reason = { status: 'not-ready', reason: 'inactive-window' };
  assert.equal(await t.api.product({ prepare: async () => reason }, t.args).prepare({}), reason);
  assert.equal(calls, 1); assert.equal(t.timers.size, 0);
});

test('thrown execution-config-loading preserves its original error after timeout', async () => {
  const t = setup(), error = Object.assign(Error('App-server task is not ready: execution-config-loading'), { result: blocked() });
  const p = t.api.product({ prepare: async () => { throw error; } }, t.args).prepare({});
  const rejected = assert.rejects(p, actual => actual === error);
  await t.advance(15000); await rejected; assert.equal(t.api.stats.timedOut, 1);
});

test('page requests coalesce, retain cursor and anchor on failure, and permit a later retry', async () => {
  const t = setup(); let calls = 0, fail = true;
  const state = { cursor: 'older-page', anchor: 120, turns: ['recent'] };
  const load = async () => { calls++; if (fail) throw Error('temporary'); state.turns.unshift('older'); state.cursor = 'next-page'; return 'continue'; };
  const context = { hostId: 'local', conversationId: 'a' };
  const one = t.api.page(context, load), two = t.api.page(context, load);
  assert.equal(one, two); await assert.rejects(one);
  assert.deepEqual(state, { cursor: 'older-page', anchor: 120, turns: ['recent'] });
  fail = false; let clearCount = 0;
  const retry = () => t.api.retry(context, () => clearCount++, () => t.api.page(context, load));
  const three = retry(), four = retry(); assert.equal(three, four);
  await three; assert.equal(clearCount, 1); assert.equal(calls, 2);
  assert.deepEqual(state, { cursor: 'next-page', anchor: 120, turns: ['older', 'recent'] });
});

const resumeFixture = 'function resume(e,t){let r=false,a=()=>true;let p=Promise.resolve().then(()=>hydrate({manager:this,hostMode:this.runtime.threadMode(this.hostId),threadRecognition:this.threadRecognition,workspace:this.projectlessConversations,params:e,product:product,historyPolicy:this.history,requireBoundedHistory:t===`follow-up`,schedule:this.scheduler.schedule,isReconnectRecovery:r,canAcquireOwnership:a,isCurrentResumeAttempt:()=>!this.disposed&&this.inFlightConversationResumes.get(e.conversationId)===m,setHydrationCleanup:c=>{cleanup=c}})),m={promise:p};this.inFlightConversationResumes.set(e.conversationId,m);return p}';
const pageFixture = 'const mt=async()=>{try{let host=scope.get(hostAtom,thread);await manager(scope,host).loadOlderConversationHistoryPage(thread,[],onPage,permissions(host),trace?.trace)}catch(error){let cause=error;return log.warning(`Failed to load older thread history`,{safe:{conversationId:thread},sensitive:{error:cause}}),oldError(thread),`stop`}return`continue`};const button={onPrimaryCtaClick:()=>{status===`error`?window.location.reload():setError(null)},primaryCtaColor:`ghostActive`,primaryCtaText:jsx(k,{id:`localConversation.retryHistoryLoad`})};const props={onLoadOlderHistory:mt,composerPresentation:presentation,composerSubmitDisabled:disabled||busy,dotTaskKey:hasKey?taskKey:void 0,conversationId:thread,hostId:hostId,isThreadHistoryLoading:loading};';

test('resume adaptation preserves native attempt identity and the original request boundary', async () => {
  const t = setup(), adapted = adapt(resumeFixture);
  assert.equal(adapted.historyResume, true); let ready = false, calls = 0, resumed = 0;
  Object.assign(t.manager, { runtime: { threadMode: () => 'local' }, hostId: 'local', scheduler: { schedule() {} }, inFlightConversationResumes: new Map() });
  Object.assign(t.context, { product: { prepare: async () => { calls++; return ready ? { start: {} } : blocked(); } },
    hydrate: async ({ product, params }) => { const result = await product.prepare(params); if (!result.status) resumed++; return result; } });
  const resume = vm.runInContext(adapted.source + ';resume', t.context);
  const p = resume.call(t.manager, { conversationId: 'a', model: 'fixture' }, 'view');
  await flush(); assert.equal(resumed, 0); ready = true; t.signal(); await p;
  assert.equal(calls, 2); assert.equal(resumed, 1);
});

test('page adaptation exposes partial-history failure and invokes the actual loader from Retry without reloading', async () => {
  const t = setup(); let failed = true, errorState = null, calls = 0, reloads = 0, oldErrors = 0;
  const adapted = adapt(pageFixture); assert.equal(adapted.historyRetry, true);
  Object.assign(t.context, { scope: { get: () => 'local' }, hostAtom: {}, thread: 'a', hostId: 'local', onPage() {}, permissions: () => ({}), trace: null,
    manager: () => ({ async loadOlderConversationHistoryPage() { calls++; if (failed) throw Error('temporary'); } }),
    log: { warning() {} }, oldError() { oldErrors++; }, setError(value) { errorState = value; },
    status: 'ready', window: { location: { reload() { reloads++; } } }, jsx: () => null, k: {}, presentation: null, disabled: false, busy: false, hasKey: false, taskKey: null, loading: false });
  const api = vm.runInContext(adapted.source + ';({mt,button})', t.context);
  assert.equal(await api.mt(), 'stop'); assert.equal(errorState, 'a'); assert.equal(oldErrors, 0);
  failed = false; api.button.onPrimaryCtaClick(); await flush();
  assert.equal(calls, 2); assert.equal(errorState, null); assert.equal(reloads, 0);
  t.context.status = 'error'; api.button.onPrimaryCtaClick(); assert.equal(reloads, 1);
});

test('a page failure after navigation cannot overwrite the new conversation error', async () => {
  const t = setup(); let rejectPage, errorState = null;
  Object.assign(t.context, { scope: { get: () => 'local' }, hostAtom: {}, thread: 'a', hostId: 'local', onPage() {}, permissions: () => ({}), trace: null,
    manager: () => ({ loadOlderConversationHistoryPage: () => new Promise((_, reject) => { rejectPage = reject; }) }),
    log: { warning() {} }, oldError() {}, setError(value) { errorState = value; },
    status: 'ready', window: { location: { reload() {} } }, jsx: () => null, k: {}, presentation: null, disabled: false, busy: false, hasKey: false, taskKey: null, loading: false });
  const load = vm.runInContext(adapt(pageFixture).source + ';mt', t.context);
  const pending = load(); await flush(); t.navigate(); errorState = 'new-conversation-error';
  rejectPage(Error('late history failure')); assert.equal(await pending, 'stop');
  assert.equal(errorState, 'new-conversation-error');
  assert.equal(t.api.showError({ result: { reason: 'canceled' } }), false);
});

for (const mode of ['disabled', 'remote']) test(`page adapter preserves native ${mode} error and retry behavior`, async () => {
  const t = setup({ enabled: mode !== 'disabled' }); let nativeError = 0, errorState = undefined, calls = 0;
  Object.assign(t.context, { scope: { get: () => mode === 'remote' ? 'durable' : 'local' }, hostAtom: {}, thread: 'a', hostId: mode === 'remote' ? 'durable' : 'local', onPage() {}, permissions: () => ({}), trace: null,
    manager: () => ({ async loadOlderConversationHistoryPage() { calls++; throw Error('failure'); } }),
    log: { warning() {} }, oldError() { nativeError++; }, setError(value) { errorState = value; },
    status: 'ready', window: { location: { reload() {} } }, jsx: () => null, k: {}, presentation: null, disabled: false, busy: false, hasKey: false, taskKey: null, loading: false });
  const api = vm.runInContext(adapt(pageFixture).source + ';({mt,button})', t.context);
  await api.mt(); assert.equal(nativeError, 1); assert.equal(errorState, undefined);
  api.button.onPrimaryCtaClick(); await flush(); assert.equal(errorState, null); assert.equal(calls, 1);
});

test('unknown, ambiguous or mismatched source layouts are preserved; adaptation is idempotent', () => {
  for (const source of ['export const unknown=true;', resumeFixture + resumeFixture, pageFixture + pageFixture,
    resumeFixture.replace('get(e.conversationId)', 'get(other.conversationId)'),
    pageFixture.replace('conversationId:thread},sensitive', 'conversationId:other},sensitive'),
    pageFixture.replace('setError(null)', 'unknown(null,null)')]) {
    const result = adapt(source); assert.equal(result.source, source); assert.equal(result.historyResume || result.historyRetry, false);
  }
  for (const source of [resumeFixture, pageFixture]) { const once = adapt(source); assert.equal(adapt(once.source).source, once.source); }
});

test('runtime installation is idempotent and keeps active waits across reinjection', () => {
  const t = setup(), previous = t.api; vm.runInContext(runtimeSource, t.context);
  assert.equal(t.context.__CODEXHUB_HISTORY_RECOVERY__, previous);
});

// Numeric chunks: an open request is dispatched by the resume coordinator.
// Deliberately use different symbols from the minified client.
const coordinatedFixture = [
  'function open(args,kind){let detached;',
  'return this.resumeCoordinator.run(args.conversationId,kind,()=>{if(this.assertHistoryAccess(args.threadAccess),"open"!==kind&&this.getConversation(args.conversationId)?.providerBlock!=null)return blocked()},()=>{',
  'let product=this.product;return attempt=>(async function({manager:m,hostMode:h,threadRecognition:r,workspace:w,params:q,product:p,historyPolicy:y,source:s,onRecoveryDetached:d,onInitialTitleRequested:title,canAcquireOwnership:own,isCurrentResumeAttempt:live,setHydrationCleanup:clean,schedule:plan}){',
  'if(!live())return{status:"not-ready",reason:"canceled"};',
  'let saved=q,mode=false,permissions=q.permissions,roots=q.workspaceRoots,options=q.options,trace=q.trace,tier=q.tier;',
  'let prepared=await p.prepare({initialConversation:saved,conversation:saved,thread:saved,params:{...q,preserveServerConfiguration:mode},permissions:permissions,serviceTier:tier??null,workspaceRoots:roots,requestOptions:options,markPreparation:trace?.markPreparation});',
  'if(!live())return{status:"not-ready",reason:"canceled"};if("status"in prepared||!own())return prepared;',
  'return m.publish(prepared,s)',
  '})({manager:this,hostMode:this.runtime.threadMode(this.hostId),threadRecognition:this.threadRecognition,workspace:this.projectlessConversations,params:args,product:product,historyPolicy:this.history,source:kind,onRecoveryDetached:v=>{detached=v},onInitialTitleRequested:v=>this.events.emitInitialTitleRequested(v),schedule:this.scheduler.schedule,canAcquireOwnership:active,...attempt})})}',
].join('');

function coordinator(options = {}) {
  const t = setup(options), adapted = adapt(coordinatedFixture);
  const state = { reads: [], published: [], ready: false, checks: 0 };
  Object.assign(t.context, { blocked, active: () => true });
  Object.assign(t.manager, {
    hostId: t.manager.getHostId(), runtime: { threadMode: () => 'local' }, scheduler: {}, getConversation: () => null,
    assertHistoryAccess(access) { state.checks++; assert.equal(access, 'allowed'); },
    resumeCoordinator: { run(id, source, check, create) {
      assert.equal(id, 'a');
      return check() ?? create()({ isCurrentResumeAttempt: t.args.isCurrent });
    } },
    product: { async prepare(args) { state.reads.push(args); return state.ready ? { start: {} } : blocked(); } },
    publish(result, source) { state.published.push(source); return result; },
  });
  const args = { conversationId: 'a', threadAccess: 'allowed', intent: 'open', model: 'fixture',
    permissions: { approval: 'on-request' }, workspaceRoots: ['sample'], options: { priority: 'critical' } };
  const fn = vm.runInContext(adapted.source + ';open', t.context);
  return { ...t, state, args, open: (source = 'open') => fn.call(t.manager, args, source) };
}

test('coordinated local opening waits on the current attempt and preserves native preparation and source', async () => {
  const t = coordinator(), pending = t.open();
  await flush();
  assert.equal(t.api.stats.waiting, 1);
  t.state.ready = true; t.signal();
  assert.ok((await pending).start);
  const [first, retry] = t.state.reads;
  assert.equal(first, retry);
  assert.equal(retry.permissions, t.args.permissions);
  assert.equal(retry.requestOptions, t.args.options);
  assert.equal(retry.workspaceRoots, t.args.workspaceRoots);
  assert.equal(retry.params.model, t.args.model);
  assert.equal(t.state.checks, 1);
  assert.deepEqual(t.state.published, ['open']);
  assert.equal(t.timers.size, 0);
});

test('coordinator cancellation and navigation never publish a later prepared result', async () => {
  for (const stop of ['cancel', 'navigate']) {
    const t = coordinator(), pending = t.open(); await flush();
    t[stop](); t.state.ready = true; t.signal();
    assert.equal((await pending).reason, 'canceled');
    assert.equal(t.state.published.length, 0);
    assert.equal(t.state.reads.length, 1);
    assert.equal(t.unsubscribed(), 1);
  }
});

test('coordinator leaves non-open, disabled, denied and non-local attempts alone', async () => {
  for (const opts of [{ host: 'durable' }, { enabled: false }, { source: 'view' },
    { source: 'executor' }, { source: 'recovery' }, { intent: 'view' }]) {
    const t = coordinator(opts);
    if (opts.intent) t.args.intent = opts.intent;
    assert.equal((await t.open(opts.source)).reason, 'execution-config-loading');
    assert.equal(t.state.reads.length, 1);
    assert.equal(t.timers.size, 0);
  }
  const t = coordinator();
  t.manager.assertHistoryAccess = () => { throw Error('denied'); };
  assert.throws(() => t.open(), /denied/);
  assert.equal(t.state.reads.length, 0);
});

const threadPageFixture = [
  'function Alert(props){return {id:"localConversation.retryHistoryLoad",retry:props.onRetry}}',
  'function render(thread){let [failed,setFailed]=(0,react.useState)(null),problem="error"===status||null!=thread&&failed===thread;',
  'let show=id=>{if(id!==thread)return!1;let{hasRenderableTurns:has}=store.get(keys.turns,{conversationId:thread,isBackgroundSubagentsEnabled:!0});return has||setFailed(thread),!has};let notify=hooks.stable(show);',
  'let load=async()=>{if(null==thread||end)return"stop";let trace=stats.start({name:"desktop.thread_history_load",attributes:{"history.operation":"older"}});',
  'try{let host=store.get(keys.host,thread),manager=rpc.get(store,host),refresh=ref.current?.refreshLoadedSearch;',
  'await manager.loadOlderConversationHistoryPage(thread,[],pages.receive,security.permissions(host,"loadOlderConversationHistoryPage"),{trace:trace?.trace,threadAccess:security.access(store.value,host,thread)}),refresh?.()',
  '}catch(reason){return trace?.finish(reason),app.log.warning("Failed to load older thread history",{safe:{conversationId:thread},sensitive:{error:reason}}),notify(thread),"stop"}return"continue"};',
  'let guarded;let read=hooks.stable(load);renderNow?(guarded=()=>null==thread||busy?Promise.resolve("stop"):read(),cache=guarded):guarded=cache;let request=guarded;',
  'let widgets={loadOlderHistory:active?request:void 0,conversationId:thread,hostId:visibleHost,isReadOnly:false};',
  'let alert=problem?(0,react.jsx)(Alert,{onRetry:()=>{"error"===status?window.location.reload():setFailed(null)}}):null;',
  'let composer={conversationId:thread,hostId:visibleHost,isThreadHistoryLoading:busy};return {widgets,alert}}',
].join('');

// Synthetic native shape, not an assertion about a particular client release.
const nativePage = threadPageFixture
  .replace('return {id:"localConversation.retryHistoryLoad",retry:props.onRetry}',
    'let {onRetry:click}=props;return {title:{id:"localConversation.retryHistoryLoad"},onPrimaryCtaClick:click,role:"alert"}')
  .replace('return has||setFailed(thread)', 'return setFailed(thread)')
  .replace('setFailed(null)', '(setFailed(null),request())');

function threadPage(options = {}) {
  const t = setup(options), adapted = adapt(options.sourceCode ?? threadPageFixture);
  assert.equal(adapted.historyRetry, !options.sourceCode);
  const state = { error: null, fail: true, calls: 0, refreshes: 0, reloads: 0, cursor: 'before', anchor: 120, turns: ['recent'] };
  const host = options.host || 'local', trace = {}, permission = {}, access = {};
  const manager = { async loadOlderConversationHistoryPage(id, ids, receive, granted, metadata) {
    state.calls++; state.args = { id, granted, metadata };
    if (options.load) return options.load();
    if (state.fail) throw Error('temporary');
    state.turns.unshift('older'); state.cursor = 'next';
  } };
  const callbacks = [];
  let slot;
  function stable(fn) {
    const id = slot++;
    callbacks[id] = fn;
    return (...args) => callbacks[id](...args);
  }
  Object.assign(t.context, {
    visibleHost: host, status: 'ready', end: false, busy: false, active: true, renderNow: true,
    react: { jsx: (component, props) => component(props), useState: () => [state.error, value => { state.error = value; }] },
    keys: { host: 'host', turns: 'turns' }, hooks: { stable }, app: { log: { warning() {} } },
    store: { get: key => key === 'host' ? host : { hasRenderableTurns: true } }, rpc: { get: () => manager },
    stats: { start: () => ({ trace, finish() {} }) }, security: { permissions: () => permission, access: () => access },
    pages: {}, ref: { current: { refreshLoadedSearch() { state.refreshes++; } } },
    window: { location: { reload() { state.reloads++; } } },
  });
  const component = vm.runInContext(adapted.source + ';render', t.context);
  function render(id = 'a') { slot = 0; return component(id); }
  return { ...t, state, permission, access, trace, render, load: render().widgets.loadOlderHistory };
}

test('new partial history retries the guarded loader once with existing cursor and access inputs', async () => {
  const t = threadPage(), { state } = t;
  assert.deepEqual(await Promise.all([t.load(), t.load()]), ['stop', 'stop']);
  assert.equal(state.error, 'a');
  assert.equal(state.calls, 1);
  assert.equal(state.cursor, 'before');
  assert.deepEqual(state.turns, ['recent']);
  state.fail = false;
  const button = t.render().alert;
  button.retry(); button.retry(); await flush();
  assert.equal(t.context.__CODEXHUB_ENHANCED_MODE__.activity.historyRetryReturned, true);
  assert.equal(state.error, null); assert.equal(state.calls, 2);
  assert.equal(state.args.id, 'a'); assert.equal(state.args.granted, t.permission);
  assert.equal(state.args.metadata.threadAccess, t.access); assert.equal(state.args.metadata.trace, t.trace);
  assert.equal(state.cursor, 'next'); assert.equal(state.anchor, 120);
  assert.deepEqual(state.turns, ['older', 'recent']);
  assert.equal(state.reloads, 0); assert.equal(state.refreshes, 1);
  t.context.status = 'error'; t.render().alert.retry();
  assert.equal(state.reloads, 1); assert.equal(state.calls, 2);
});

test('a failed or skipped retry and a normal page return are not a successful retry', async () => {
  const t = threadPage(), activity = t.context.__CODEXHUB_ENHANCED_MODE__.activity;
  await t.load();
  t.render().alert.retry(); await flush();
  assert.equal(t.state.calls, 2);
  t.context.busy = true;
  t.render().alert.retry(); await flush();
  assert.equal(t.state.calls, 2);
  t.context.busy = false;
  t.state.fail = false;
  await t.load();
  assert.equal(t.state.calls, 3);
  assert.equal(activity.historyRetryReturned, undefined);
});

test('native retry evidence links the alert action directly to the same guarded page request without rewriting it', async () => {
  for (const raw of [nativePage, nativePage.replace(',request())', ',void request())')]) {
    const result = adapt(raw);
    assert.equal(result.historyRetrySeen, true);
    assert.equal(result.historyRetryNative, true);
    assert.equal(result.historyRetry, false);
    assert.equal(result.source, raw);
    const t = threadPage({ sourceCode: raw, enabled: false });
    assert.equal(t.context.__CODEXHUB_HISTORY_RECOVERY_SOURCE__, undefined);
    assert.equal(await t.load(), 'stop');
    assert.equal(t.state.error, 'a');
    t.state.fail = false;
    t.render().alert.onPrimaryCtaClick(); await flush();
    assert.equal(t.state.calls, 2);
    assert.equal(t.state.cursor, 'next');
    assert.equal(t.state.args.metadata.threadAccess, t.access);
    assert.equal(t.state.reloads, 0);
  }
});

test('unrelated labels, telemetry, disconnected loaders and ambiguous handlers cannot prove native retry', () => {
  for (const raw of [
    'const label={id:"localConversation.retryHistoryLoad",onRetry:retry};',
    'stats.start({name:"desktop.thread_history_load"});log.warning("Failed to load older thread history");',
    'await api.loadOlderConversationHistoryPage(id);log.warning("Failed to load older thread history");',
    'const label="localConversation.retryHistoryLoad";stats.start({name:"desktop.thread_history_load"});',
  ]) {
    const result = adapt(raw);
    assert.equal(result.historyRetrySeen || result.historyRetry || result.historyRetryNative, false);
  }
  for (const raw of [
    nativePage.replace('onPrimaryCtaClick:click', 'onPrimaryCtaClick:other'),
    nativePage.replace('onRetry:click}=props', 'onRetry:click}=other'),
    nativePage.replace('request())', 'unrelated())'),
    nativePage.replace('request())', 'request)'),
    nativePage.replace('hooks.stable(load)', 'hooks.stable(other)'),
    nativePage.replace('return setFailed(thread)', 'return has||setFailed(thread)'),
    nativePage.replace('notify(thread)', 'notify(other)'),
    nativePage.replace('security.access(store.value,host,thread)', 'security.access(store.value,host,other)'),
    nativePage.replace('(setFailed(null),request())', 'setFailed(null)'),
    nativePage + nativePage,
  ]) {
    const result = adapt(raw);
    assert.equal(result.historyRetrySeen, true);
    assert.equal(result.historyRetryNative || result.historyRetry, false);
    assert.equal(result.source, raw);
  }
  for (const legacy of [pageFixture, threadPageFixture]) {
    assert.equal(adapt(legacy).historyRetryNative, false);
  }
});

test('new history page keeps native guards and rejects stale errors on route or active conversation change', async () => {
  for (const opts of [{ enabled: false }, { host: 'durable' }]) {
    const t = threadPage(opts);
    await t.load(); assert.equal(t.state.error, null);
    t.state.error = 'a'; t.render().alert.retry(); await flush();
    assert.equal(t.state.calls, 1); assert.equal(t.state.error, null);
  }
  for (const flag of ['end', 'busy']) {
    const t = threadPage(); t.state.error = 'a'; t.context[flag] = true;
    t.render().alert.retry(); await flush(); assert.equal(t.state.calls, 0);
  }
  for (const action of ['route', 'conversation']) {
    let reject;
    const t = threadPage({ load: () => new Promise((_, fail) => { reject = fail; }) });
    const pending = t.load(); await flush();
    if (action === 'route') t.navigate(); else t.render('b');
    t.state.error = 'new'; reject(Error('late')); await pending;
    assert.equal(t.state.error, 'new');
  }
});

test('candidate evidence is independent, never marks changed layouts as adapted, and only merges installed flags', () => {
  const absent = adapt('export const unrelated = true;');
  assert.equal(absent.historyResumeSeen || absent.historyRetrySeen, false);
  for (const [key, fixture, variants] of [
    ['historyResume', coordinatedFixture, [
      coordinatedFixture.replace('...attempt', '...other'),
      coordinatedFixture.replace('source:kind', 'source:other'),
      coordinatedFixture.replace('this.assertHistoryAccess', 'this.otherCheck'),
      coordinatedFixture.replace('await p.prepare', 'await another.prepare'),
      coordinatedFixture + resumeFixture,
    ]],
    ['historyRetry', threadPageFixture, [
      threadPageFixture.replace('security.access(store.value,host,thread)', 'security.access(store.value,host,other)'),
      threadPageFixture.replace('hooks.stable(load)', 'hooks.stable(other)'),
      threadPageFixture.replace('setFailed(null)', 'retryNatively()'),
      threadPageFixture.replace('notify(thread)', 'notify(other)'),
      threadPageFixture.replace('jsx)(Alert', 'jsx)(Other'),
      threadPageFixture + pageFixture,
    ]],
  ]) {
    const ok = adapt(fixture);
    assert.equal(ok[key], true);
    assert.equal(ok[key + 'Seen'], true);
    assert.equal(adapt(ok.source).source, ok.source);
    for (const raw of [...variants, fixture + fixture]) {
      const result = adapt(raw);
      assert.equal(result[key + 'Seen'], true);
      assert.equal(result[key], false);
      assert.equal(result.source, raw);
    }
  }
  const combined = adapt(coordinatedFixture + threadPageFixture.replace('notify(thread)', 'notify(other)'));
  assert.equal(combined.historyRetrySeen, true);
  const ctx = vm.createContext({});
  vm.runInContext(combined.source, ctx);
  const installed = () => ({ ...ctx.__CODEXHUB_HISTORY_RECOVERY_SOURCE__ });
  assert.deepEqual(installed(), { version: 1, historyResume: true });
  vm.runInContext(adapt(threadPageFixture).source, ctx);
  assert.deepEqual(installed(), { version: 1, historyResume: true, historyRetry: true });
});
