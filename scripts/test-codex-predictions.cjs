'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const {randomUUID} = require('node:crypto');
const asset = name => fs.readFileSync(__dirname+'/../assets/codex-repair/'+name+'.js','utf8');
function fixture() {
  const hooks = new Map(), timers = new Map(), shown = [];
  let count = 0, signals = 0;
  const document = {
    visibilityState: 'visible',
    addEventListener(k, f) { hooks.set(k, f); },
    removeEventListener(k, f) { if (hooks.get(k) === f) hooks.delete(k); },
  };
  const window = {__tiancaiDraftReady: () => signals++};
  const location = {protocol:'app:',origin:'app://-'};
  const install = vm.runInNewContext(asset('prediction-composer'), {
    document, window, top:window, location, crypto:{randomUUID}, AbortController,
    setTimeout(f,ms) { timers.set(++count,{f,ms}); return count; },
    clearTimeout(i) { timers.delete(i); },
  });
  const state = {};
  install(state,'batch');
  const api = state.predictions;
  const dom = {isConnected:true, getClientRects:()=>[{}],contains:el=>el===dom};
  const view = {editable:true,dom,state:{doc:{childCount:1,firstChild:{content:{size:0}}}}};
  const controller = {view};
  const calls = [];
  const meta = {modelProvider:'ai-gateway',latestTurnId:'turn',historyAttached:true};
  const turn = {};
  const manager = {getCachedConversationMetadata:async()=>meta,getTurnModelContext:async()=>turn};
  const client = {
    async sendRequest(...args) {
      calls.push(args);
      return {sourceTurnId:'turn',text:'{"suggestion":"给我一个例子。"}'};
    },
  };
  // The local client is a connection record. The metadata RPC methods live
  // on its borrowed manager, not on the record returned by the selector.
  const local = {hostId:'local', rpc:manager};
  const imports = {
    l00C:{u:local},
    Dgwo:{V:(scope,host)=>scope.get(imports.l00C.u,host)?.rpc},
    FZea:{n:client},
  };
  const scope = {value:{conversationId:'thread'},queryClient:{removeQueries(){}},get(key,host) {
    assert.equal(host,'local');
    return key;
  }};
  const observer = {mount(binding) {
    if (!binding?.query) return shown.push(binding);
    const options=binding.query({queryKey:['predictions',null,null,binding.sourceTurnId]});
    options.queryFn({signal:new AbortController().signal}).then(value=>{
      const selected=options.select(value);
      if (selected) shown.push(selected);
    });
  }};
  const attach = (thread='thread', on=true) =>
    api.attach(controller,thread,on,value=>observer.mount(value),scope,key=>imports[key]);
  const ready = (id='turn',hostId='local',allowed=true,threadId='thread') =>
    api.update(controller,id?{threadId,hostId,latestTurnId:id}:null,allowed);
  const event = (method, params, change={}) => api.observe({
    source:window,origin:location.origin,data:{hostId:'local',type:'mcp-notification',method,
      params:{threadId:'thread',...params}},...change,
  });
  const flush = async (limit=500) => {
    for (const [key,{f,ms}] of [...timers]) {
      if (ms <= limit && timers.delete(key)) await f();
    }
  };
  const plan = () => ({params:{threadId:'thread',expectedTurnId:'turn',prompt:'predict',
    responsesapiClientMetadata:{prediction_source_thread_id:'thread'}}});
  return {window,api,attach,ready,event,flush,shown,view,hooks,document,signals:()=>signals,
    meta,turn,client,scope,imports,calls,plan,local,manager,observer};
}

test('local connection exposes conversation and turn metadata through its RPC manager',async()=>{
  const f=fixture(), reads=[];
  f.manager.getCachedConversationMetadata=async id=>{
    reads.push(['metadata',id]);
    return f.meta;
  };
  f.manager.getTurnModelContext=async (id,turn)=>{
    reads.push(['turn',id,turn]);
    return f.turn;
  };
  f.attach(); f.ready(); await f.flush();
  assert.deepEqual(reads,[['metadata','thread'],['turn','thread','turn']]);
  assert.equal(f.api.status,'preparing');
  await f.api.sample(f.api.take().id,f.plan());
  assert.equal(f.calls.length,1);
  assert.equal(f.shown.at(-1).text,'给我一个例子。');
});

