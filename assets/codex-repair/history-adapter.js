// Pure, optional source adaptation. A changed/ambiguous layout stays native.
(function adaptHubHistorySource(source) {
  // Seen is evidence for the interceptor, not an installed source marker.
  // A missing lazy chunk and a known chunk whose layout changed are distinct.
  const coordinated = source.includes('this.resumeCoordinator.run(');
  const legacy = source.includes('this.inFlightConversationResumes.get(');
  const result = {
    source, historyResume: false, historyRetry: false, historyRetryNative: false,
    historyResumeSeen: (coordinated || legacy || source.includes('historyPolicy:this.history'))
      && source.includes('isCurrentResumeAttempt:'),
    // Telemetry and localized labels can also occur in unrelated chunks.
    historyRetrySeen: source.includes('.loadOlderConversationHistoryPage(')
      && source.includes('localConversation.retryHistoryLoad')
      && (source.includes('onRetry:') || source.includes('onPrimaryCtaClick:')),
  };
  const runtime = 'globalThis.__CODEXHUB_HISTORY_RECOVERY__';
  const guard = 'globalThis.__CODEXHUB_ENHANCED_MODE__?.historyRecoveryEnabled===true';
  const unique = (text, pattern) => {
    const matches = [...text.matchAll(pattern)];
    return matches.length === 1 ? matches[0] : null;
  };
  if (result.historyResumeSeen && !source.includes('CODEXHUB_HISTORY_PREPARE_V1')) {
    const resume = coordinated ? null : unique(source, /([\w$]+)\(\{manager:this,hostMode:this\.runtime\.threadMode\(this\.hostId\),threadRecognition:this\.threadRecognition,workspace:this\.projectlessConversations,params:([\w$]+),product:([\w$]+),historyPolicy:this\.history,requireBoundedHistory:([\w$]+)===`follow-up`,schedule:this\.scheduler\.schedule,isReconnectRecovery:([\w$]+),canAcquireOwnership:([\w$]+),isCurrentResumeAttempt:\(\)=>!this\.disposed&&this\.inFlightConversationResumes\.get\(([\w$]+)\.conversationId\)===([\w$]+),setHydrationCleanup:([\w$]+)=>\{/g);
    if (coordinated) {
      if (!legacy) adaptCoordinatedResume();
    } else if (resume && resume[2] === resume[7]) {
      const [matched, , params, product, intent, , , , attempt] = resume;
      const next = matched.replace(`product:${product},`, `product:(${runtime}?.product(${product},{manager:this,conversationId:${params}.conversationId,source:${intent},isCurrent:()=>!this.disposed&&this.inFlightConversationResumes.get(${params}.conversationId)===${attempt}})??${product})/*CODEXHUB_HISTORY_PREPARE_V1*/,`);
      result.source = source.slice(0, resume.index) + next + source.slice(resume.index + matched.length);
      result.historyResume = true;
    }
  }
  // In the coordinator layout, a user opening history has intent and source
  // "open". Native "view" is also used during execution and must stay native.
  // Only translate the intent for the v1 wait helper, not the client's request.
  function adaptCoordinatedResume() {
    const run = unique(source, /this\.resumeCoordinator\.run\(([\w$]+)\.conversationId,([\w$]+),\(\)=>\{if\(this\.assertHistoryAccess\(\1\.threadAccess\),"open"!==\2&&this\.getConversation\(\1\.conversationId\)\?\.providerBlock!=null\)/g);
    const entry = unique(source, /return ([\w$]+)=>\(async function\(\{manager:[\w$]+,hostMode:[\w$]+,threadRecognition:[\w$]+,workspace:[\w$]+,params:([\w$]+),product:([\w$]+),historyPolicy:[\w$]+,source:[\w$]+,onRecoveryDetached:[\w$]+,onInitialTitleRequested:[\w$]+,canAcquireOwnership:[\w$]+,isCurrentResumeAttempt:([\w$]+),setHydrationCleanup:[\w$]+,schedule:[\w$]+\}\)\{(?:let [\w$,]+;)?if\(!\4\(\)\)return\{status:"not-ready",reason:"canceled"\}/g);
    const prepare = unique(source, /(?<![\w$])([\w$]+)=await ([\w$]+)\.prepare\(\{initialConversation:[\w$]+,conversation:[\w$]+,thread:[\w$]+,params:\{\.\.\.([\w$]+),preserveServerConfiguration:[\w$]+\},permissions:[\w$]+,serviceTier:[\w$]+\?\?null,workspaceRoots:[\w$]+,requestOptions:[\w$]+,markPreparation:[\w$]+\?\.markPreparation\}\);if\(!([\w$]+)\(\)\)return\{status:"not-ready",reason:"canceled"\};if\("status"in \1\|\|/g);
    const call = unique(source, /\}\)\(\{manager:this,hostMode:this\.runtime\.threadMode\(this\.hostId\),threadRecognition:this\.threadRecognition,workspace:this\.projectlessConversations,params:([\w$]+),product:([\w$]+),historyPolicy:this\.history,source:([\w$]+),onRecoveryDetached:([\w$]+)=>\{[\w$]+=\4\},onInitialTitleRequested:([\w$]+)=>this\.events\.emitInitialTitleRequested\(\5\),schedule:this\.scheduler\.schedule,canAcquireOwnership:[\w$]+,\.\.\.([\w$]+)\}\)/g);
    if (!run || !entry || !prepare || !call || !(run.index < entry.index && entry.index < prepare.index
      && prepare.index < call.index && call.index - run.index < 64000)
      || run[1] !== call[1] || run[2] !== call[3] || entry[1] !== call[6]
      || entry[2] !== prepare[3] || entry[3] !== prepare[2] || entry[4] !== prepare[4]) return;
    const [, params, product, intent, , , attempt] = call;
    if (new Set([params, product, intent, attempt]).size !== 4) return;
    const current = `${attempt}?.isCurrentResumeAttempt`;
    const wrap = `${runtime}?.product?.(${product},{manager:this,conversationId:${params}.conversationId,source:"view",isCurrent:${current}})??${product}`;
    const value = `(${intent}==="open"&&${params}.intent==="open"&&typeof ${current}==="function"?${wrap}:${product})/*CODEXHUB_HISTORY_PREPARE_V1*/`;
    const next = call[0].replace(`product:${product},`, () => `product:${value},`);
    result.source = source.slice(0, call.index) + next + source.slice(call.index + call[0].length);
    result.historyResume = true;
  }
  // Apply page coalescing, partial-history error visibility and the Retry CTA
  // together. Keep native transcript-projection errors on their original path.
  if (result.historyRetrySeen && !source.includes('CODEXHUB_HISTORY_RETRY_V1')) {
    const page = unique(result.source, /await ([\w$]+)\(([\w$]+),([\w$]+)\)\.loadOlderConversationHistoryPage\(([\w$]+),\[\],([\w$]+),([\w$]+)\(\3\),([\w$]+)\?\.trace\)/g);
    const failure = unique(result.source, /warning\(`Failed to load older thread history`,\{safe:\{conversationId:([\w$]+)\},sensitive:\{error:([\w$]+)\}\}\),([\w$]+)\(\1\),`stop`/g);
    const retry = unique(result.source, /onPrimaryCtaClick:\(\)=>\{([\w$]+)===`error`\?window\.location\.reload\(\):([\w$]+)\(null\)\},primaryCtaColor:`ghostActive`,primaryCtaText:[^;]{0,180}?id:`localConversation\.retryHistoryLoad`/g);
    const props = unique(result.source, /onLoadOlderHistory:([\w$]+),composerPresentation:[\w$]+,composerSubmitDisabled:[\w$]+\|\|[\w$]+,dotTaskKey:[\w$]+\?[\w$]+:void 0,conversationId:([\w$]+),hostId:([\w$]+),isThreadHistoryLoading:/g);
    if (source.includes('"Failed to load older thread history"')) {
      if (!source.includes('`Failed to load older thread history`')) adaptThreadPage();
    } else if (page && failure && retry && props && page[4] === failure[1] && page[4] === props[2]
      && failure.index > page.index && failure.index - page.index < 900
      && retry.index > failure.index && retry.index - failure.index < 8500
      && props.index > retry.index && props.index - retry.index < 2000) {
      const [, getManager, scope, host, thread] = page;
      const call = page[0].slice('await '.length);
      const context = `{hostId:${props[3]},conversationId:${thread}}`;
      const local = `(${guard}&&${props[3]}===\`local\`)`;
      const changes = [
        [page.index, page[0], `await (${runtime}?.page({hostId:${host},conversationId:${thread}},()=>${call})??${call})`],
        [failure.index, failure[0], failure[0].replace(`${failure[3]}(${thread}),\`stop\``, `(${local}?(${runtime}?.showError(${failure[2]})===false?void 0:${retry[2]}(${thread})):${failure[3]}(${thread})),\`stop\``)],
        [retry.index, retry[0], retry[0].replace(`${retry[2]}(null)`, `(${local}&&${runtime}?${runtime}.retry(${context},()=>${retry[2]}(null),${props[1]}):${retry[2]}(null))/*CODEXHUB_HISTORY_RETRY_V1*/`)],
      ];
      for (const [index, original, next] of changes.sort((a, b) => b[0] - a[0])) {
        result.source = result.source.slice(0, index) + next + result.source.slice(index + original.length);
      }
      result.historyRetry = true;
    }
  }
  // The numeric chunks split the alert from the page. Verify its state, the
  // stable callback chain, and the guarded paging entry before editing any part.
  function adaptThreadPage() {
    const text = result.source;
    const state = unique(text, /\[([\w$]+),([\w$]+)\]=\(0,[\w$]+\.useState\)\(null\),([\w$]+)="error"===([\w$]+)\|\|null!=([\w$]+)&&\1===\5/g);
    const show = unique(text, /(?<![\w$])([\w$]+)=([\w$]+)=>\{if\(\2!==([\w$]+)\)return!1;let\{hasRenderableTurns:([\w$]+)\}=([\w$]+)\.get\([\w$]+\.[\w$]+,\{conversationId:\3,isBackgroundSubagentsEnabled:!0\}\);return (\4\|\|)?([\w$]+)\(\3\),!\4\}/g);
    const page = unique(text, /(?<![\w$])([\w$]+)=async\(\)=>\{if\(null==([\w$]+)\|\|[\w$]+\)return"stop";let ([\w$]+)=[\w$]+\.[\w$]+\(\{name:"desktop\.thread_history_load",attributes:\{"history\.operation":"older"\}\}\);try\{let ([\w$]+)=([\w$]+)\.get\(([\w$]+\.[\w$]+),\2\),([\w$]+)=[\w$]+\.[\w$]+\(\5,\4\),[\w$]+=[\w$]+\.current\?\.refreshLoadedSearch;await (\7\.loadOlderConversationHistoryPage\(\2,\[\],[\w$]+\.[\w$]+,[\w$]+\.[\w$]+\(\4,"loadOlderConversationHistoryPage"\),\{trace:\3\?\.trace,threadAccess:[\w$]+\.[\w$]+\(\5\.value,\4,\2\)\}\))/g);
    const failure = unique(text, /catch\(([\w$]+)\)\{return ([\w$]+)\?\.finish\(\1\),[\w$]+\.[\w$]+\.warning\("Failed to load older thread history",\{safe:\{conversationId:([\w$]+)\},sensitive:\{error:\1\}\}\),([\w$]+)\(\3\),"stop"\}/g);
    const loader = unique(text, /let ([\w$]+)=([\w$]+\.[\w$]+)\(([\w$]+)\);[^;]{1,180}?\?\(([\w$]+)=\(\)=>null==([\w$]+)\|\|[\w$]+\?Promise\.resolve\("stop"\):\1\(\),[^;]{1,180};let ([\w$]+)=\4;/g);
    const props = unique(text, /loadOlderHistory:[\w$]+\?([\w$]+):void 0,conversationId:([\w$]+),hostId:([\w$]+),isReadOnly:/g);
    const retry = unique(text, /(?<![\w$])([\w$]+)\?\(0,[\w$]+\.jsx\)\(([\w$]+),\{onRetry:\(\)=>\{"error"===([\w$]+)\?window\.location\.reload\(\):([\w$()., ]{1,160})\}\}\):null/g);
    if (!state || !show || !page || !failure || !loader || !props || !retry
      || !(state.index < show.index && show.index < page.index && page.index < failure.index
        && failure.index < loader.index && loader.index < props.index && props.index < retry.index
        && loader.index - page.index < 1300 && retry.index - state.index < 9600)) return;
    const [, load, thread, trace, host, scope, atom, , call] = page;
    const [, error, , , notify] = failure;
    const visibleHost = props[3], setter = state[2], guardedLoad = loader[6];
    const alert = text.indexOf(`function ${retry[2]}(`);
    if (![state[5], show[3], failure[3], loader[5], props[2]].every(id => id === thread)
      || show[5] !== scope || failure[2] !== trace || loader[3] !== load || guardedLoad !== props[1]
      || show[7] !== setter || state[3] !== retry[1] || state[4] !== retry[3]
      || !text.slice(show.index, page.index).includes(`;let ${notify}=${loader[2]}(${show[1]});`)
      || !text.slice(retry.index, retry.index + 600).includes(`conversationId:${thread},hostId:${visibleHost},isThreadHistoryLoading:`)
      || alert < 0 || !text.slice(alert, alert + 700).includes('id:"localConversation.retryHistoryLoad"')
      || text.includes('__hubPartial') || text.includes('__hubPage')) return;

    const clear = `${setter}(null)`;
    if (retry[4] !== clear) {
      // Native evidence is read only. Require an actual call to the guarded
      // loader, a wired alert, and a visible failure even with existing turns.
      const linked = /^function [\w$]+\(([\w$]+)\)\{let [^;]{0,140}\{onRetry:([\w$]+)\}=\1;return [^;]{0,450}id:"localConversation\.retryHistoryLoad"[^;]{0,340}onPrimaryCtaClick:\2,/;
      result.historyRetryNative = !show[6] && alert < state.index
        && text.lastIndexOf(`function ${retry[2]}(`) === alert
        && [`(${clear},${guardedLoad}())`, `(${clear},void ${guardedLoad}())`].includes(retry[4])
        && linked.test(text.slice(alert, alert + 940));
      return;
    }
    // Keep the adapter restricted to the original, verified clear-only layout.
    if (!show[6]) return;
    const context = `{hostId:${visibleHost},conversationId:${thread}}`;
    const local = `${guard}&&${runtime}?.version===1&&${visibleHost}==="local"&&${scope}.get(${atom},${thread})==="local"`;
    const changes = [
      // Keep the native active-thread comparison, even on a late failure.
      [show, show[0].replace(`=${show[2]}=>`, () => `=(${show[2]},__hubPartial)=>`)
        .replace(`return ${show[4]}||`, () => `return ${show[4]}&&!__hubPartial||`)],
      [page, page[0].replace(';try{', ';let __hubPage;try{')
        .replace(call, () => `((__hubPage=${guard}&&${runtime}?.version===1&&${host}==="local"&&${runtime})?__hubPage.page({hostId:${host},conversationId:${thread}},()=>${call}):${call})`)],
      [failure, failure[0].replace(`${notify}(${thread})`, () => `(__hubPage?__hubPage.showError(${error})&&${notify}(${thread},true):${notify}(${thread}))`)],
      [retry, retry[0].replace(`${setter}(null)`, () => `(${local}?${runtime}.retry(${context},()=>${setter}(null),${guardedLoad}):${setter}(null))/*CODEXHUB_HISTORY_RETRY_V1*/`)],
    ];
    for (const [match, next] of changes.reverse()) {
      result.source = result.source.slice(0, match.index) + next + result.source.slice(match.index + match[0].length);
    }
    result.historyRetry = true;
  }
  if (result.historyResume || result.historyRetry) {
    const flags = {};
    if (result.historyResume) flags.historyResume = true;
    if (result.historyRetry) flags.historyRetry = true;
    result.source += '\n;globalThis.__CODEXHUB_HISTORY_RECOVERY_SOURCE__=Object.assign(globalThis.__CODEXHUB_HISTORY_RECOVERY_SOURCE__??{},{version:1},' + JSON.stringify(flags) + ');\n';
  }
  return result;
})
