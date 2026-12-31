// Installed on opted-in, managed launches. The app owns turn eligibility,
// history, the ephemeral sample, the editor and all keyboard handling.
(function installHubPredictions(state, launchId) {
  if (window !== top || location.protocol !== "app:" || state.predictions?.launchId === launchId) return;
  state.predictions?.dispose();
  const owner = Symbol("hub-draft-thread"), branch = "hub:" + launchId;
  let active, pending, timer, retry, expiry, queries;
  const finish = (p, value = null) => {
    if (!p || pending !== p) return;
    clearTimeout(retry);
    clearTimeout(expiry);
    pending = null;
    p.resolve?.(value);
  };
  const cancel = () => {
    clearTimeout(timer);
    timer = null;
    pending?.abort?.abort();
    finish(pending);
    if (active) {
      active.binding = null;
      active.show(null);
    }
    if (["preparing", "waiting", "received"].includes(api.status)) api.status = "ready";
  };
  // Only purge our own branch of the app's query client, never native results.
  const invalidate = thread => {
    queries?.removeQueries({predicate:({queryKey}) =>
      queryKey[1] === branch && (!thread || queryKey[2] === thread)});
  };
  const visible = () => {
    const view = active?.controller?.view;
    return active?.allowed && document.visibilityState === "visible" &&
      !view?.isDestroyed && view?.editable &&
      view.dom?.isConnected && view.dom.getClientRects().length > 0;
  };
  // Subscribe even with a draft so an existing result can be restored.
  // Only new model requests require an empty editor.
  const canStart = () => {
    const view = active?.controller.view;
    return visible() && active.canShow && !view.composing &&
      view.state.doc.childCount === 1 && view.state.doc.firstChild?.content.size === 0;
  };
  const current = p => !!p && pending === p && active?.ready === p.turnId && visible();
  function visibility() {
    if (document.visibilityState !== "visible") cancel();
    else schedule();
  }
  // The app's query observer invokes this only on a cache miss. It owns the
  // result, subscription, idle collection and reattachment on navigation.
  function request(editor, binding, client, signal) {
    if (signal.aborted || active !== editor || editor.binding !== binding ||
        !canStart() || api.status === "off") return Promise.resolve(null);
    if (pending) return pending.binding === binding ? pending.promise : Promise.resolve(null);
    const p = pending = {id:crypto.randomUUID(), threadId:editor.thread, turnId:editor.ready,
      binding, client, abort:new AbortController(), trigger:editor.live === editor.ready ? "live" : "catch_up"};
    p.promise = new Promise(resolve => { p.resolve = resolve; });
    const abort = () => {
      if (pending !== p) return;
      p.abort.abort();
      finish(p);
    };
    signal.addEventListener("abort", abort, {once:true});
    p.promise.then(() => signal.removeEventListener("abort", abort));
    expiry = setTimeout(() => {
      if (pending === p) { api.status = p.sent ? "failed" : "disconnected"; abort(); }
    }, 35000);
    const wake = () => {
      if (!current(p) || p.taken) return;
      try { window.__tiancaiDraftReady(""); }
      catch { api.status = "disconnected"; abort(); }
    };
    retry = setTimeout(wake, 500);
    wake();
    return p.promise;
  }
  async function prepare(editor, turnId, retryReady = true) {
    timer = null;
    if (active !== editor || editor.ready !== turnId || !visible() || pending || editor.binding || api.status === "off") return;
    const {thread:threadId, scope, load} = editor;
    const p = pending = {threadId, turnId};
    let failure = "managerUnavailable";
    expiry = setTimeout(() => {
      if (pending === p) { api.status = p.sent ? "failed" : failure; cancel(); }
    }, 35000);
    // A resumed target can arrive just before the manager publishes its history
    // or the page binding is ready. Retry only the local check, never sampling.
    const notReady = status => {
      api.status = status;
      if (retryReady && current(p)) timer = setTimeout(() => prepare(editor, turnId, false), 900);
    };
    api.status = "preparing";
    try {
      // Use the app's host resolver: the local client is a connection record,
      // not the manager. The resolver returns its RPC proxy (or a pending one).
      const manager = load("Dgwo").V(scope, "local");
      if (!manager) return notReady(failure);
      failure = "metadataUnavailable";
      const meta = await manager.getCachedConversationMetadata(threadId);
      try {
        if (!current(p)) return;
        if (!meta?.modelProvider) return notReady(failure);
        if (meta.modelProvider === "openai") {
          api.status = "native";
          editor.binding = {kind:"native", threadId, sourceTurnId:turnId};
          editor.show(editor.binding);
          return;
        }
        if (meta.modelProvider !== "ai-gateway") { api.status = "otherProvider"; return; }
        if (meta.ephemeral || meta.sideConversation) { api.status = "excluded"; return; }
        if (!meta.historyAttached) return notReady("historyPending");
        if (meta.latestTurnId !== turnId) return notReady("turnChanged");
      } finally { meta?.[Symbol.dispose]?.(); }
      failure = "turnUnavailable";
      const turn = await manager.getTurnModelContext?.(threadId, turnId);
      try {
        if (!current(p)) return;
        if (turn?.isSubagent || turn?.sideConversation || turn?.mode === "plan" || turn?.mode?.mode === "plan") {
          api.status = "excluded";
          return;
        }
      } finally { turn?.[Symbol.dispose]?.(); }
      failure = "clientUnavailable";
      const client = scope.get(load("FZea").n, "local");
      if (typeof client?.sendRequest !== "function") { api.status = failure; return; }
      failure = "disconnected";
      if (typeof window.__tiancaiDraftReady !== "function") return notReady(failure);
      if (typeof scope.queryClient?.removeQueries !== "function") return notReady(failure);
      finish(p);
      queries = scope.queryClient;
      if (!canStart()) api.status = "ready";
      const binding = editor.binding = {threadId, sourceTurnId:turnId, query(options) {
        const [group,...identity] = options.queryKey;
        const managed = {...options, queryKey:[group,branch,threadId,...identity],
          enabled:canStart(),
          queryFn:({signal}) => request(editor,binding,client,signal),
          select: value => {
            if (active !== editor || editor.binding !== binding) return null;
            if (value?.sourceTurnId !== turnId) {
              if (api.status === "preparing") api.status = "skipped";
              return null;
            }
            api.status = "received";
            return value;
          }};
        // A gateway profile may not have a ChatGPT account. Inherit the app's
        // prediction-group defaults instead of discarding it on unmount.
        if (managed.gcTime === 0) delete managed.gcTime;
        return managed;
      }};
      editor.show(binding);
    } catch {
      if (pending === p) api.status = failure;
    } finally {
      finish(p);
    }
  }
  function schedule() {
    const editor = active, turnId = editor?.ready;
    if (!turnId || api.status === "off" || pending || timer || editor.binding || !visible()) return;
    timer = setTimeout(() => prepare(editor, turnId), 300);
  }
  const api = state.predictions = {
    launchId, status: "loading",
    attach(controller, thread, enabled, show, scope, load) {
      cancel();
      active = null;
      if (!enabled) { invalidate(); if (api.status !== "off") api.status = "muted"; return; }
      if (!thread || !controller?.view?.dom) return;
      const editor = active = {controller, thread, show, scope, load, allowed:false};
      if (api.status !== "off") api.status = "ready";
      return () => {
        if (active === editor) { active = null; cancel(); }
      };
    },
    owns(value) {
      return !!active?.binding && !!value && value[owner] === active.thread && value.sourceTurnId === active.ready;
    },
    update(controller, target, allowed, canShow = true) {
      if (active?.controller !== controller) return;
      const id = target?.hostId === "local" && target.threadId === active.thread ? target.latestTurnId : null;
      if (active.ready !== id || !allowed) cancel();
      active.ready = id;
      active.allowed = allowed;
      active.canShow = canShow;
      schedule();
    },
    observe(event) {
      if (api.status === "off" || event.source !== window || event.origin !== location.origin) return;
      const msg = event.data;
      if (msg?.hostId !== "local") return;
      if (msg.type === "codex-app-server-connection-changed" ||
          msg.method === "account/updated" || msg.method === "account/login/completed") {
        cancel();
        invalidate();
        if (active) active.ready = active.live = null;
      } else if (msg.type === "mcp-notification" && msg.params?.threadId && msg.method === "turn/started") {
        invalidate(msg.params.threadId);
        if (msg.params.threadId !== active?.thread) return;
        cancel();
        active.ready = null;
        active.live = msg.params.turn?.id;
      }
    },
    take() {
      const p = pending;
      if (!current(p) || !p.client || p.taken) return null;
      p.taken = true;
      return {id:p.id, threadId:p.threadId, turnId:p.turnId};
    },
    async sample(id, plan) {
      const p = pending;
      if (!current(p) || id !== p.id || !p.taken || p.sent) return;
      p.sent = true;
      const params = plan?.params;
      try {
        if (!params || params.threadId !== p.threadId || params.expectedTurnId !== p.turnId) {
          api.status = plan?.status === "off" ? "off" : "unavailable";
          return;
        }
        params.responsesapiClientMetadata.prediction_trigger = p.trigger;
        api.status = "waiting";
        const result = await p.client.sendRequest("thread/sample", params,
          {priority:"background", timeoutMs:30000, coalesce:false}, p.abort.signal);
        if (!current(p)) return;
        api.status = "skipped";
        if (result?.sourceTurnId !== p.turnId) { api.status = "turnChanged"; return; }
        if (!result.text) return;
        const suggestion = JSON.parse(result.text)?.suggestion;
        if (typeof suggestion !== "string") return;
        const text = suggestion.trim();
        if (!text || Array.from(text).length > 160 || /[\x00-\x1f\x7f\u2028\u2029]/.test(text)) return;
        api.status = "received";
        const preview = {kind:"receiver-followup", text, sourceTurnId:p.turnId};
        finish(p, Object.defineProperty(preview, owner, {value:p.threadId}));
      } catch (err) {
        if (pending === p) api.status = err?.code === -32601 ? "unsupported" : "failed";
      } finally {
        finish(p);
      }
    },
    reset(status) {
      cancel();
      invalidate();
      api.status = status === "off" ? "off" : active ? "changed" : "muted";
    },
    dispose() {
      cancel();
      invalidate();
      active = null;
      document.removeEventListener("visibilitychange", visibility);
    },
  };
  document.addEventListener("visibilitychange", visibility);
})