test('a late history attachment retries metadata once, not the model',async()=>{
  for (const state of ['arrives','missing','typed','newerTurn']) {
    const f=fixture();
    let reads=0;
    f.manager.getCachedConversationMetadata=async()=>{reads++;return f.meta;};
    f.meta.historyAttached=false;
    f.attach(); f.ready(); await f.flush();
    assert.equal(f.api.status,'historyPending');
    assert.equal(f.signals(),0);
    if(state!=='missing') f.meta.historyAttached=true;
    if(state==='typed') f.view.state.doc.firstChild.content.size=1;
    if(state==='newerTurn') f.ready(null);
    await f.flush(1000);
    await f.flush(1000);
    assert.equal(reads,state==='newerTurn'?1:2,state);
    // Before the page takes the target, a second wake-up can cover a lost
    // notification. Only a single take and model request are permitted.
    assert.equal(f.signals(),state==='arrives'?2:0,state);
    if (state==='arrives') {
      const id=f.api.take().id;
      assert.equal(f.api.take(),null);
      f.client.sendRequest=async()=>{ f.calls.push(id); throw new Error('rejected'); };
      await f.api.sample(id,f.plan());
      f.ready(); await f.flush(1000);
      assert.equal(f.signals(),2);
      assert.equal(f.calls.length,1);
    }
  }
});

test('the status report distinguishes connection, metadata, client and missing sample method',async()=>{
  for (const status of ['managerUnavailable','metadataUnavailable','turnUnavailable','clientUnavailable',
      'otherProvider','turnChanged','excluded','unsupported','failed']) {
    const f=fixture();
    const fail=async()=>{throw Object.assign(new Error('private-error'),{code:-32601});};
    if (status==='managerUnavailable') delete f.local.rpc;
    if (status==='metadataUnavailable') f.manager.getCachedConversationMetadata=fail;
    if (status==='turnUnavailable') f.manager.getTurnModelContext=fail;
    if (status==='clientUnavailable') delete f.imports.FZea;
    if (status==='otherProvider') f.meta.modelProvider='other';
    if (status==='turnChanged') f.meta.latestTurnId='old';
    if (status==='excluded') f.meta.sideConversation=true;
    if (status==='unsupported') f.client.sendRequest=fail;
    if (status==='failed') f.client.sendRequest=async()=>{ throw new Error('private-error'); };
    f.attach(); f.ready(); await f.flush(); await f.flush(1000);
    if (['unsupported','failed'].includes(status)) {
      await f.api.sample(f.api.take().id,f.plan());
    } else {
      assert.equal(f.signals(),0,status);
    }
    f.window.__CODEXHUB_ENHANCED_MODE__={predictions:f.api};
    const read=vm.runInNewContext(asset('renderer-status'),{window:f.window,document:f.document});
    assert.equal(read().runtimeEvidence.predictionStatus,status);
    assert.ok(!JSON.stringify(read()).includes('private-error'));
  }
});

test('native latest-turn target supports both live and catch-up sampling; only identifiers cross CDP',async()=>{
  for (const trigger of ['live','catch_up']) {
    const f = fixture();
    f.attach();
    if (trigger==='live') f.event('turn/started',{turn:{id:'turn'}});
    f.event('item/completed',{item:{type:'userMessage',content:[{type:'text',text:'private'}]}});
    f.ready();
    await f.flush();
    const draft = f.api.take();
    assert.deepEqual({...draft},{id:draft.id,threadId:'thread',turnId:'turn'});
    assert.equal(f.api.take(),null);
    await f.api.sample(draft.id,f.plan());
    await f.api.sample(draft.id,f.plan());
    f.ready(); await f.flush();
    assert.equal(f.signals(),1);
    assert.equal(f.calls.length,1);
    const [method,params,opts,signal]=f.calls[0];
    assert.equal(method,'thread/sample');
    assert.equal(params.responsesapiClientMetadata.prediction_trigger,trigger);
    assert.equal(params.model,undefined);
    assert.equal(opts.priority,'background');
    assert.equal(signal.aborted,false);
    assert.deepEqual({...f.shown.at(-1)}, {kind:'receiver-followup',text:'给我一个例子。',sourceTurnId:'turn'});
    assert.equal(f.view.state.doc.firstChild.content.size,0);
  }
});

