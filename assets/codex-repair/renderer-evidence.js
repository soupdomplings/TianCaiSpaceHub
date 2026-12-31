// Observe notifications already delivered to this desktop document. Never
// request a tab, inspect input/output, or walk the conversation / replay list.
(function installHubEvidence(state, launchId) {
  if (state.evidenceLaunch === launchId) return;
  state.evidenceLaunch = launchId;
  let since = Date.now();
  state.activity = {};
  const reset = () => {
    since = Date.now();
    state.activity = {};
    state.desktopFeatures = null;
    state.inAppBrowser = null;
  };
  state.observeActivity = event => {
    if (window.location.protocol !== "app:" || event.source !== window ||
        event.origin !== window.location.origin) return;
    const message = event.data;
    if (message?.hostId !== "local") return;
    if (message.receivedAtMs != null && (!Number.isFinite(message.receivedAtMs) ||
        message.receivedAtMs < since)) return;
    const activity = state.activity;
    if (message.type === "codex-app-server-connection-changed") {
      if (message.state !== "connected") reset();
      return;
    }
    if (message.type === "mcp-response") {
      const response = message.message;
      if (response?.error != null || response?.result == null ||
          typeof response.result !== "object" || response.result.isError === true) return;
      if (message.requestMethod === "plugin/list" && Array.isArray(response.result.marketplaces)) {
        activity.catalogReceived = true;
      } else if (message.requestMethod === "plugin/install") {
        activity.pluginInstallSucceeded = true;
      } else if (message.requestMethod === "thread/goal/set" && response.result.goal != null) {
        activity.goalUpdated = true;
      }
      return;
    }
    if (message.type !== "mcp-notification") return;
    if (message.method === "account/updated" || message.method === "account/login/completed") {
      reset();
      return;
    }
    if (message.method === "thread/goal/updated" && message.params?.goal != null) {
      activity.goalUpdated = true;
      return;
    }
    if (message.method !== "item/completed") return;
    const time = message.params?.completedAtMs;
    if (time != null && (!Number.isFinite(time) || time < since)) return;
    const item = message.params?.item;
    if (item?.type !== "mcpToolCall" || item.status !== "completed" ||
        item.error != null || item.result == null || item.result.isError === true ||
        item.tool !== "js" || (item.server !== "cua_repl" && item.server !== "node_repl")) return;
    const surface = item.result._meta?.["codex/toolSurface"];
    if (surface?.kind === "computerUse") {
      activity.computerUsed = true;
      return;
    }
    // Same discriminator and consistency check as the desktop browser card.
    // Identifiers are compared only here and never stored or sent to Hub.
    if (surface?.kind !== "browserUse" || typeof surface.browserId !== "string" ||
        !surface.browserId || surface.browserId !== surface.history?.browser_id) return;
    const provider = surface.history.provider;
    if (surface.backend === "iab" && provider === "iab") activity.inAppBrowserUsed = true;
    if (surface.backend === "chrome" && (provider === "chrome" || provider === "edge")) {
      activity.externalBrowserUsed = true;
    }
  };
})
