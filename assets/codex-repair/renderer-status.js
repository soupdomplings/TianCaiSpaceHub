// Side-effect-free projection shared by launch and subsequent checks. Do not
// re-read experiments, fetch data, or serialize page objects into the report.
(function readHubRuntimeStatus() {
  const enhanced = window.__CODEXHUB_ENHANCED_MODE__;
  const model = window.__CODEXHUB_MODEL_CONTROLS_SOURCE__;
  const history = window.__CODEXHUB_HISTORY_RECOVERY_SOURCE__;
  const observed = window.__CODEXHUB_OBSERVED_SOURCES__;
  const browser = enhanced?.inAppBrowser;
  const reason = value => ["available", "loading", "statsig-disabled", "browser-pane-disabled",
    "config-requirement-disabled", "wsl-disabled", "disabled", "unsupported-platform",
    "window-type-disabled"].includes(value) ? value : null;
  const keys = ["fastUi", "fastRequest", "fastRestore", "ultraModels", "ultraHost",
    "ultraPreference", "settingsSections", "power", "goal", "pluginUi", "pluginInstallUi",
    "pluginSidebarUi", "externalBrowserUi", "computerUi", "locale"];
  const flags = (src, names) => Object.fromEntries(names.map(name => [name, src?.[name] === true]));
  const decisions = (src, names) => Object.fromEntries(names.map(name =>
    [name, typeof src?.[name] === "boolean" ? src[name] : null]));
  // Only test named controls in the desktop UI, never labels, tabs or page text.
  const visible = selector => {
    try {
      for (const element of document.querySelectorAll(selector)) {
        if (element.closest('[inert],[hidden],[aria-hidden="true"],[data-sidebar-collapsed]') ||
            !element.checkVisibility({opacityProperty: true, visibilityProperty: true})) continue;
        const box = element.getBoundingClientRect();
        if (box.width > 0 && box.height > 0 && box.bottom > 0 && box.right > 0 &&
            box.left < window.innerWidth && box.top < window.innerHeight) return true;
      }
    } catch {}
    return false;
  };
  const features = enhanced?.desktopFeatures;
  const draft = enhanced?.predictions?.status;
  const count = n => Number.isSafeInteger(n) && n >= 0 ? n : 0;
  return {
    scriptInstalled: enhanced?.installed === true,
    scriptApplied: enhanced?.applied === true,
    scriptVersion: enhanced?.version ?? null,
    modelControlsEnabled: enhanced?.modelControlsEnabled === true,
    modelControlsReady: model?.version === 2 && model.fastUi === true &&
      model.fastRequest === true && model.ultraModels === true,
    modelControlsSource: flags(model, keys),
    sourceObserved: flags(observed, [...keys, "historyResume", "historyRetry", "inAppBrowser"]),
    nativeControls: flags(observed?.nativeControls,
      ["power", "goal", "computerUi", "pluginInstallUi", "pluginSidebarUi", "historyRetry"]),
    runtimeEvidence: {
      predictionStatus: ["loading","ready","preparing","waiting","received","failed","unavailable","unsupported",
        "managerUnavailable","metadataUnavailable","turnUnavailable","historyPending","turnChanged",
        "otherProvider","native","excluded","clientUnavailable",
        "skipped","muted","off","changed","disconnected"].includes(draft) ? draft : null,
      ...flags(enhanced?.activity, ["inAppBrowserUsed", "externalBrowserUsed", "computerUsed",
        "agentPageLoaded", "goalUpdated", "catalogReceived", "pluginInstallSucceeded",
        "historyConfigRecovered", "historyRetryReturned"]),
      ...decisions(features, ["browserPane", "inAppBrowserAvailable", "inAppBrowserAllowed",
        "externalBrowserAvailable", "externalBrowserAllowed", "computerAvailable"]),
      inAppBrowserReason: reason(features?.inAppBrowserReason),
      externalBrowserReason: reason(features?.externalBrowserReason),
      computerReason: reason(features?.computerReason),
      pluginSidebarVisible: visible('[data-sidebar-destination="builtin:plugins"],' +
        '[data-sidebar-navigation-root] a[href="/plugins"],[data-sidebar-nav-list] a[href="/plugins"]' +
        (observed?.nativeControls?.pluginSidebarUi ? ',[data-sidebar-destination="builtin:skills"]' : '')),
      powerVisible: visible('[data-model-picker-power-slider]'),
    },
    inAppBrowserAdapted: model?.inAppBrowserUi === true,
    inAppBrowser: reason(browser?.reason) ? {
      ...decisions(browser, ["paneEnabled", "featureEnabled", "nativeGate", "gateEnabled", "adapted", "available"]),
      reason: browser.reason,
    } : null,
    historyRecoveryInstalled: window.__CODEXHUB_HISTORY_RECOVERY__?.version === 1,
    historyResumeAdapted: history?.historyResume === true,
    historyRetryAdapted: history?.historyRetry === true,
    routesMounted: enhanced?.routesMounted === true,
    rendererReadyMs: Number.isSafeInteger(enhanced?.routesMountedAtMs) ? enhanced.routesMountedAtMs : null,
    pluginCatalogBridgeInstalled: enhanced?.pluginCatalogBridgeInstalled === true,
    pluginCatalogDispatchPatched: enhanced?.pluginCatalogDispatchPatched === true,
    pluginCatalogResponsesAdapted: count(enhanced?.pluginCatalogResponsesAdapted),
    pluginCatalogCacheRefreshAttempted: enhanced?.pluginCatalogCacheRefreshAttempted === true,
    pluginCatalogCacheRefreshed: enhanced?.pluginCatalogCacheRefreshed === true,
  };
})