test('no sampling for incompatible, disabled, hidden, busy or unassociated editors',async()=>{
  for (const fail of ['off','hidden','thread','target','typed','missing','ssh','question','ime',
      'history','ephemeral','side','provider','plan','subagent','rpc','unbound']) {
    const f=fixture();
    f.attach(fail==='thread'?'other':'thread',fail!=='off');
    if(fail==='hidden') f.document.visibilityState='hidden';
    if(fail==='typed') f.view.state.doc.firstChild.content.size=2;
    if(fail==='ime') f.view.composing=true;
    if(fail==='history') f.meta.historyAttached=false;
    if(fail==='ephemeral') f.meta.ephemeral=true;
    if(fail==='side') f.meta.sideConversation=true;
    if(fail==='provider') f.meta.modelProvider='other';
    if(fail==='plan') f.turn.mode='plan';
    if(fail==='subagent') f.turn.isSubagent=true;
    if(fail==='rpc') delete f.imports.FZea;
    if(fail==='unbound') delete f.window.__tiancaiDraftReady;
    f.ready(fail==='missing'?null:fail==='target'?'another':'turn',fail==='ssh'?'ssh':'local',fail!=='question');
    await f.flush();
    assert.equal(f.signals(),0,fail);
    assert.equal(f.api.take(),null);
  }
});

test('edits and IME keep the same preview, including results that arrive while typing',async()=>{
  for(const name of ['beforeinput','compositionstart','paste','drop']) {
    for(const late of [false,true]) {
      const f=fixture();
      f.attach(); f.ready(); await f.flush();
      const request=f.api.sample(f.api.take().id,f.plan());
      if (!late) await request;
      f.hooks.get(name)?.({target:f.view.dom});
      f.view.composing=name==='compositionstart';
      const content=f.view.state.doc.firstChild.content;
      content.size=f.view.composing?0:4;
      await request;
      const value=f.shown.at(-1);
      assert.equal(f.calls[0][3].aborted,false,name);
      assert.equal(f.api.owns(value),true,name);
      assert.equal(f.api.owns({...value}),false);
      assert.equal(content.size,f.view.composing?0:4);
      f.view.composing=false;
      content.size=0;
      f.ready(); await f.flush();
      assert.equal(f.shown.at(-1),value);
      assert.equal(f.signals(),1);
      f.ready('next');
      assert.equal(f.api.owns(value),false);
      assert.equal(f.shown.at(-1),null);
    }
  }
});

// For the query integration checks, put @tanstack/query-core v5 on NODE_PATH.
// No cache implementation in the fixture: use the actual observer lifecycle.
const core = (() => {
  try { return require('@tanstack/query-core'); }
  catch (e) { if (e.code!=='MODULE_NOT_FOUND') throw e; }
})();
const withCore={skip:!core && 'requires @tanstack/query-core v5'};
function queryFixture(t) {
  const f=fixture(), queries=f.scope.queryClient=new core.QueryClient();
  const group='predictions';
  queries.setQueryDefaults([group],{gcTime:600000});
  let leave, unsubscribe, result;
  const profile={account:null,user:null};
  f.observer.mount=binding=>{
    unsubscribe?.();
    result=null;
    if (!binding?.query) return;
    const target={threadId:binding.threadId,hostId:'local',latestTurnId:binding.sourceTurnId};
    const observer=new core.QueryObserver(queries,binding.query({
      queryKey:[group,profile.account,profile.user,target],
      gcTime:profile.account&&profile.user?600000:0, staleTime:Infinity, retry:false,
      queryFn:()=>assert.fail('official prediction service must not run for managed replies'),
    }));
    unsubscribe=observer.subscribe(state=>{result=state.data;});
    result=observer.getCurrentResult().data;
  };
  async function open(thread,turn='turn') {
    unsubscribe?.();
    leave?.();
    f.meta.latestTurnId=turn;
    leave=f.attach(thread);
    f.ready(turn,'local',true,thread);
    await f.flush();
  }
  async function generate(text) {
    const target=f.api.take();
    assert.ok(target,'expected a single cache miss');
    const plan=f.plan();
    Object.assign(plan.params,{threadId:target.threadId,expectedTurnId:target.turnId});
    f.client.sendRequest=async (...args)=>{
      f.calls.push(args);
      return {sourceTurnId:target.turnId,text:JSON.stringify({suggestion:text})};
    };
    await f.api.sample(target.id,plan);
    await new Promise(resolve=>setImmediate(resolve));
  }
  t.after(()=>{unsubscribe?.();leave?.();queries.clear();});
  return {...f,open,generate,queries,profile,preview:()=>result};
}

