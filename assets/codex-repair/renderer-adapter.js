// Pure source adapter used through CDP. No filesystem, network or page writes.
// Each feature validates its own structure and leaves unknown layouts intact.
(function adaptHubDesktopSource(source,options={}) {
  // The repair planner explicitly requests persistent model-only changes. CDP
  // keeps the opt-in marker and local-host boundary on every adapted call site.
  const runtime=options.persistentModelExperience!==true;
  const guard=!runtime?'true':'globalThis.__CODEXHUB_ENHANCED_MODE__?.modelControlsEnabled===true';
  const localGuard=host=>`(${guard}&&${host}==="local")`;
  const result={source,fastUi:false,fastRequest:false,fastRestore:false,ultraModels:false,ultraHost:false,power:false,ultraPreference:false,goal:false,pluginUi:false,browserUi:false,computerUi:false,locale:false};
  const rx=String.raw,shape=(...parts)=>new RegExp(parts.join(''),'g');
  // Count across supported versions, so a mixed or duplicated chunk also
  // stays untouched. Stop as soon as a second candidate is found.
  const oneLayout=(...rules)=>{
    let found;
    for(const [pattern,replace] of rules)for(const match of result.source.matchAll(pattern)){
      if(found)return false;
      found={match,replace};
    }
    if(!found)return false;
    const {match,replace}=found,next=replace(...match,match.groups);
    if(typeof next!=='string')return false;
    result.source=result.source.slice(0,match.index)+next+result.source.slice(match.index+match[0].length);
    return true;
  };
  const unique=(pattern,replace)=>oneLayout([pattern,replace]);
  // Native/webpack Desktop uses numeric async chunks and module-member calls.
  // Check complete auth/host/requirements/cache shapes, independently in each
  // duplicate chunk. The requirements converter and React memo/loading stay intact.
  if(source.includes('serviceTierAccess:')&&!source.includes('CODEXHUB_FAST_UI_V2')){
    result.fastUi=oneLayout([/(?<host>[\w$]+)=e\?\.hostId\?\?[\w$]+,(?<auth>[\w$]+)=\(0,[\w$]+\.[\w$]+\)\(\k<host>\),(?<allowed>[\w$]+)=(?<authCheck>\k<auth>\?\.authMethod===(?<q>["`])chatgpt\k<q>\|\|\k<auth>\?\.authMethod===\k<q>personalAccessToken\k<q>(?:\|\|\k<auth>\?\.authMethod===\k<q>amazonBedrock\k<q>)?),/g,
      (...args)=>{const match=args[0],groups=args.at(-1),at=result.source.indexOf(match),tail=result.source.slice(at+match.length,at+match.length+1100);
        const id=value=>value.replace(/[$]/g,'\\$&'),host=id(groups.host),auth=id(groups.auth),allowed=id(groups.allowed);
        const state=new RegExp(`^(?<method>[\\w$]+)=${auth}\\?\\.authMethod\\?\\?null;(?<memo>[\\w$]+)\\[0\\]!==${host}\\|\\|\\k<memo>\\[1\\]!==\\k<method>\\?\\((?<args>[\\w$]+)=\\{authMethod:\\k<method>,hostId:${host}\\},\\k<memo>\\[0\\]=${host},\\k<memo>\\[1\\]=\\k<method>,\\k<memo>\\[2\\]=\\k<args>\\):\\k<args>=\\k<memo>\\[2\\];let\\{data:(?<requirements>[\\w$]+),isPending:(?<pending>[\\w$]+)\\}=\\(0,[\\w$]+\\.[\\w$]+\\)\\([\\w$]+\\.[\\w$]+,\\k<args>\\),(?<loading>[\\w$]+)=!!${auth}\\?\\.isLoading\\|\\|${allowed}&&\\k<pending>;\\k<memo>\\[3\\]!==\\k<requirements>\\|\\|\\k<memo>\\[4\\]!==\\k<loading>\\|\\|\\k<memo>\\[5\\]!==${allowed}\\?\\((?<access>[\\w$]+)=${allowed}&&!\\k<loading>&&null!=\\k<requirements>\\?\\(0,[\\w$]+\\.[\\w$]+\\)\\(\\k<requirements>\\):null,\\k<memo>\\[3\\]=\\k<requirements>,\\k<memo>\\[4\\]=\\k<loading>,\\k<memo>\\[5\\]=${allowed},\\k<memo>\\[6\\]=\\k<access>\\):\\k<access>=\\k<memo>\\[6\\];let (?<value>[\\w$]+)=\\k<access>;return \\k<memo>\\[7\\]!==\\k<loading>\\|\\|\\k<memo>\\[8\\]!==\\k<value>\\?\\((?<result>[\\w$]+)=\\{serviceTierAccess:\\k<value>,isLoading:\\k<loading>\\}`);
        if(!state.test(tail))return null;
        return match.slice(0,-1)+`||${localGuard(groups.host)}/*CODEXHUB_FAST_UI_V2*/,`;
      }],
    // 26.1215 caches the auth-only helper by method, not by host. Apply the
    // exception *after* the memo lookup so switching hosts cannot reuse it.
    [shape(
      rx`function (?<check>[\w$]+)\((?<arg>[\w$]+)\)\{return"chatgpt"===\k<arg>\|\|"personalAccessToken"===\k<arg>\|\|"amazonBedrock"===\k<arg>\}`,
      rx`[\w$]+\.d\([\w$]+,\{\},\{[\w$]+:function\((?<input>[\w$]+)\)\{let [\w$,]+,(?<memo>[\w$]+)=\(0,[\w$]+\.[\w$]+\)\(19\),`,
      rx`(?<host>[\w$]+)=\k<input>\?\.hostId\?\?"local",(?<auth>[\w$]+)=[\w$]+\.[\w$]+\(\k<host>\),(?<method>[\w$]+)=\k<auth>\?\.authMethod;`,
      rx`\k<memo>\[0\]!==\k<method>\?\((?<cached>[\w$]+)=\k<check>\(\k<method>\),\k<memo>\[0\]=\k<method>,\k<memo>\[1\]=\k<cached>\):\k<cached>=\k<memo>\[1\];`,
      rx`(?<assignment>let (?<allowed>[\w$]+)=\k<cached>),(?<key>[\w$]+)=\k<auth>\?\.authMethod\?\?null;`,
      rx`\k<memo>\[2\]!==\k<host>\|\|\k<memo>\[3\]!==\k<key>\?\((?<args>[\w$]+)=\{authMethod:\k<key>,hostId:\k<host>\},[^;]{1,190};`,
      rx`let\{data:(?<data>[\w$]+),isPending:(?<pending>[\w$]+),isLoadingError:(?<failed>[\w$]+),error:(?<error>[\w$]+),refetch:(?<fetch>[\w$]+)\}=[\w$]+\.[\w$]+\([\w$]+\.[\w$]+,\k<args>\),`,
      rx`(?<busy>[\w$]+)=!!\k<auth>\?\.isLoading\|\|\k<allowed>&&\k<pending>;[^;]{1,140}\?\((?<access>[\w$]+)=\k<allowed>&&!\k<busy>&&null!=\k<data>\?[\w$]+\.[\w$]+\(\k<data>\):null,[^;]{1,160};`,
      rx`let (?<value>[\w$]+)=\k<access>;return [^;{}]{1,180}\?\((?<retry>[\w$]+)=\k<allowed>&&!\k<busy>&&\k<failed>&&[\w$]+\.[\w$]+\(0,\k<error>\)\?\k<fetch>:void 0,[^;{}]{1,230}=\{serviceTierAccess:\k<value>,isLoading:\k<busy>,retry:\k<retry>\}`
    ),(...args)=>{if(!runtime)return null;const g=args.at(-1);return args[0].replace(g.assignment,()=>g.assignment+'||'+localGuard(g.host)+'/*CODEXHUB_FAST_UI_V2*/');}]);
  }
  if(source.includes('priority:')&&!source.includes('CODEXHUB_FAST_REQUEST_V2')){
    result.fastRequest=unique(/async function(?: [\w$]+)?\((?<scope>[\w$]+),(?<host>[\w$]+)\)\{let (?<auth>[\w$]+)=await (?:\(0,[\w$]+\.[\w$]+\)|[\w$]+\.[\w$]+)\(\k<scope>,\k<host>\);(?<deny>if\((?<q>["`])chatgpt\k<q>!==\k<auth>&&\k<q>personalAccessToken\k<q>!==\k<auth>(?:&&\k<q>amazonBedrock\k<q>!==\k<auth>)?\))return null;let (?<requirements>[\w$]+)=await (?:\(0,[\w$]+\.[\w$]+\)|[\w$]+\.[\w$]+)\(\k<scope>,\k<host>,\{priority:\k<q>critical\k<q>\}\);return \k<scope>\.query\.setData\([\w$]+\.[\w$]+,\{authMethod:\k<auth>,hostId:\k<host>\},\k<requirements>\),(?:\(0,[\w$]+\.[\w$]+\)|[\w$]+\.[\w$]+)\(\k<requirements>\)\}/g,
      (...args)=>{const match=args[0],g=args.at(-1);if(!runtime&&!match.includes('=await (0,'))return null;return match.replace(g.deny,()=>g.deny.slice(0,-1)+`&&!${localGuard(g.host)})/*CODEXHUB_FAST_REQUEST_V2*/`);});
  }
  // Saved per-model speed is restored separately from reading the picker.
  // Leave ownership, the model tier check and async requirements lookup intact.
  if(runtime&&source.includes('"composer-speed-by-model-v1"')&&!source.includes('CODEXHUB_FAST_RESTORE_V1')){
    result.fastRestore=unique(shape(
      rx`function\((?<scope>[\w$]+),(?<auth>[\w$]+),(?<host>[\w$]+),(?<profile>[\w$]+),(?<model>[\w$]+),(?<overrides>[\w$]+)\)\{`,
      rx`let (?<owner>[\w$]+)=[\w$]+\(\k<scope>,\k<auth>,\k<host>,\k<profile>,\k<model>\.model\);if\(null==\k<owner>\|\|null==\k<auth>\)return;`,
      rx`let (?<saved>[\w$]+)=\k<overrides>\?\.get\(\k<owner>\.history\)\?\?[\w$]+\(\k<owner>\);if\(null==\k<saved>\)return;`,
      rx`let (?<tier>[\w$]+)=(?<tiers>[\w$]+)\.[\w$]+\(\k<model>,\k<saved>\);if\(null==\k<tier>\|\|!(?<check>[\w$]+\.[\w$]+\(\k<auth>\.authMethod\))\)return\{tier:null,owner:\k<owner>\};`,
      rx`let (?<args>[\w$]+)=\{hostId:\k<host>,authMethod:\k<auth>\.authMethod\},(?<state>[\w$]+)=\k<scope>\.get\((?<key>[\w$]+\.[\w$]+),\k<args>\),`,
      rx`(?<resolve>[\w$]+)=(?<data>[\w$]+)=>\k<tiers>\.[\w$]+\(\k<tier>,null==\k<data>\?null:\k<tiers>\.[\w$]+\(\k<data>\)\)\?\k<tier>:null;`,
      rx`return \k<state>\.isLoading\?\{tier:null,owner:\k<owner>,pending:\k<scope>\.query\.getOrFetch\(\k<key>,\k<args>\)\.then\(\k<resolve>,\(\)=>null\)\}:\{tier:\k<resolve>\(\k<state>\.data\),owner:\k<owner>\}\}`
    ),(...args)=>{const g=args.at(-1);return args[0].replace(g.check,()=>'('+g.check+'||'+localGuard(g.host)+')/*CODEXHUB_FAST_RESTORE_V1*/');});
  }
  if(source.includes('includeUltraReasoningEffort:')&&source.includes('1186680773')&&!source.includes('CODEXHUB_ULTRA_MODELS_V2')){
    result.ultraModels=oneLayout([/\(\{(?<params>[^;{}\n]{0,650})\},\{get:(?<get>[\w$]+),queryClient:[\w$]+,scope:[\w$]+\}\)=>\{(?<body>[^;\n]{0,2600}?),(?<gate>[\w$]+)=(?<include>[\w$]+)&&(?<read>\k<get>\([\w$]+\.[\w$]+,(?<q>["`])1186680773\k<q>\));return\{queryKey:/g,
      (...args)=>{const match=args[0],g=args.at(-1),host=g.params.match(/(?:^|,)hostId:([\w$]+)(?:,|$)/)?.[1],include=g.params.match(/(?:^|,)includeUltraReasoningEffort:([\w$]+)(?:=!0)?(?:,|$)/)?.[1];
        if(!host||include!==g.include)return null;
        const at=result.source.indexOf(match),tail=result.source.slice(at+match.length,at+match.length+2000),selected=tail.match(new RegExp(`includeUltraReasoningEffort:${g.gate.replace(/[$]/g,'\\$&')},isCustomModelProvider:([\\w$]+)`)),custom=selected?.[1];
        if(!custom||!g.body.includes(`${custom}=(0,`))return null;
        return match.replace(`${g.gate}=${g.include}&&${g.read}`,`${g.gate}=${g.include}&&(${g.read}||${localGuard(host)}&&${custom})/*CODEXHUB_ULTRA_MODELS_V2*/`);
      }],
    // Split-webview builds pass the gate directly to select(). A conversation
    // provider overrides the default; team catalogs are never a Hub catalog.
    [shape(
      rx`\(\{additionalAvailableModels:(?<extra>[\w$]+),authMethod:(?<auth>[\w$]+),enabledReasoningEfforts:(?<efforts>[\w$]+),hostId:(?<host>[\w$]+),includeUltraReasoningEffort:(?<include>[\w$]+)=!0,limit:[\w$]+,teamCatalog:(?<team>[\w$]+),conversationId:(?<thread>[\w$]+)\},`,
      rx`\{get:(?<get>[\w$]+),queryClient:[\w$]+,scope:[\w$]+\}\)=>\{let\{data:(?<data>[\w$]+)\}=\k<get>\([\w$]+\.[\w$]+,\k<host>,\{enabled:!1\}\),`,
      rx`(?<config>[\w$]+)=null==\k<data>\?null:(?<provider>[\w$]+)\.[\w$]+\(\k<data>\.config\),(?<override>[\w$]+)=null==\k<thread>\|\|null!=\k<team>\|\|[^\n]{1,600}?,`,
      rx`(?<custom>[\w$]+)=\k<provider>\.[\w$]+\(\k<config>,\k<override>\),[\w$]+=\k<custom>&&null==\k<override>,[^;\n]{1,630};return\{queryKey:[^\n]{1,830}?`,
      rx`\.sendRequest\("model/list",\{modelProvider:\k<override>,includeHidden:!0,[^\n]{1,380}?select:\k<get>\([\w$]+,\{additionalAvailableModels:\k<extra>,apiKeyDaybreakSupported:[\w$]+,authMethod:\k<auth>,autoModesEnabled:![\w$]+\.[\w$]+\(\k<config>\)&&!\k<custom>,`,
      rx`enabledReasoningEfforts:\k<efforts>\?\?Array\.from\(\k<get>\([\w$]+\.[\w$]+\)\),includeUltraReasoningEffort:\k<include>&&(?<read>\k<get>\([\w$]+\.[\w$]+,"1186680773"\))\}\)\}\}`
    ),(...args)=>{
      if(!runtime)return null;
      const g=args.at(-1);
      const eligible=localGuard(g.host)+'&&null=='+g.team+'&&'+g.custom+'&&('+g.override+'??'+g.config+'?.model_provider)==="ai-gateway"';
      return args[0].replace('includeUltraReasoningEffort:'+g.include+'&&'+g.read,()=>'includeUltraReasoningEffort:'+g.include+'&&('+g.read+'||'+eligible+')/*CODEXHUB_ULTRA_MODELS_V2*/');
    }]);
  }
  // Host bootstrap supplies the same capability to tool/model guidance. Keep it
  // aligned with the picker query; do not enable the official provider's gate.
  if(source.includes('includeUltraReasoningEffort:')&&source.includes('1186680773')&&!source.includes('CODEXHUB_ULTRA_HOST_V2')){
    result.ultraHost=oneLayout([/includeUltraReasoningEffort:(?<read>(?:\(0,[\w$]+\.[\w$]+\)|[\w$]+)\([\w$]+,(?<q>["`])1186680773\k<q>\))(?<middle>,isAuthLoading:(?<host>[\w$]+)\.hostId!==[\s\S]{0,700}?,isCustomModelProvider:)(?<custom>(?:\(0,[\w$]+\.[\w$]+\)|[\w$]+)\([\w$]+\)),workspaceDependenciesEnabled:/g,
      (...args)=>{const match=args[0],g=args.at(-1);return match.replace(g.read,`(${g.read}||${localGuard(`${g.host}.hostId`)}&&${g.custom})/*CODEXHUB_ULTRA_HOST_V2*/`);}],
    // New host options omit isCustomModelProvider. Bind the config to this
    // host's model-list cache key and the exact list passed into the options.
    [shape(
      rx`(?:,|let )(?<raw>[\w$]+)=(?<client>[\w$]+)\.getQueryData\(\[\.\.\.[\w$]+\.[\w$]+,(?<host>[\w$]+)\.hostId\]\)\?\.response\.config,[^;\n]{1,440}?,`,
      rx`(?<config>[\w$]+)=null==\k<raw>\?\k<raw>:(?<provider>[\w$]+)\.[\w$]+\(\k<raw>\),(?<key>[\w$]+)=[\w$]+\.[\w$]+\(\k<host>\.hostId,(?<auth>[\w$]+)\.authMethod\);`,
      rx`\k<provider>\.[\w$]+\(\k<config>\)&&\k<key>\.push\(\k<config>\?\.model_provider\?\?""\),"string"==typeof \k<config>\?\.model_catalog_json&&\k<key>\.push\(\k<config>\.model_catalog_json\);`,
      rx`let (?<list>[\w$]+)="local"!==\k<host>\.hostId\|\|\k<auth>\.isLoading\?void 0:\k<client>\.getQueryData\(\k<key>\);[^\n]{0,7000}?`,
      rx`authMethod:"local"===\k<host>\.hostId\?\k<auth>\.authMethod:null,[^;\n]{0,700}?enabledReasoningEfforts:(?<scope>[\w$]+)\.get\([\w$]+\.[\w$]+\),[^;\n]{0,380}?hostId:\k<host>\.hostId,`,
      rx`hasCloudEnvironment:\k<host>\.hasCloudEnvironment,requestedHistoryMode:\k<host>\.requestedHistoryMode,includeUltraReasoningEffort:(?<read>[\w$]+\.[\w$]+\(\k<scope>,"1186680773"\)),`,
      rx`isAuthLoading:"local"!==\k<host>\.hostId\|\|\k<auth>\.isLoading,isTabAvailable:[^\n]{1,480}?,workspaceDependenciesEnabled:[^;\n]{1,240}?,models:\k<list>\?\.nextCursor==null\?\k<list>\?\.data:void 0,`
    ),(...args)=>{
      if(!runtime)return null;
      const g=args.at(-1),key='includeUltraReasoningEffort:';
      return args[0].replace(key+g.read,()=>key+'('+g.read+'||'+localGuard(g.host+'.hostId')+'&&'+g.config+'?.model_provider==="ai-gateway")/*CODEXHUB_ULTRA_HOST_V2*/');
    }]);
  }
  if(options.modelExperienceOnly===true){
    if(result.fastUi||result.fastRequest||result.fastRestore||result.ultraModels||result.ultraHost){
      const flags=Object.fromEntries(Object.entries(result).filter(([k,v])=>k!=='source'&&v===true));
      result.source+='\n;globalThis.__CODEXHUB_MODEL_CONTROLS_SOURCE__=Object.assign(globalThis.__CODEXHUB_MODEL_CONTROLS_SOURCE__??{},{version:2},'+JSON.stringify(flags)+');\n';
    }
    return result;
  }
  if(!source.includes('CODEXHUB_POWER_V1'))result.power=unique(/function ([\w$]+)\(\{harborEnabled:([\w$]+),isElectron:([\w$]+),isEverydayWorkMode:([\w$]+)\}\)\{return \4\|\|\3&&\2\}/g,
    (m,fn,harbor,electron,work)=>`function ${fn}({harborEnabled:${harbor},isElectron:${electron},isEverydayWorkMode:${work}}){return ${work}||${electron}&&(${harbor}||(${guard}))/*CODEXHUB_POWER_V1*/}`);
  if(!source.includes('CODEXHUB_GOAL_V1'))result.goal=unique(/([\w$]+)=([\w$]+)\(`3074100722`\)&&([\w$]+)\(([\w$]+)\?\.config,`goals`\)===!0&&([\w$]+)!==`cloud`(&&![\w$]+)?(?=,)/g,
    (m,value,gate,read,config,mode,side='')=>`${value}=((${gate}(\`3074100722\`)&&${read}(${config}?.config,\`goals\`)===!0)||(${guard}))&&${mode}!==\`cloud\`${side}/*CODEXHUB_GOAL_V1*/`);
  if(source.includes('openPluginInstall')&&!source.includes('CODEXHUB_PLUGIN_UI_V1'))result.pluginUi=unique(/\{authMethod:([\w$]+)\}=([\w$]+)\(\),((?:\{data:[\w$]+\}=[\w$]+\(\),)?)([\w$]+)=([\w$]+)\(\1\),/g,
    (m,auth,hook,middle,blocked,isBlocked)=>`{authMethod:${auth}}=${hook}(),${middle}${blocked}=${isBlocked}(${auth})&&!(${guard})/*CODEXHUB_PLUGIN_UI_V1*/,`);
  if(source.includes('openPluginInstall')&&!result.pluginUi&&!source.includes('CODEXHUB_PLUGIN_UI_V1'))result.pluginUi=unique(/\{authMethod:([\w$]+)\}=([\w$]+)\(\),([^;]{0,2500}?)([\w$]+)=([\w$]+)\(\1\),([\w$]+=[\w$]+\.kind===`manage`,)/g,
    (m,auth,hook,middle,blocked,isBlocked,tail)=>`{authMethod:${auth}}=${hook}(),${middle}${blocked}=${isBlocked}(${auth})&&!(${guard})/*CODEXHUB_PLUGIN_UI_V1*/,${tail}`);
  if(source.includes('locale_source')&&!source.includes('CODEXHUB_LOCALE_V1'))result.locale=unique(/([\w$]+=)([\w$]+)\?\.get\(`enable_i18n`,!1\)/g,
    (m,assign,layer)=>`${assign}(${layer}?.get(\`enable_i18n\`,!1)||(${guard}))/*CODEXHUB_LOCALE_V1*/`);
  if(source.includes('533078438')&&!source.includes('CODEXHUB_PLUGIN_SIDEBAR_V1')){
    result.pluginUi=unique(/\{authMethod:([\w$]+)\}=([\w$]+)\(\),([\w$]+)=([\w$]+)\(`533078438`\),([\w$]+)=([\w$]+)\(\1\),([\w$]+)=e&&\3&&\5,([\w$]+)=([\w$]+)\(\{hostId:([\w$]+)\}\),([\w$]+)=e&&\8&&!\5,/g,
      (m,auth,authHook,flag,gate,blocked,isBlocked,disabled,available,availability,host,enabled)=>`{authMethod:${auth}}=${authHook}(),${flag}=${gate}(\`533078438\`),${blocked}=${isBlocked}(${auth})&&!(${guard}),${disabled}=e&&${flag}&&${blocked},${available}=${availability}({hostId:${host}}),${enabled}=e&&${available}&&!${blocked},/*CODEXHUB_PLUGIN_SIDEBAR_V1*/`)||result.pluginUi;
  }
  if(source.includes('featureName:`computer_use`')||source.includes('showComputerUseSetup')){
    result.computerUi=unique(/([\w$]+)=([\w$]+)\(`1506311413`\)(?=,|;)/g,
      (m,v,fn)=>`${v}=(${fn}(\`1506311413\`)||(${guard}))/*CODEXHUB_COMPUTER_UI_V1*/`);
  }
  // Preserve configuration, loading and host checks. Only the rollout gates
  // are compatible here; main-process/runtime repair is a separate operation.
  if(source.includes('featureName:`browser_use`')&&source.includes('featureName:`browser_use_external`')&&!source.includes('CODEXHUB_BROWSER_UI_V1')) {
    for(const id of ['410262010','410065390']) {
      if(unique(new RegExp(`([\\w$]+)=([\\w$]+)\\(\x60${id}\x60\\)(?=,)`,'g'),
        (m,v,fn)=>`${v}=(${fn}(\`${id}\`)||(${guard}))/*CODEXHUB_BROWSER_UI_V1*/`))result.browserUi=true;
    }
  }
  // Keep the normal ChatGPT account path. Only a failed account-settings query
  // in a Hub-managed local session uses the existing local preference API.
  function ultraFallback(text) {
    if(text.includes('CODEXHUB_ULTRA_PREF_V1'))return null;
    const read=[...text.matchAll(/([\w$]+)\(([\w$]+)\.showUltraInModelPickerSlider\)\.catch\(\(\)=>!1\)/g)];
    const write=[...text.matchAll(/await ([\w$]+)\(([\w$]+),([\w$]+)\.showUltraInModelPickerSlider,!1\)\.catch\(\(\)=>\{\}\)/g)];
    if(read.length!==1||write.length!==1||read[0][2]!==write[0][3])return null;
    const readFn=read[0][1],settings=read[0][2],writeFn=write[0][1];
    const mutation=/async function ([\w$]+)\(([\w$]+),([\w$]+)\)\{let ([\w$]+)=\2\.query\.snapshot\(([\w$]+)\),([\w$]+)=\4\.getData\(\);\4\.setData\(([\w$]+)=>\7==null\?\7:\{\.\.\.\7,ultraEffortEnabled:\3\}\);try\{await \2\.get\(([\w$]+)\)\.setUltraEffortEnabled\(\3\),await Promise\.all\(\[\4\.invalidate\(\),\2\.query\.snapshot\(([\w$]+)\)\.invalidate\(\)\]\)\}catch\(([\w$]+)\)\{throw \4\.setData\(\6\),\10\}\}/g;
    const mutations=[...text.matchAll(mutation)];if(mutations.length!==1)return null;
    const [,fn,scope,enabled,snapshot,query,previous,cached,client,tpp]=mutations[0];
    let next=text.replace(mutation,()=>`async function ${fn}(${scope},${enabled}){let ${snapshot}=${scope}.query.snapshot(${query}),${previous}=${snapshot}.getData();${snapshot}.setData(${cached}=>${cached}==null?${cached}:{...${cached},ultraEffortEnabled:${enabled}});if(${previous}?.ultraEffortLocalFallback===!0&&(${guard})){try{await ${writeFn}(${scope},${settings}.showUltraInModelPickerSlider,${enabled});await ${snapshot}.invalidate();return}catch(error){throw ${snapshot}.setData(${previous}),error}}try{await ${scope}.get(${client}).setUltraEffortEnabled(${enabled}),await Promise.all([${snapshot}.invalidate(),${scope}.query.snapshot(${tpp}).invalidate()])}catch(error){throw ${snapshot}.setData(${previous}),error}}`);
    // Match a complete query body with a lexical brace scanner. Quotes,
    // comments and templates cannot accidentally terminate a source fragment.
    function bodyEnd(start){let depth=1,quote=null,escaped=false,line=false,block=false;
      for(let i=start;i<next.length;i++){const c=next[i],n=next[i+1];
        if(line){if(c==='\n')line=false;continue;}if(block){if(c==='*'&&n==='/'){block=false;i++;}continue;}
        if(quote){if(escaped){escaped=false;continue;}if(c==='\\'){escaped=true;continue;}if(c===quote)quote=null;continue;}
        if(c==='"'||c==="'"||c==='`'){quote=c;continue;}if(c==='/'&&n==='/'){line=true;i++;continue;}if(c==='/'&&n==='*'){block=true;i++;continue;}
        if(c==='{')depth++;else if(c==='}'&&--depth===0)return i;
      }return -1;
    }
    const queries=[];let probe=0;
    for(;;){const anchor=next.indexOf('.userSettings());',probe);if(anchor<0)break;probe=anchor+17;
      const start=next.lastIndexOf('queryFn:async()=>{',anchor);if(start<0||anchor-start>4000)continue;
      const body=start+'queryFn:async()=>{'.length,end=bodyEnd(body);if(end<0)continue;
      const success=next.slice(body,end);if(!success.includes('model_picker_persists_ultra_effort'))continue;
      queries.push({start,end,success});
    }
    if(queries.length!==1)return null;
    const q=queries[0];
    next=next.slice(0,q.start)+`queryFn:async()=>{try{${q.success}}catch(error){if(!(${guard}))throw error;return{lockdownModeEnabled:!1,ultraEffortEnabled:await ${readFn}(${settings}.showUltraInModelPickerSlider).catch(()=>!1)===!0,ultraEffortLocalFallback:!0/*CODEXHUB_ULTRA_PREF_V1*/}}}`+next.slice(q.end+1);
    const key='queryKey:[`chatgpt-ultra-effort-migration`]';const at=next.indexOf(key);
    if(at<0||next.indexOf(key,at+key.length)>=0)return null;
    const from=Math.max(0,at-1200),segment=next.slice(from,at),old='.setUltraEffortEnabled(!0).catch(()=>{})';
    if(segment.split(old).length!==2)return null;
    // Preserve a local preference when the migration's remote write fails.
    next=next.slice(0,from)+segment.replace(old,`.setUltraEffortEnabled(!0).catch(error=>{if(${guard})throw error})/*CODEXHUB_ULTRA_MIGRATION_V1*/`)+next.slice(at);
    return next;
  }
  if(source.includes('showUltraInModelPickerSlider')&&source.includes('model_picker_persists_ultra_effort')){
    const next=ultraFallback(result.source);if(next){result.source=next;result.ultraPreference=true;}
  }
  if(Object.entries(result).some(([k,v])=>k!=='source'&&v===true)){
    const flags=Object.fromEntries(Object.entries(result).filter(([k,v])=>k!=='source'&&v===true));
    result.source+='\n;globalThis.__CODEXHUB_MODEL_CONTROLS_SOURCE__=Object.assign(globalThis.__CODEXHUB_MODEL_CONTROLS_SOURCE__??{},{version:2},'+JSON.stringify(flags)+');\n';
  }
  return result;
})
