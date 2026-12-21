'use strict';
// Isolated fixtures only: never starts Hub/Codex or reads the user's config.
const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),vm=require('node:vm'),zlib=require('node:zlib');
const {spawnSync}=require('node:child_process');
const {Plan,run,hash,archiveRead,archiveWrite,axValid}=require('../assets/codex-repair/hub-repair.cjs');
const adapter=vm.runInNewContext(fs.readFileSync(path.join(__dirname,'../assets/codex-repair/renderer-adapter.js'),'utf8'));
const nativeUi='function hook(e){let args,access,result,memo=(0,react.c)(10),root=(0,state.host)(hostKey),host=e?.hostId??root,auth=(0,authNs.read)(host),allowed=auth?.authMethod==="chatgpt"||auth?.authMethod==="personalAccessToken"||auth?.authMethod==="amazonBedrock",method=auth?.authMethod??null;memo[0]!==host||memo[1]!==method?(args={authMethod:method,hostId:host},memo[0]=host,memo[1]=method,memo[2]=args):args=memo[2];let{data:requirements,isPending:pending}=(0,queryNs.read)(queryNs.key,args),loading=!!auth?.isLoading||allowed&&pending;memo[3]!==requirements||memo[4]!==loading||memo[5]!==allowed?(access=allowed&&!loading&&null!=requirements?(0,converter.convert)(requirements):null,memo[3]=requirements,memo[4]=loading,memo[5]=allowed,memo[6]=access):access=memo[6];let value=access;return memo[7]!==loading||memo[8]!==value?(result={serviceTierAccess:value,isLoading:loading},memo[7]=loading,memo[8]=value,memo[9]=result):result=memo[9],result}';
const nativeRequest='const request=async function(scope,host){let method=await (0,authNs.read)(scope,host);if("chatgpt"!==method&&"personalAccessToken"!==method&&"amazonBedrock"!==method)return null;let requirements=await (0,queryNs.read)(scope,host,{priority:"critical"});return scope.query.setData(queryNs.key,{authMethod:method,hostId:host},requirements),(0,converter.convert)(requirements)};';
const nativeUltra='const query=({authMethod:auth,enabledReasoningEfforts:efforts,hostId:host,includeUltraReasoningEffort:include=!0},{get:getter,queryClient:cache,scope:scope})=>{let config=getter(configNs.key,host),custom=(0,provider.isCustom)(config),gate=include&&getter(configNs.JW,"1186680773");return{queryKey:[host],queryFn:()=>client.sendRequest("model/list",{includeHidden:!0}),select:({data:models})=>selectModels({includeUltraReasoningEffort:gate,isCustomModelProvider:custom,models,enabledReasoningEfforts:efforts})}};';
const nativeHost='const hostOptions={hostId:options.hostId,includeUltraReasoningEffort:(0,gateNs.read)(scope,"1186680773"),isAuthLoading:options.hostId!==hostNs.local||auth.isLoading,isTabAvailable:()=>true,isCustomModelProvider:(0,provider.isCustom)(config),workspaceDependenciesEnabled:false};';
function fixture(fn){const dir=fs.mkdtempSync(path.join(os.tmpdir(),'hub-repair-test-'));const home=path.join(dir,'home'),localRoot=path.join(dir,'local'),backupRoot=path.join(home,'hub-desktop-repair-backups');fs.mkdirSync(home);fs.mkdirSync(localRoot);try{return fn({dir,home,localRoot,backupRoot,kind:'models'});}finally{fs.rmSync(dir,{recursive:true,force:true});}}
function makeArchive(files){const a={header:{files:{}},entries:[]};for(const [name,text]of Object.entries(files)){const parts=name.split('/');let node=a.header;for(const part of parts.slice(0,-1))node=node.files[part]??=({files:{}});const entry={offset:'0',size:Buffer.byteLength(text)};node.files[parts.at(-1)]=entry;a.entries.push({name,entry,bytes:Buffer.from(text)});}return archiveWrite(a);}
test('planning is read-only and restore survives a new planner',()=>fixture(o=>{
  const f=path.join(o.home,'config.toml');fs.writeFileSync(f,'original');const p=new Plan(o);p.file(f,Buffer.from('managed'));assert.equal(fs.readFileSync(f,'utf8'),'original');assert.equal(fs.existsSync(o.backupRoot),false);
  const backup=p.commit();assert.equal(fs.readFileSync(f,'utf8'),'managed');assert.equal(run({...o,action:'restore',backup,verifyOnly:true}).canRestore,true);assert.equal(fs.readFileSync(f,'utf8'),'managed');
  run({...o,action:'restore',backup});assert.equal(fs.readFileSync(f,'utf8'),'original');
}));
test('restore refuses later edits before restoring any other file',()=>fixture(o=>{
  const a=path.join(o.home,'a'),b=path.join(o.home,'b');fs.writeFileSync(a,'A');fs.writeFileSync(b,'B');const p=new Plan(o);p.file(a,Buffer.from('AA'));p.file(b,Buffer.from('BB'));const backup=p.commit();fs.writeFileSync(b,'user edit');assert.throws(()=>run({...o,action:'restore',backup}),/修复后文件已被修改/);assert.equal(fs.readFileSync(a,'utf8'),'AA');assert.equal(fs.readFileSync(b,'utf8'),'user edit');
}));
test('commit refuses changes made after planning',()=>fixture(o=>{const f=path.join(o.home,'a');fs.writeFileSync(f,'before');const p=new Plan(o);p.file(f,Buffer.from('candidate'));fs.writeFileSync(f,'new');assert.throws(()=>p.commit(),/文件已变化/);assert.equal(fs.readFileSync(f,'utf8'),'new');}));
test('path guard rejects an unrelated target and protected package directory',()=>fixture(o=>{const p=new Plan(o);assert.throws(()=>p.file(path.join(o.dir,'outside'),Buffer.from('x')),/超出/);const protectedRoot=path.join(o.home,'WindowsApps','OpenAI.Codex');fs.mkdirSync(protectedRoot,{recursive:true});assert.throws(()=>p.file(path.join(protectedRoot,'app.asar'),Buffer.from('x')),/商店安装目录/);}));
test('restore verifies backup bytes and does not trust an edited scope',()=>fixture(o=>{const f=path.join(o.home,'a');fs.writeFileSync(f,'before');const p=new Plan(o);p.file(f,Buffer.from('after'));const backup=p.commit();const m=JSON.parse(fs.readFileSync(path.join(backup,'manifest.json')));m.roots.push(o.dir);fs.writeFileSync(path.join(backup,'manifest.json'),JSON.stringify(m));assert.throws(()=>run({...o,action:'restore',backup}),/范围已变化/);assert.equal(fs.readFileSync(f,'utf8'),'after');}));
test('restore removes newly created files and never invents an original',()=>fixture(o=>{const f=path.join(o.home,'a');const p=new Plan(o);p.file(f,Buffer.from('created'));const backup=p.commit();run({...o,action:'restore',backup});assert.equal(fs.existsSync(f),false);}));
test('AX validation requires a complete Brotli encoded WebAssembly module',()=>{const wasm=Buffer.from('0061736d01000000','hex');assert.equal(axValid(zlib.brotliCompressSync(wasm)),true);assert.equal(axValid(zlib.brotliCompressSync(Buffer.from('not wasm'))),false);assert.equal(axValid(Buffer.from('corrupt')),false);});
test('ASAR round trip preserves executable, unpacked, links and unchanged bytes',()=>fixture(o=>{const a={header:{files:{'a.js':{offset:'0',size:2,executable:true,integrity:{algorithm:'SHA256',hash:'',blockSize:2,blocks:[]}},'native.node':{size:4,unpacked:true},alias:{link:'a.js'}}},entries:[]};a.entries.push({name:'a.js',entry:a.header.files['a.js'],bytes:Buffer.from('ok')});const raw=archiveWrite(a),file=path.join(o.home,'app.asar');fs.writeFileSync(file,raw);const b=archiveRead(file);assert.equal(b.entries.length,1);assert.equal(b.entries[0].bytes.toString(),'ok');assert.equal(b.header.files['a.js'].executable,true);assert.equal(b.header.files['native.node'].unpacked,true);assert.equal(b.header.files.alias.link,'a.js');assert.equal(b.header.files['a.js'].integrity.hash,hash(Buffer.from('ok')));assert.deepEqual(archiveWrite(b),raw);}));
test('Power adapter preserves normal behavior outside Hub and rejects ambiguous source',()=>{
  const source='function choose({harborEnabled:h,isElectron:e,isEverydayWorkMode:w}){return w||e&&h}';const a=adapter(source);assert.equal(a.power,true);
  const evaluate=(enabled,args)=>vm.runInNewContext(a.source+';choose('+JSON.stringify(args)+')',{globalThis:{__CODEXHUB_ENHANCED_MODE__:{modelControlsEnabled:enabled}}});
  assert.equal(evaluate(false,{harborEnabled:false,isElectron:true,isEverydayWorkMode:false}),false);assert.equal(evaluate(true,{harborEnabled:false,isElectron:true,isEverydayWorkMode:false}),true);assert.equal(evaluate(true,{harborEnabled:false,isElectron:false,isEverydayWorkMode:false}),false);
  assert.equal(adapter(source+source).power,false);assert.equal(adapter('function unknown(){return false}').source,'function unknown(){return false}');
});
test('native Fast request preserves authentication scope, requirements, caching and independent speed modes',async()=>{
  const changed=adapter(nativeRequest);assert.equal(changed.fastRequest,true);assert.equal(adapter(changed.source).source,changed.source);
  for(const managed of [false,true])for(const host of ['local','remote'])for(const method of ['apikey','chatgpt','personalAccessToken','amazonBedrock',null])for(const fast of [true,false]){
    const events=[],requirements={requirements:{featureRequirements:{fast_mode:fast,ultrafast_mode:true}},supportsIndependentSpeedModes:true},scope={query:{setData(key,args,data){assert.equal(key,'requirements');assert.equal(args.authMethod,method);assert.equal(args.hostId,host);assert.equal(data,requirements);events.push('cache');}}};
    const fn=vm.runInNewContext(changed.source+';request',{globalThis:{__CODEXHUB_ENHANCED_MODE__:{modelControlsEnabled:managed}},authNs:{read:async(s,h)=>{assert.equal(s,scope);assert.equal(h,host);events.push('auth');return method;}},queryNs:{key:'requirements',read:async(s,h,o)=>{assert.equal(s,scope);assert.equal(h,host);assert.equal(o.priority,'critical');events.push('requirements');return requirements;}},converter:{convert:r=>{events.push('convert');return{fast:r.requirements.featureRequirements.fast_mode,ultrafast:r.supportsIndependentSpeedModes&&r.requirements.featureRequirements.ultrafast_mode};}}});
    const result=await fn(scope,host),allowed=method==='chatgpt'||method==='personalAccessToken'||method==='amazonBedrock'||managed&&host==='local';
    assert.deepEqual(events,allowed?['auth','requirements','cache','convert']:['auth']);assert.deepEqual(result,allowed?{fast,ultrafast:true}:null);
  }
});
test('native Fast hook keeps loading, memo invalidation, host and converter results',()=>{
  const changed=adapter(nativeUi);assert.equal(changed.fastUi,true);assert.equal(adapter(changed.source).source,changed.source);
  for(const managed of [false,true]){
    let state;const memo=Array(10).fill(Symbol.for('react.memo_cache_sentinel'));
    const fn=vm.runInNewContext(changed.source+';hook',{globalThis:{__CODEXHUB_ENHANCED_MODE__:{modelControlsEnabled:managed}},react:{c:()=>memo},hostKey:0,requirementsKey:1,state:{host:()=>'local'},authNs:{read:h=>{assert.equal(h,state.host);return state.auth;}},queryNs:{read:(key,args)=>{assert.equal(args.hostId,state.host);assert.equal(args.authMethod,state.auth?.authMethod??null);return{data:state.data,isPending:state.pending};}},converter:{convert:r=>({fast:r.fast,ultrafast:r.ultrafast})}});
    for(const host of ['local','remote'])for(const method of ['apikey','chatgpt','personalAccessToken','amazonBedrock'])for(const loading of [false,true])for(const pending of [false,true])for(const fast of [true,false]){
      state={host,auth:{authMethod:method,isLoading:loading},data:{fast,ultrafast:true},pending};const actual=fn({hostId:host}),allowed=method!=='apikey'||managed&&host==='local',busy=loading||allowed&&pending;
      assert.equal(actual.isLoading,busy);assert.deepEqual(JSON.parse(JSON.stringify(actual.serviceTierAccess)),allowed&&!busy?{fast,ultrafast:true}:null);
    }
  }
});
test('native Ultra query and host bootstrap preserve provider, opt-in and model capability filters',()=>{
  const query=adapter(nativeUltra),host=adapter(nativeHost);assert.equal(query.ultraModels,true);assert.equal(host.ultraHost,true);
  for(const managed of [false,true])for(const local of [false,true])for(const custom of [false,true])for(const enabled of [false,true])for(const gate of [false,true]){
    const hostId=local?'local':'remote',models=[{model:'with-ultra',supportedReasoningEfforts:['high','ultra']},{model:'high-only',supportedReasoningEfforts:['high']}],efforts=['high','ultra'];
    const context={globalThis:{__CODEXHUB_ENHANCED_MODE__:{modelControlsEnabled:managed}},configNs:{key:0,JW:1},provider:{isCustom:()=>custom},selectModels:o=>({...o,models:o.models.map(m=>({...m,supportedReasoningEfforts:m.supportedReasoningEfforts.filter(e=>e!=='ultra'||o.includeUltraReasoningEffort)}))}),options:{hostId},scope:{},gateNs:{read:()=>gate},hostNs:{local:'local'},auth:{isLoading:false},config:{}};
    const q=vm.runInNewContext(query.source+';query',context),actual=q({hostId,includeUltraReasoningEffort:enabled,enabledReasoningEfforts:efforts},{get:key=>key===0?{}:gate,queryClient:{},scope:{}}).select({data:models});
    const allowed=gate||managed&&local&&custom;assert.equal(actual.includeUltraReasoningEffort,enabled&&allowed);assert.equal(actual.enabledReasoningEfforts,efforts);assert.deepEqual(actual.models[1].supportedReasoningEfforts,['high']);assert.deepEqual(actual.models[0].supportedReasoningEfforts,enabled&&allowed?['high','ultra']:['high']);
    assert.equal(vm.runInNewContext(host.source+';hostOptions.includeUltraReasoningEffort',context),allowed);
  }
});
test('native model adapters reject ambiguity and altered variable bindings without touching neighbors',()=>{
  for(const [source,key]of [[nativeUi,'fastUi'],[nativeRequest,'fastRequest'],[nativeUltra,'ultraModels'],[nativeHost,'ultraHost']]){assert.equal(adapter(source+source)[key],false);assert.equal(adapter(adapter(source).source).source,adapter(source).source);}
  assert.equal(adapter(nativeRequest.replace('hostId:host','hostId:other')).fastRequest,false);
  assert.equal(adapter(nativeRequest.replace('(requirements)}','(other)}')).fastRequest,false);
  assert.equal(adapter(nativeRequest.replace('return null;','return!1;')).fastRequest,false);
  assert.equal(adapter(nativeUi.replace('auth?.authMethod==="amazonBedrock"','other?.authMethod==="amazonBedrock"')).fastUi,false);
  assert.equal(adapter(nativeUltra.replace('include&&!','include&&extra&&!').replace('gate=include&&getter','gate=include&&extra&&getter')).ultraModels,false);
  assert.equal(adapter(nativeHost.replace('(config),workspace','(config,extra),workspace')).ultraHost,false);
  const source=nativeRequest+'function untouched(){return "neighbor"}';assert.ok(adapter(source).source.includes('function untouched(){return "neighbor"}'));
});
// Synthetic split-webview modules; use different identifiers from the desktop.
const splitUi=[
  'function accepts(a){return"chatgpt"===a||"personalAccessToken"===a||"amazonBedrock"===a}',
  'loader.d(out,{},{hook:function(input){let cached,args,access,retry,result,m=(0,react.c)(19),host=input?.hostId??"local",auth=session.read(host),method=auth?.authMethod;',
  'm[0]!==method?(cached=accepts(method),m[0]=method,m[1]=cached):cached=m[1];let allowed=cached,key=auth?.authMethod??null;',
  'm[2]!==host||m[3]!==key?(args={authMethod:key,hostId:host},m[2]=host,m[3]=key,m[4]=args):args=m[4];',
  'let{data:info,isPending:pending,isLoadingError:failed,error:err,refetch:reload}=query.read(query.key,args),busy=!!auth?.isLoading||allowed&&pending;',
  'm[5]!==info||m[6]!==busy||m[7]!==allowed?(access=allowed&&!busy&&null!=info?tiers.convert(info):null,m[5]=info,m[6]=busy,m[7]=allowed,m[8]=access):access=m[8];',
  'let value=access;return m[9]!==err||m[10]!==busy||m[11]!==failed||m[12]!==allowed||m[13]!==reload?(retry=allowed&&!busy&&failed&&query.canRetry(0,err)?reload:void 0,m[9]=err,m[10]=busy,m[11]=failed,m[12]=allowed,m[13]=reload,m[14]=retry):retry=m[14],',
  'm[15]!==busy||m[16]!==value||m[17]!==retry?(result={serviceTierAccess:value,isLoading:busy,retry:retry},m[15]=busy,m[16]=value,m[17]=retry,m[18]=result):result=m[18],result},accepts:accepts});'
].join('');
const splitRequest=nativeRequest.replace(/\(0,([\w.]+)\)/g,'$1');
const splitRestore=[
  'const pref="composer-speed-by-model-v1",restore=function(scope,auth,host,profile,model,changes){',
  'let entry=owner(scope,auth,host,profile,model.model);if(null==entry||null==auth)return;',
  'let saved=changes?.get(entry.history)??read(entry);if(null==saved)return;',
  'let tier=tiers.forModel(model,saved);if(null==tier||!session.accepts(auth.authMethod))return{tier:null,owner:entry};',
  'let args={hostId:host,authMethod:auth.authMethod},state=scope.get(query.key,args),check=data=>tiers.allows(tier,null==data?null:tiers.convert(data))?tier:null;',
  'return state.isLoading?{tier:null,owner:entry,pending:scope.query.getOrFetch(query.key,args).then(check,()=>null)}:{tier:check(state.data),owner:entry}};'
].join('');
test('split Fast picker keeps pending, retries, requirement denials and host changes with a shared memo',()=>{
  const edited=adapter(splitUi),out={},memo=Array(19).fill(Symbol()),auth={authMethod:'apikey'},mode={modelControlsEnabled:true};
  const reload=()=>{},data={fast:false,ultrafast:true},state={data,refetch:reload};
  assert.equal(edited.fastUi,true);
  vm.runInNewContext(edited.source,{globalThis:{__CODEXHUB_ENHANCED_MODE__:mode},out,loader:{d:(target,_,hooks)=>Object.assign(target,hooks)},
    react:{c:()=>memo},session:{read:()=>auth},query:{read:()=>state,canRetry:(_,err)=>err==='temporary'},tiers:{convert:v=>v}});
  assert.equal(out.accepts('apikey'),false);
  assert.equal(out.hook().serviceTierAccess,data);
  assert.equal(out.hook({hostId:'remote'}).serviceTierAccess,null);
  assert.equal(out.hook().serviceTierAccess,data);
  state.isPending=true;
  assert.equal(out.hook().isLoading,true);
  assert.equal(out.hook().serviceTierAccess,null);
  Object.assign(state,{data:null,isPending:false,isLoadingError:true,error:'temporary'});
  assert.equal(out.hook().retry,reload);
  assert.equal(out.hook({hostId:'remote'}).retry,undefined);
  state.error='permanent';
  assert.equal(out.hook().retry,undefined);
  state.data=data;mode.modelControlsEnabled=false;
  assert.equal(out.hook().serviceTierAccess,null);
  auth.authMethod='chatgpt';
  assert.equal(out.hook({hostId:'remote'}).serviceTierAccess,data);
});
test('split Fast direct calls preserve critical cache reads, disabled response and failure',async()=>{
  const edited=adapter(splitRequest),requirements={fast:false},events=[];
  assert.equal(edited.fastRequest,true);
  const request=vm.runInNewContext(edited.source+';request',{globalThis:{__CODEXHUB_ENHANCED_MODE__:{modelControlsEnabled:true}},
    authNs:{read:async()=>'apikey'},queryNs:{key:2,read:async(s,h,options)=>{events.push(options.priority);if(s.fail)throw Error('offline');return requirements;}},
    converter:{convert:r=>r}});
  const scope={query:{setData(key,args,r){events.push([key,args.hostId,args.authMethod,r]);}}};
  assert.equal(await request(scope,'remote'),null);
  assert.equal(await request(scope,'local'),requirements);
  assert.deepEqual(events,['critical',[2,'local','apikey',requirements]]);
  await assert.rejects(request({fail:true},'local'),/offline/);
});
test('split speed restore keeps the owner, model support, pending lookup and server denial',async()=>{
  const edited=adapter(splitRestore),mode={modelControlsEnabled:true},entry={history:{}},state={data:{fast:true}};
  assert.equal(edited.fastRestore,true);
  const restore=vm.runInNewContext(edited.source+';restore',{globalThis:{__CODEXHUB_ENHANCED_MODE__:mode},session:{accepts:method=>method==='chatgpt'},
    owner:()=>entry,read:e=>e.history.saved,query:{key:2},tiers:{forModel:(m,v)=>m.supported?v:null,allows:(_,d)=>d?.fast,convert:v=>v}});
  const scope={get:()=>state,query:{getOrFetch:async(key,args)=>{assert.equal(key,2);assert.equal(args.hostId,'local');if(state.error)throw Error('offline');return state.data;}}};
  const pick=(host='local',supported=true)=>restore(scope,{authMethod:'apikey'},host,null,{model:'fixture',supported});
  assert.equal(pick(),undefined);
  entry.history.saved='priority';
  assert.equal(pick().tier,'priority');
  assert.equal(pick().owner,entry);
  assert.equal(pick('remote').tier,null);
  assert.equal(pick('local',false).tier,null);
  state.isLoading=true;
  assert.equal(await pick().pending,'priority');
  state.data.fast=false;
  assert.equal(await pick().pending,null);
  state.error=true;
  assert.equal(await pick().pending,null);
  state.data.fast=true;state.isLoading=false;mode.modelControlsEnabled=false;
  assert.equal(pick().tier,null);
});
const splitUltra=[
  'const modelQuery=({additionalAvailableModels:extra,authMethod:method,enabledReasoningEfforts:efforts,hostId:host,includeUltraReasoningEffort:include=!0,limit:limit,teamCatalog:team,conversationId:conversation},{get:get,queryClient:cache,scope:scope})=>{',
  'let{data:data}=get(cfg.key,host,{enabled:!1}),config=null==data?null:providers.read(data.config),override=null==conversation||null!=team||false?void 0:conversation.provider,',
  'custom=providers.custom(config,override),useConfig=custom&&null==override,daybreak=false;return{queryKey:[host],',
  'queryFn:()=>cache.sendRequest("model/list",{modelProvider:override,includeHidden:!0,limit:limit}),',
  'select:get(select,{additionalAvailableModels:extra,apiKeyDaybreakSupported:daybreak,authMethod:method,autoModesEnabled:!flags.disabled(config)&&!custom,',
  'enabledReasoningEfforts:efforts??Array.from(get(pref.efforts)),includeUltraReasoningEffort:include&&get(gates.key,"1186680773")})}};'
].join('');
const splitHost=[
  'function options(host,scope,client,auth){let raw=client.getQueryData([...cfg.prefix,host.hostId])?.response.config,extras=null,',
  'config=null==raw?raw:providers.read(raw),key=models.key(host.hostId,auth.authMethod);',
  'providers.custom(config)&&key.push(config?.model_provider??""),"string"==typeof config?.model_catalog_json&&key.push(config.model_catalog_json);',
  'let page="local"!==host.hostId||auth.isLoading?void 0:client.getQueryData(key);return{authMethod:"local"===host.hostId?auth.authMethod:null,ready:true,',
  'enabledReasoningEfforts:scope.get(pref.efforts),extra:extras,hostId:host.hostId,hasCloudEnvironment:host.hasCloudEnvironment,requestedHistoryMode:host.requestedHistoryMode,',
  'includeUltraReasoningEffort:gates.read(scope,"1186680773"),isAuthLoading:"local"!==host.hostId||auth.isLoading,isTabAvailable:()=>true,',
  'workspaceDependenciesEnabled:false,models:page?.nextCursor==null?page?.data:void 0,other:null}}'
].join('');
test('split Ultra uses the effective Hub provider, original enabled set and model support',()=>{
  const changed=adapter(splitUltra+splitHost),mode={modelControlsEnabled:true},config={model_provider:'ai-gateway'};
  assert.equal(changed.ultraModels,true);assert.equal(changed.ultraHost,true);
  let gate=false;
  const efforts=['high','ultra'],get=(key,options)=>{
    if(key==='config')return{data:{config}};
    if(key==='gate')return gate;
    if(key==='efforts')return efforts;
    assert.equal(key,'select');
    return available=>available.filter(e=>options.enabledReasoningEfforts.includes(e)&&(e!=='ultra'||options.includeUltraReasoningEffort));
  };
  const {modelQuery,options}=vm.runInNewContext(changed.source+';({modelQuery,options})',{
    globalThis:{__CODEXHUB_ENHANCED_MODE__:mode},cfg:{key:'config',prefix:['config']},pref:{efforts:'efforts'},select:'select',
    providers:{read:v=>v,custom:(c,o)=>(o??c?.model_provider)!=='openai'},flags:{disabled:()=>false},models:{key:()=>['models']},
    gates:{key:'gate',read:()=>gate}
  });
  const list=(args={},available=efforts)=>modelQuery({hostId:'local',...args},{get}).select(available);
  const host=hostId=>options({hostId},{get},{getQueryData:([key])=>key==='config'?{response:{config}}:{data:[]}},{}).includeUltraReasoningEffort;
  const high=['high'];
  assert.deepEqual(list(),efforts);assert.equal(host('local'),true);
  assert.deepEqual(list({hostId:'remote'}),high);assert.equal(host('remote'),false);
  assert.deepEqual(list({enabledReasoningEfforts:high}),high);
  assert.deepEqual(list({},high),high);
  assert.deepEqual(list({teamCatalog:{}}),high);
  assert.deepEqual(list({conversationId:{provider:'other'}}),high);
  for(const provider of ['openai','other',undefined]){
    config.model_provider=provider;
    assert.deepEqual(list(),high);assert.equal(host('local'),false);
    assert.deepEqual(list({conversationId:{provider:'ai-gateway'}}),efforts);
  }
  config.model_provider='ai-gateway';mode.modelControlsEnabled=false;
  assert.deepEqual(list(),high);assert.equal(host('local'),false);
  gate=true;
  assert.deepEqual(list({hostId:'remote'}),efforts);assert.equal(host('remote'),true);
  assert.deepEqual(list({includeUltraReasoningEffort:false}),high);
});
test('split webview skips duplicate, mixed and incorrectly bound components independently',()=>{
  for(const [source,older,key]of [[splitUi,nativeUi,'fastUi'],[splitRequest,nativeRequest,'fastRequest'],[splitRestore,splitRestore,'fastRestore'],[splitUltra,nativeUltra,'ultraModels'],[splitHost,nativeHost,'ultraHost']]){
    assert.equal(adapter(source+source)[key],false);
    assert.equal(adapter(source+older)[key],false);
    const changed=adapter(source);assert.equal(adapter(changed.source).source,changed.source);
    assert.equal(adapter(source,{persistentModelExperience:true,modelExperienceOnly:true}).source,source);
  }
  assert.equal(adapter(splitUi.replace('cached=accepts(method)','cached=other(method)')).fastUi,false);
  assert.equal(adapter(splitRestore.replace('hostId:host','hostId:other')).fastRestore,false);
  assert.equal(adapter(splitRequest.replace('convert(requirements)','convert(other)')).fastRequest,false);
  assert.equal(adapter(splitUltra.replace('modelProvider:override','modelProvider:other')).ultraModels,false);
  const partial=adapter(splitUltra+splitHost.replace('models:page','models:other'));
  assert.equal(partial.ultraHost,false);assert.equal(partial.ultraModels,true);
});
test('split renderer stays separate from a stale app archive and creates no repair package',()=>fixture(o=>{
  const resources=path.join(o.dir,'resources');fs.mkdirSync(resources);
  const file=path.join(resources,'app.asar'),view=path.join(resources,'webview.asar');
  const fallback=makeArchive({'webview/assets/async/101.abc.js':nativeUi});
  const independent=makeArchive({'webview/assets/async/102.abc.js':splitUi});
  fs.writeFileSync(file,fallback);fs.writeFileSync(view,independent);
  const result=run({...o,resources,kind:'desktop',action:'repair'});
  assert.equal(result.needsRepair,false);assert.equal(result.packagePlan,null);
  assert.match(result.message,/独立界面资源.*增强启动/);
  assert.deepEqual(fs.readFileSync(file),fallback);assert.deepEqual(fs.readFileSync(view),independent);
}));
test('standalone settings repair runs with only the runtime toolkit and restores the original config',()=>fixture(o=>{
  const toolkit=path.join(o.dir,'settings'),resources=path.join(o.dir,'resources');
  fs.mkdirSync(toolkit);fs.mkdirSync(resources);
  fs.writeFileSync(path.join(resources,'webview.asar'),'independent');
  fs.copyFileSync(path.join(__dirname,'../assets/codex-repair/hub-settings.cjs'),path.join(toolkit,'hub-repair.cjs'));
  const standalone=require(path.join(toolkit,'hub-repair.cjs'));
  const file=path.join(o.home,'config.toml'),previous='[desktop]\nenabled-reasoning-efforts=["high"]\n';
  fs.writeFileSync(file,previous);
  const opts={...o,resources,configCandidate:previous+'[features]\nfast_mode=true\n'};
  const check=standalone.run({...opts,action:'check'});
  assert.match(check.message,/独立界面资源.*增强启动/);
  assert.equal(fs.readFileSync(file,'utf8'),previous);
  for(const kind of ['desktop','discovery','proxy','surface','headers','screenshot','context']){
    assert.throws(()=>standalone.run({...opts,kind,action:'repair'}),/只提供配置和用户目录修复/);
  }
  assert.equal(fs.existsSync(o.backupRoot),false);
  const {backup,packagePlan}=standalone.run({...opts,action:'repair'});
  assert.equal(packagePlan,null);assert.equal(fs.readFileSync(file,'utf8'),opts.configCandidate);
  standalone.run({...o,backup,action:'restore'});
  assert.equal(fs.readFileSync(file,'utf8'),previous);
  assert.equal(fs.readFileSync(path.join(resources,'webview.asar'),'utf8'),'independent');
}));
test('persistent model adapter is local-host scoped and keeps optional UI adapters out of the package plan',async()=>{
  const power='function choose({harborEnabled:h,isElectron:e,isEverydayWorkMode:w}){return w||e&&h}',changed=adapter(nativeRequest+power,{persistentModelExperience:true,modelExperienceOnly:true});assert.equal(changed.fastRequest,true);assert.equal(changed.power,false);assert.ok(changed.source.includes(power));
  let calls=0;const context={authNs:{read:async()=>'apikey'},queryNs:{key:0,read:async()=>{calls++;return{};}},converter:{convert:()=>({fast:false})}},fn=vm.runInNewContext(changed.source+';request',context),scope={query:{setData(){}}};assert.deepEqual(await fn(scope,'local'),{fast:false});assert.equal(await fn(scope,'remote'),null);assert.equal(calls,1);
});
test('proxy inheritance accepts current quote styles and preserves only names present in the parent',()=>{
  const {patchSource}=require('../assets/codex-repair/patch-node-repl-proxy-env.cjs');
  for(const quote of ['"',"'",'`']){
    const source=`let marker=${quote}CODEX_WINDOWS_REGISTERED_CORE${quote};vars=[...new Set([...inherited,marker])];`,changed=patchSource(source);assert.equal(changed.status,'patched');assert.equal(patchSource(changed.source).status,'already-patched');
    const output=vm.runInNewContext(changed.source+';vars',{inherited:['CUSTOM'],process:{env:{HTTPS_PROXY:'fixture-only',no_proxy:'fixture-only'}}});assert.deepEqual(Array.from(output),['CUSTOM','CODEX_WINDOWS_REGISTERED_CORE','HTTPS_PROXY','no_proxy']);
    assert.throws(()=>patchSource(source+source),/exactly once/);assert.throws(()=>patchSource(source.replace('inherited,marker','inherited,other')),/exactly once/);
  }
});
test('trusted-path repair accepts current quotes and preserves inherited roots without replacing local roots',()=>fixture(o=>{
  const patcher=path.join(__dirname,'../assets/codex-repair/patches/nodeReplTrustedPaths.cjs');
  for(const quote of ['"',"'",'`']){
    const file=path.join(o.home,'trusted.js'),source=`const key=${quote}NODE_REPL_TRUSTED_CODE_PATHS${quote};const options={[key]:join([home,modules],platform)};`;fs.writeFileSync(file,source);
    const result=spawnSync(process.execPath,[patcher,file],{encoding:'utf8',windowsHide:true});assert.equal(result.status,0,result.stderr);const changed=fs.readFileSync(file,'utf8');
    const output=vm.runInNewContext(changed+';options.NODE_REPL_TRUSTED_CODE_PATHS',{home:'hub-home',modules:'module-root',platform:'win32',join:roots=>roots.filter(Boolean).join(';'),process:{env:{NODE_REPL_TRUSTED_CODE_PATHS:'explicit-root'}}});assert.equal(output,'hub-home;module-root;explicit-root');
    assert.equal(spawnSync(process.execPath,[patcher,file],{encoding:'utf8',windowsHide:true}).status,0);assert.equal(fs.readFileSync(file,'utf8'),changed);
  }
}));
test('Goal preserves cloud and side conversation restrictions',()=>{
  const source='let visible=gate(`3074100722`)&&read(cfg?.config,`goals`)===!0&&mode!==`cloud`&&!side,other=0;';const a=adapter(source);assert.equal(a.goal,true);
  const check=(mode,side,enabled)=>vm.runInNewContext(a.source+';visible',{globalThis:{__CODEXHUB_ENHANCED_MODE__:{modelControlsEnabled:enabled}},gate:()=>false,read:()=>false,cfg:{config:{}},mode,side});
  assert.equal(check('local',false,true),true);assert.equal(check('cloud',false,true),false);assert.equal(check('local',true,true),false);assert.equal(check('local',false,false),false);
});
test('plugin compatibility retains actual availability and loading conditions',()=>{
  const source='let {authMethod:a}=auth(),g=gate(`533078438`),b=blocked(a),d=e&&g&&b,v=availability({hostId:h}),u=e&&v&&!b,next=0;';const a=adapter(source);assert.equal(a.pluginUi,true);
  const check=(managed,available)=>vm.runInNewContext(a.source+';u',{globalThis:{__CODEXHUB_ENHANCED_MODE__:{modelControlsEnabled:managed}},auth:()=>({authMethod:'apiKey'}),gate:()=>true,blocked:()=>true,availability:()=>available,e:true,h:'local'});
  assert.equal(check(true,false),false);assert.equal(check(false,true),false);assert.equal(check(true,true),true);
});
test('Ultra fallback leaves the successful account path intact and persists local fallback',async()=>{
  const source='const k={showUltraInModelPickerSlider:"pref"};let readWitness=readLocal(k.showUltraInModelPickerSlider).catch(()=>!1);async function migration(s){await s.get(client).setUltraEffortEnabled(!0).catch(()=>{});await writeLocal(s,k.showUltraInModelPickerSlider,!1).catch(()=>{});return{queryKey:[`chatgpt-ultra-effort-migration`]}};async function mutate(s,v){let snap=s.query.snapshot(userQuery),prev=snap.getData();snap.setData(c=>c==null?c:{...c,ultraEffortEnabled:v});try{await s.get(client).setUltraEffortEnabled(v),await Promise.all([snap.invalidate(),s.query.snapshot(otherQuery).invalidate()])}catch(err){throw snap.setData(prev),err}};const query={queryFn:async()=>{let u=parse(await scope.get(client).userSettings());return{theme:"kept",lockdownModeEnabled:u.settings?.lockdown_mode_enabled===!0,ultraEffortEnabled:u.settings?.model_picker_persists_ultra_effort===!0}}};';
  const a=adapter(source);assert.equal(a.ultraPreference,true);let remoteWorks=true,local=false,writes=0;let cached={ultraEffortLocalFallback:true,ultraEffortEnabled:false};const snapshot={getData:()=>cached,setData:f=>{cached=typeof f==='function'?f(cached):f},invalidate:async()=>{}};const client={};const scope={get:()=>({userSettings:async()=>{if(!remoteWorks)throw Error('no account');return{settings:{lockdown_mode_enabled:true,model_picker_persists_ultra_effort:true}}},setUltraEffortEnabled:async()=>{writes++}}),query:{snapshot:()=>snapshot}};
  const context={globalThis:{__CODEXHUB_ENHANCED_MODE__:{modelControlsEnabled:true}},readLocal:async()=>local,writeLocal:async(s,key,value)=>{local=value},client,scope,userQuery:{},otherQuery:{},parse:x=>x};
  const api=vm.runInNewContext(a.source+';({query,mutate})',context);let result=await api.query.queryFn();assert.equal(result.lockdownModeEnabled,true);assert.equal(result.theme,'kept');remoteWorks=false;result=await api.query.queryFn();assert.equal(result.ultraEffortLocalFallback,true);await api.mutate(scope,true);assert.equal(local,true);assert.equal(writes,0);
});
test('unsupported service hashes stay unchanged',()=>{const h=require('../assets/codex-repair/patch-chrome-custom-provider-headers.cjs');const original=Buffer.from('unknown service');assert.equal(h.inspect(original,{allowUnsupported:true}).state,'unsupported');assert.throws(()=>h.inspect(original),/Unsupported/);});