test('native observer restores A / B / A with identical turn ids, no account and no re-sampling',withCore,async t=>{
  const f=queryFixture(t);
  await f.open('A'); await f.generate('A 的建议');
  const a=f.preview();
  assert.equal(a.text,'A 的建议');
  await f.open('B'); assert.equal(f.preview(),undefined);
  await f.generate('B 的建议');
  f.view.state.doc.firstChild.content.size=2;
  await f.open('A');
  assert.equal(f.preview(),a);
  assert.equal(f.api.owns(a),true);
  assert.equal(f.view.state.doc.firstChild.content.size,2);
  f.view.state.doc.firstChild.content.size=0;
  await f.open('B');
  assert.equal(f.preview().text,'B 的建议');
  assert.equal(f.api.owns(a),false);
  assert.equal(f.api.take(),null);
  assert.equal(f.signals(),2);
  assert.equal(f.calls.length,2);
  assert.equal(f.queries.getQueryCache().getAll().every(q=>q.gcTime===600000),true);
});

test('a background turn invalidates only its own thread, while settings clear only Hub entries',withCore,async t=>{
  const f=queryFixture(t);
  const official=['predictions','account','user',{hostId:'local',threadId:'A',latestTurnId:'turn'}];
  f.queries.setQueryData(official,{text:'official'});
  await f.open('A'); await f.generate('a');
  await f.open('B'); await f.generate('b');
  f.event('turn/started',{threadId:'A',turn:{id:'next'}});
  assert.equal(f.preview().text,'b');
  assert.equal(f.queries.getQueryCache().getAll().length,2);
  await f.open('A','next');
  assert.equal(f.preview(),undefined);
  await f.generate('a2');
  await f.open('B');
  assert.equal(f.preview().text,'b');
  f.api.reset('changed');
  assert.equal(f.preview(),null);
  assert.deepEqual(f.queries.getQueryCache().getAll().map(q=>q.state.data.text),['official']);
});

test('account and user are both part of the native key; disabling clears previous suggestions',withCore,async t=>{
  const f=queryFixture(t);
  for(const [account,user] of [['a','u'],['a','v'],['b','v']]) {
    Object.assign(f.profile,{account,user});
    await f.open('A'); await f.generate(account+user);
    assert.equal(f.preview().text,account+user);
  }
  f.attach('A',false);
  assert.equal(f.queries.getQueryCache().getAll().length,0);
  await f.open('A');
  assert.equal(f.preview(),undefined);
});

test('query observer restarts idle collection on departure; active previews do not expire',withCore,async t=>{
  t.mock.timers.enable({apis:['setTimeout']});
  const f=queryFixture(t);
  await f.open('A'); await f.generate('A');
  t.mock.timers.tick(900000);
  await f.open('B'); await f.generate('B');
  t.mock.timers.tick(599999);
  await f.open('A');
  assert.equal(f.preview().text,'A');
  t.mock.timers.tick(600001);
  assert.equal(f.preview().text,'A');
  await f.open('B');
  assert.equal(f.preview(),undefined);
  await f.generate('new');
  assert.equal(f.preview().text,'new');
  assert.equal(f.calls.length,3);
});

test('query unsubscribe cancels the pending request; a late result never replaces B',withCore,async t=>{
  const f=queryFixture(t);
  await f.open('A');
  let complete,signal;
  f.client.sendRequest=(_method,_params,_opts,s)=>{
    signal=s;
    return new Promise(resolve=>{complete=resolve;});
  };
  const late=f.api.sample(f.api.take().id,{params:{threadId:'A',expectedTurnId:'turn',responsesapiClientMetadata:{}}});
  await f.open('B'); await f.generate('B');
  assert.equal(signal.aborted,true);
  complete({sourceTurnId:'turn',text:'{"suggestion":"late A"}'});
  await late;
  assert.equal(f.preview().text,'B');
  await f.open('A');
  assert.equal(f.preview(),undefined);
});

