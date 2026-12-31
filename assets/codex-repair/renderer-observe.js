// Called only for resources already intercepted on the enhanced page. Remember
// positive observations in this document; do not patch an unrecognized module.
(function observeHubSources(source, controls, history) {
  const has = text => source.includes(text);
  const seen = globalThis.__CODEXHUB_OBSERVED_SOURCES__ ??= {nativeControls:{}};
  const native = seen.nativeControls;
  const once = re => {
    const matches = source.matchAll(re);
    return !matches.next().done && matches.next().done;
  };
  if (history.historyResumeSeen || history.historyResume) seen.historyResume = true;
  if (history.historyRetrySeen || history.historyRetry) seen.historyRetry = true;
  if (history.historyRetryNative === true) native.historyRetry = true;
  if (controls.inAppBrowserUi || has("isBrowserAgentGateEnabled:")) seen.inAppBrowser = true;
  if (controls.externalBrowserUi || has("isExternalBrowserUseGateEnabled:")) seen.externalBrowserUi = true;
  if (controls.fastUi || has("serviceTierAccess:")) seen.fastUi = true;
  if (controls.fastRestore || has("composer-speed-by-model-v1")) seen.fastRestore = true;
  if (controls.fastRequest || (has("priority:") && has("authMethod:") &&
      /\.query\.setData\([\w$.]+,\{authMethod:[\w$]+,hostId:[\w$]+\}/.test(source))) seen.fastRequest = true;
  if (has("includeUltraReasoningEffort:") && has("1186680773")) {
    if (has("enabledReasoningEfforts:") && has("model/list")) seen.ultraModels = true;
    if (has("isAuthLoading:") && has("workspaceDependenciesEnabled:")) seen.ultraHost = true;
  }
  if (has("showUltraInModelPickerSlider")) seen.ultraPreference = true;
  if (has("locale_source")) seen.locale = true;
  if (has("3693343337") && has("3026692602")) seen.settingsSections = true;

  // Split webview builds now implement these surfaces directly. Recognize
  // the actual control/dispatcher code, never a translation or experiment ID.
  if (has("harborEnabled:") || has("data-model-picker-power-slider")) {
    seen.power = true;
    if (once(/"data-keyboard-focused":[\w$]+,"data-model-picker-power-slider":"",children:[\w$]+/g) &&
        has('"data-model-picker-power-slider-max-burst":') && has(".Thumb,{")) native.power = true;
  }
  if (has("3074100722") || has("isExtendedGoalCommand:")) {
    seen.goal = true;
    if (once(/\{modeControls:([\w$]+),enabled:[\w$]+,hostId:[\w$]+,isExtendedGoalCommand:[\w$]+,onOpenGoalEditor:([\w$]+)\}=[\w$]+,[^;]{1,160}setSelectedMode:[\w$]+\}=\1,[^;\n]{1,220};[^\n]{1,500}?,\2\(\),Promise\.resolve\(\)/g) &&
        has('"composer.goalSlashCommand.title"')) native.goal = true;
  }
  if (has("openPluginInstall")) {
    seen.pluginInstallUi = true;
    if (once(/claimPluginInstall:[\w$]+,[^;{}]{1,250}openPluginInstallDetails:[\w$]+,[^;{}]{1,340}setPluginInstallProgress:[\w$]+,[^;{}]{1,250}startPluginInstallAfterAppPreparation:[\w$]+,resumePluginInstallAfterAppConnect:[\w$]+\}/g)) {
      native.pluginInstallUi = true;
    }
  }
  if (has("533078438") || has("sidebarElectron.skillsRouteNavLink") ||
      has("CODEX_PLUGIN_DIRECTORY_ENTRYPOINT_SIDEBAR")) {
    seen.pluginSidebarUi = true;
    // Both "Skills" and "Plugins" share the plugins destination. Label and
    // active-route predicates change independently of the navigation action.
    if (once(/browserHref:["\x60]\/plugins["\x60],[^;\n]{0,800}?onSelect:[^;\n]{1,230}?\.CODEX_PLUGIN_DIRECTORY_ENTRYPOINT_SIDEBAR\b/g) ||
        once(/"sidebarElectron\.skillsRouteNavLink"[^;\n]{1,200}onSelect:[^;\n]{1,140}\.CODEX_PLUGIN_DIRECTORY_ENTRYPOINT_SIDEBAR,[^;\n]{1,95}isCurrentDestination:([\w$]+)\.startsWith\("\/skills"\)\|\|"\/plugins"===\1\|\|\1\.startsWith\("\/plugins\/"\)/g)) {
      native.pluginSidebarUi = true;
    }
  }
  if (has("isComputerUseGateEnabled:") || has("showComputerUseSetup")) {
    seen.computerUi = true;
    if (once(/,([\w$]+)=[\w$.]+\("1506311413"\);[^;]{1,165}featureName:"computer_use",hostId:[\w$]+\}[^\n]{1,3200}?isComputerUseGateEnabled:\1,isHostCompatiblePlatform:"macOS"===([\w$]+)\|\|"windows"===\2,isPlatformLoading:[\w$]+,windowType:"electron"/g)) {
      native.computerUi = true;
    }
  }
})