test('retired plugin versions and newly created version directories restore together',()=>fixture(o=>{
  const old=path.join(o.home,'plugins/cache/openai-bundled/browser/local'),next=path.join(o.home,'plugins/cache/openai-bundled/browser/2.0.0');fs.mkdirSync(old,{recursive:true});fs.writeFileSync(path.join(old,'plugin.json'),'old');
  const p=new Plan(o);p.removeTree(old);p.file(path.join(next,'plugin.json'),Buffer.from('new'));const backup=p.commit();assert.equal(fs.existsSync(old),false);
  run({...o,action:'restore',backup});assert.equal(fs.readFileSync(path.join(old,'plugin.json'),'utf8'),'old');assert.equal(fs.existsSync(next),false);
}));
test('sequential edits keep the original backup and restore is resumable',()=>fixture(o=>{
  const file=path.join(o.home,'service.js');fs.writeFileSync(file,'original');const p=new Plan(o);p.file(file,Buffer.from('copied'));p.file(file,Buffer.from('patched'));const backup=p.commit();
  assert.equal(fs.readFileSync(file,'utf8'),'patched');run({...o,action:'restore',backup});run({...o,action:'restore',backup,verifyOnly:true});assert.equal(fs.readFileSync(file,'utf8'),'original');
}));
test('a corrupt backup fails before restoring other files',()=>fixture(o=>{
  const a=path.join(o.home,'a'),b=path.join(o.home,'b');fs.writeFileSync(a,'a');fs.writeFileSync(b,'b');const p=new Plan(o);p.file(a,Buffer.from('aa'));p.file(b,Buffer.from('bb'));const backup=p.commit();fs.writeFileSync(path.join(backup,'1.before'),'corrupt');assert.throws(()=>run({...o,action:'restore',backup}),/校验失败/);assert.equal(fs.readFileSync(a,'utf8'),'aa');
}));
test('official registration is isolated and only verified plugin output can be imported',()=>fixture(o=>{
  const cli=path.join(o.dir,'never-executed-cli');fs.writeFileSync(cli,'fixture');let isolated;let calls=0;
  const result=require('../assets/codex-repair/plugin-install.cjs').stage({cli,marketplace:o.dir},['browser'],map=>{
    const p=new Plan(o);p.copy(map.get('browser').source,path.join(o.home,'plugin'));return p.commit();
  },(command,args,options)=>{
    calls++;isolated=options.env.CODEX_HOME;assert.notEqual(isolated,o.home);if(args[1]==='add')assert.equal(fs.existsSync(path.join(isolated,'auth.json')),false);
    if(args[1]==='add') {const target=path.join(isolated,'plugins/cache/openai-bundled/browser/1.0.0');fs.mkdirSync(path.join(target,'.codex-plugin'),{recursive:true});fs.writeFileSync(path.join(target,'.codex-plugin/plugin.json'),'{"version":"1.0.0"}');fs.writeFileSync(path.join(isolated,'auth.json'),'never import');return{status:0,stdout:JSON.stringify({pluginId:'browser@openai-bundled',version:'1.0.0',installedPath:target})};}
    return{status:0,stdout:JSON.stringify({installed:[{pluginId:'browser@openai-bundled',installed:true}]})};
  });
  assert.equal(calls,2);assert.equal(fs.existsSync(isolated),false);assert.equal(fs.existsSync(path.join(o.home,'auth.json')),false);assert.equal(fs.existsSync(path.join(o.home,'plugin/.codex-plugin/plugin.json')),true);run({...o,action:'restore',backup:result});
}));
test('unrecognized registration output stops before the repair is committed',()=>fixture(o=>{
  const cli=path.join(o.dir,'never-executed-cli');fs.writeFileSync(cli,'fixture');let consumed=false;
  assert.throws(()=>require('../assets/codex-repair/plugin-install.cjs').stage({cli,marketplace:o.dir},['browser'],()=>{consumed=true},()=>({status:0,stdout:JSON.stringify({pluginId:'browser@openai-bundled',version:'1.0.0',installedPath:o.home})})),/未识别/);
  assert.equal(consumed,false);assert.equal(fs.existsSync(o.backupRoot),false);
}));
test('migrated plugin hooks and locale keep normal behavior outside Hub',()=>{
  const source='let {authMethod:a}=auth(),{data:d}=account(),workspace=derive(d),blocked=isBlocked(a),manage=route.kind===`manage`,flow=openPluginInstall;let i18n=layer?.get(`enable_i18n`,!1),locale_source="FIRST_AVAILABLE";';
  const changed=adapter(source);assert.equal(changed.pluginUi,true);assert.equal(changed.locale,true);
  for(const managed of [false,true]){let derived=0;const r=vm.runInNewContext(changed.source+';({blocked,i18n})',{globalThis:{__CODEXHUB_ENHANCED_MODE__:{modelControlsEnabled:managed}},auth:()=>({authMethod:'apiKey'}),account:()=>({data:{}}),derive:()=>{derived++},isBlocked:()=>true,route:{kind:'manage'},openPluginInstall(){},layer:{get:()=>false}});assert.equal(derived,1);assert.equal(r.blocked,!managed);assert.equal(r.i18n,managed);}
});
test('package plan preserves browser neighbors and links configuration backup',()=>fixture(o=>{
  const text='const enabled={inAppBrowserUse:f.inAppBrowserUse,mcpAppsBrowserUse:f.mcpAppsBrowserUse,inAppBrowserUseAllowed:f.inAppBrowserUseAllowed,browserPane:f.browserPane,externalBrowserUse:f.externalBrowserUse,externalBrowserUseAllowed:f.externalBrowserUseAllowed,findShortcuts:f.findShortcuts,computerUse:f.computerUse};';
  const entry={offset:'0',size:Buffer.byteLength(text)};const a={header:{files:{'.vite':{files:{build:{files:{'main.js':entry}}}}}},entries:[{name:'.vite/build/main.js',entry,bytes:Buffer.from(text)}]};const resources=path.join(o.dir,'resources');fs.mkdirSync(resources);const source=path.join(resources,'app.asar');fs.writeFileSync(source,archiveWrite(a));const original=fs.readFileSync(source);
  const checked=run({...o,resources,kind:'desktop',action:'check',configCandidate:'managed'});assert.equal(checked.needsRepair,true);assert.deepEqual(fs.readFileSync(source),original);assert.equal(fs.existsSync(o.backupRoot),false);
  const result=run({...o,resources,kind:'desktop',action:'repair',configCandidate:'managed'});assert.equal(typeof result.packagePlan.relatedBackup,'string');const next=archiveRead(result.packagePlan.prepared).entries[0].bytes.toString();assert.ok(next.includes('findShortcuts:f.findShortcuts,computerUse:f.computerUse'));assert.ok(next.includes('externalBrowserUseAllowed:!0'));assert.deepEqual(fs.readFileSync(source),original);
}));
test('deep repair plans native model chunks while model settings repair leaves the installed package unchanged',()=>fixture(o=>{
  const resources=path.join(o.dir,'resources');fs.mkdirSync(resources);const source=path.join(resources,'app.asar'),files={'webview/assets/async/101.abc.js':nativeUi,'webview/assets/async/102.abc.js':nativeRequest,'webview/assets/async/103.abc.js':nativeUltra,'webview/assets/async/104.abc.js':nativeHost,'webview/assets/async/105.abc.js':'const nativePower={label:"composer.modelPicker.power",name:"PowerSlider",selectedPowerSelection:null};','webview/assets/async/106.abc.js':'const unrelated="keep me";'};
  const original=makeArchive(files);fs.writeFileSync(source,original);
  const models=run({...o,resources,kind:'models',action:'check'});assert.equal(models.packagePlan,null);assert.equal(models.needsRepair,false);
  const checked=run({...o,resources,kind:'desktop',action:'check'});assert.equal(checked.needsRepair,true);assert.match(checked.message,/Fast 界面 1、请求 1、Ultra 查询 1、主机能力 1/);assert.match(checked.message,/已识别原生实现/);assert.deepEqual(fs.readFileSync(source),original);assert.equal(fs.existsSync(o.backupRoot),false);
  const repaired=run({...o,resources,kind:'desktop',action:'repair'}),entries=archiveRead(repaired.packagePlan.prepared).entries;assert.deepEqual(fs.readFileSync(source),original);
  assert.equal(entries[4].bytes.toString(),files['webview/assets/async/105.abc.js']);assert.equal(entries[5].bytes.toString(),files['webview/assets/async/106.abc.js']);assert.match(entries[1].bytes.toString(),/CODEXHUB_FAST_REQUEST_V2/);assert.ok(entries[1].bytes.toString().includes('true&&host==="local"'));
  const ready=path.join(o.dir,'ready');fs.mkdirSync(ready);fs.copyFileSync(repaired.packagePlan.prepared,path.join(ready,'app.asar'));assert.equal(run({...o,resources:ready,kind:'desktop',action:'check'}).needsRepair,false);
}));