test('a skipped prediction is a cached result; a draft blocking a first request is not',withCore,async t=>{
  const f=queryFixture(t);
  f.view.state.doc.firstChild.content.size=3;
  await f.open('A');
  assert.equal(f.api.take(),null);
  f.view.state.doc.firstChild.content.size=0;
  await f.open('B'); await f.generate(null);
  await f.open('A'); await f.generate('a');
  await f.open('B');
  assert.equal(f.preview(),null);
  assert.equal(f.api.status,'skipped');
  assert.equal(f.api.take(),null);
  f.event('account/updated');
  assert.equal(f.queries.getQueryCache().getAll().length,0);
});

test('turn changes, lost visibility, logout and expiry discard late native samples',async()=>{
  for(const stop of ['thread','disconnected','account',
      'hidden','newTurn','busy','off','changed','timeout','dispose']) {
    const f=fixture();
    let resolve, signal;
    f.client.sendRequest=(method,params,options,s)=>{
      signal=s;
      return new Promise(r=>{resolve=r;});
    };
    f.attach(); f.ready(); await f.flush();
    const request=f.api.sample(f.api.take().id,f.plan());
    if(stop==='thread') f.attach('elsewhere');
    if(stop==='disconnected') f.event('',{},{data:{type:'codex-app-server-connection-changed',hostId:'local'}});
    if(stop==='account') f.event('account/updated');
    if(stop==='newTurn') f.event('turn/started',{turn:{id:'next'}});
    if(stop==='busy') f.ready(null);
    if(stop==='hidden') {f.document.visibilityState='hidden';f.hooks.get('visibilitychange')();}
    if(stop==='off'||stop==='changed') f.api.reset(stop);
    if(stop==='timeout') await f.flush(35000);
    if(stop==='dispose') f.api.dispose();
    assert.equal(signal.aborted,true,stop);
    resolve({sourceTurnId:'turn',text:'{"suggestion":"late"}'});
    await request;
    assert.equal(f.shown.filter(Boolean).length,0,stop);
    f.ready('next'); f.meta.latestTurnId='next'; await f.flush();
    if(stop==='off'||stop==='dispose') assert.equal(f.signals(),1);
    if(stop==='changed') assert.equal(f.signals(),2);
  }
});

test('drops wrong source turns, tool calls, malformed results and long or multiline drafts',async()=>{
  for(const [sourceTurnId,text] of [['old','{"suggestion":"stale"}'],['turn',null],['turn','bad'],
      ...[null,'','a\nb','x'.repeat(161),true].map(suggestion=>['turn',JSON.stringify({suggestion})])]) {
    const f=fixture();
    f.client.sendRequest=async()=>({sourceTurnId,text});
    f.attach(); f.ready(); await f.flush();
    await f.api.sample(f.api.take().id,f.plan());
    assert.equal(f.shown.filter(Boolean).length,0);
  }
});

test('stale plan, invalid route or superseded target cannot start a sample',async()=>{
  for(const stop of ['wrong','unavailable','superseded']) {
    const f=fixture();
    f.attach(); f.ready(); await f.flush();
    const p=f.api.take(), plan=f.plan();
    if(stop==='wrong') plan.params.expectedTurnId='older';
    if(stop==='superseded') f.ready('next');
    await f.api.sample(p.id,stop==='unavailable'?{status:stop}:plan);
    assert.equal(f.calls.length,0);
  }
});

const adapt = vm.runInNewContext(asset('renderer-adapter'));
// Synthetic plugin using the desktop widget, transaction and submission shapes.
// The user-visible string and the decision to show it belong to the plugin.
const pluginFixture = `
const plugins={zHfl(env,out,unused){
  const prefs={J:"accepted",t:"analytics",u:"submitted"};
  const widget={widget:(doc,enabled)=>enabled&&env.gate&&!env.accepted?"composer.prediction.pressTabToAccept":null};
  const holder={doc:{},prediction:env.value};
  out.render=()=>env.hiddenForComposition||env.text?null:{
    suggestion:holder.prediction.text,
    hint:widget.widget(holder.doc,!("kind"in holder.prediction))};
  out.accept=()=>{
    const tr={setMeta(){env.retired=true}},editor={dispatch(){env.text=holder.prediction.text}};
    let p=holder.prediction,scope,a;
    return receiver(p)&&tr.setMeta(key,null),editor.dispatch(tr),scope=env,"kind"in(a=p)||(scope.set(prefs.J,!0),scope.set(prefs.t,{interaction:"accepted"})),true
  };
  out.submit=id=>{null!=holder&&"kind"in holder.prediction||(null!=id&&env.set(prefs.u,id),env.retired=true)};
  const key={};
  function receiver(p){return "kind"in p&&"receiver-followup"===p.kind}
}};plugins.zHfl(env,out);
`;

test('native hint uses the device setting, keeps service analytics separate and retires on submit',async()=>{
  const options={predictions:true}, result=adapt(pluginFixture,options);
  assert.ok(result.predictionHint);
  for (const source of [pluginFixture.repeat(2),pluginFixture.replace('prefs.J','prefs.other'),
      pluginFixture.replace('env.set(prefs.u','env.set(prefs.x'),result.source]) {
    assert.equal(adapt(source,options).source,source);
  }
  assert.equal(adapt(pluginFixture).source,pluginFixture);
  assert.equal(adapt(pluginFixture,{...options,persistentModelExperience:true}).source,pluginFixture);
  const f=fixture();
  f.attach(); f.ready(); await f.flush();
  await f.api.sample(f.api.take().id,f.plan());
  function plugin(value) {
    const out={},env={value,gate:true,set(key,v){this[key]=v;}};
    vm.runInNewContext(result.source,{env,out,__CODEXHUB_ENHANCED_MODE__:{predictions:f.api}});
    return {out,env};
  }
  const value=f.shown.at(-1);
  const {out,env}=plugin(value);
  assert.equal(out.render().hint,'composer.prediction.pressTabToAccept');
  env.gate=false;
  assert.equal(out.render().hint,null);
  env.gate=true;
  env.hiddenForComposition=true;
  assert.equal(out.render(),null);
  env.hiddenForComposition=false;
  env.text='我';
  assert.equal(out.render(),null);
  env.text='';
  assert.equal(out.render().suggestion,value.text);
  out.accept();
  assert.equal(env.text,value.text);
  assert.equal(env.accepted,true);
  assert.equal(env.analytics,undefined);
  assert.equal(env.retired,undefined);
  env.text='';
  assert.equal(out.render().hint,null);
  out.submit('turn');
  assert.equal(env.submitted,'turn');
  assert.equal(env.retired,true);

  const other=plugin({...value});
  assert.equal(other.out.render().hint,null);
  other.out.accept();
  assert.equal(other.env.retired,true);
  assert.equal(other.env.accepted,undefined);
  other.out.submit('other');
  assert.equal(other.env.submitted,undefined);
  const native=plugin({text:'native'});
  native.out.accept();
  assert.equal(native.env.analytics.interaction,'accepted');
  assert.equal(native.env.accepted,true);
});

const settingFixture = `
const entry={section:"general-settings",id:"general-show-predictions"};
function available(mode,get){
  if(!get("search"===mode?scope.P:scope.J,"4290031608"))return null;let{data:ok,isError:err}=get(remote);return!0!==ok||err?null:entry}
function check(){return client.cumberbatch.isEnabledByRemoteConfig()}
`;
test('settings row is local to the enabled runtime; unknown or duplicated layouts are untouched',()=>{
  const options={predictions:true};
  assert.equal(adapt(settingFixture).source,settingFixture);
  assert.equal(adapt(settingFixture,{...options,persistentModelExperience:true}).source,settingFixture);
  const duplicate=settingFixture.repeat(2);
  assert.equal(adapt(duplicate,options).source,duplicate);
  const result=adapt(settingFixture,options);
  assert.equal(result.predictionSetting,true);
  assert.equal(adapt(result.source,options).source,result.source);
  const context={scope:{P:1,J:2}};
  vm.runInNewContext(result.source,context);
  assert.equal(context.available('panel',()=>false),null);
  context.__CODEXHUB_ENHANCED_MODE__={predictions:{}};
  for(const mode of ['panel','search'])
    assert.equal(context.available(mode,()=>assert.fail('remote queried')).id,'general-show-predictions');
});

// Minimal synthetic module: the component selected by the adapter is executed
// against fake hooks, never against a real client or native prediction service.
const editorFixture = `
const modules={editor(e,t,n){n.d(t,{P:()=>P,Q:()=>B});var a=n("Kkz8"),s=n("fo2r"),c=n("PsLZ"),g=n("Sd8U"),o=n("Pyol"),k=n("Kqqw"),u=n("SPnB");n("other");var M=n("misc"),A=n("dlg1");function P(e){let t,n=1,o=s.y(A.S);return o?(0,a.jsx)(N,e):"native"}
function N(e){let x={cacheTarget:s.y(A.b)},v=s.y(A.a),y=s.g(g.P),options={queryKey:k.p(s.y(u.chatGptAuthenticatedAccountId$),s.y(u.o),x.cacheTarget),queryFn:()=>client.readCachedUserMessagePrediction(v)||client.requestUserMessagePrediction(v)};let{data:p}=o.I(options,y.queryClient);return B({...e,prediction:p})}
function B(e){return e.canShowPrediction?e.prediction:null}
function shape(){n("RxZZ");n("B4HU");(0,c.useLayoutEffect)();return {canShowPrediction:true}}
}};modules.editor(null,exports,load);`;
test('adapter uses the local editor and device preference, without taking over remote or unknown editors',async()=>{
  const options={predictions:true};
  const altered=editorFixture.replace('n("PsLZ")','n("unknown")');
  assert.equal(adapt(altered,options).source,altered);
  for(const source of [editorFixture.repeat(2),editorFixture.replace('k.p(','k.newKey('),
      editorFixture.replace('o.I(','o.newObserver(')]) {
    assert.equal(adapt(source,options).source,source);
  }
  assert.equal(adapt(editorFixture).source,editorFixture);
  const result=adapt(editorFixture,options);
  assert.equal(result.predictionComposer,true);
  assert.equal(adapt(result.source,options).source,result.source);
  const f=fixture(), state={}, effects=[];
  let stored=null, allow=true, optionsSeen, answer;
  const target={threadId:'thread',hostId:'local',latestTurnId:'turn'};
  const imports={
    ...f.imports, Kkz8:{jsx:(fn,props)=>fn(props)},
    fo2r:{g:()=>f.scope,y:t=>t},
    PsLZ:{useState:()=>[stored,v=>{stored=v}],useLayoutEffect:cb=>effects.push(cb)},
    Sd8U:{P:{}},dlg1:{a:target,b:target},RxZZ:{i:key=>key==='preference'&&allow},
    SPnB:{chatGptAuthenticatedAccountId$:'account',o:'user'},
    Kqqw:{p:(account,user,target)=>['predictions',account,user,target]},
    Pyol:{I:(opts,service)=>{
      assert.equal(service,f.scope.queryClient);
      optionsSeen=opts;
      return {data:opts.select(answer)};
    }},
    B4HU:{W:()=>({enabled:'preference'})},
  };
  const load=key=>imports[key];
  load.d=(out,defs)=>Object.assign(out,defs);
  const context={exports:{},load,__CODEXHUB_ENHANCED_MODE__:state};
  vm.runInNewContext(result.source,context);
  const preview=context.exports.P();
  const props={controller:{view:f.view},hostId:'local',canShowPrediction:true};
  assert.equal(preview(props),'native');
  state.predictions=f.api;
  assert.equal(preview({...props,hostId:'ssh'}),'native');
  assert.equal(preview(props),null);
  effects.splice(0).forEach(cb=>cb());
  await f.flush();
  assert.equal(preview(props),null);
  assert.deepEqual([...optionsSeen.queryKey],['predictions','hub:batch','thread','account','user',target]);
  const resultPromise=optionsSeen.queryFn({signal:new AbortController().signal});
  await f.api.sample(f.api.take().id,f.plan());
  answer=await resultPromise;
  const suggestion=preview(props);
  assert.equal(suggestion.text,'给我一个例子。');
  // A transient native display veto (e.g. a pending attachment) only changes
  // the update effect. The editor and its turn are still mounted.
  assert.equal(preview({...props,canShowPrediction:false}),null);
  effects.pop()();
  assert.equal(preview(props),suggestion);
  effects.pop()();
  await f.flush();
  assert.equal(f.signals(),1);
  assert.equal(preview({...props,isQuestionPreview:true}),null);
  assert.equal(preview({...props,mode:'plan'}),null);
  target.latestTurnId='other';
  assert.equal(preview(props),null);
  target.latestTurnId='turn';
  allow=false;
  assert.equal(preview(props),null);
  effects.slice(-2).forEach(cb=>cb());
  assert.equal(f.api.status,'muted');
  allow=true;
  f.meta.modelProvider='openai';
  target.latestTurnId=f.meta.latestTurnId='official';
  preview(props);
  effects.slice(-2).forEach(cb=>cb());
  await f.flush();
  assert.equal(preview(props),'native');
  assert.equal(f.signals(),1);
});
