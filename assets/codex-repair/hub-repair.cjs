/* Hub repair planner. Bundled with Hub; never loads a skill from the user's home.
 * Check only builds a plan in memory/private temporary storage. Every write is
 * journalled with before/after hashes; restore refuses subsequent user changes.
 */
'use strict';
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const crypto = require('node:crypto');
const {spawnSync} = require('node:child_process');
const headerPatch = require('./patch-chrome-custom-provider-headers.cjs');
const settings = require('./hub-settings.cjs');
const {hash,read,json,bytes,exists,ensure,state,same,Plan,runtime,marketplace,plugins,serviceFiles,axValid}=settings;
function browserHeaders(o,p) {
  const rt=runtime(o,p);let n=0;
  for(const {target,reference} of serviceFiles(o,rt)) {
    const b=read(target),ref=read(reference);if(!ref) {p.skip('当前安装包不包含相应浏览器服务，已跳过');continue;}
    const source=headerPatch.inspect(ref,{allowUnsupported:true});const current=headerPatch.inspect(b,{allowUnsupported:true});
    if(source.state==='unsupported'||current.state==='unsupported'){p.skip('浏览器服务完整哈希未匹配到受支持的兼容方案，保留原文件');continue;}
    ensure(source.profile===current.profile,'浏览器服务与当前安装包不是同一来源');p.file(target,Buffer.from(current.patched));n++;
  }
  p.lines.push(`已核对 ${n} 份支持的浏览器服务。只兼容第三方厂商的精确缺 token 错误；真实认证、请求头、网络策略及其他错误仍按原逻辑处理。`);
}
function patchTemp(script,original,args=[]) {
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'hub-script-'));const f=path.join(dir,'asset.mjs');
  try{fs.writeFileSync(f,original);const r=spawnSync(process.execPath,[path.join(__dirname,script),f,...args],{encoding:'utf8',timeout:20000,windowsHide:true});
    if(r.status!==0)return null;const next=fs.readFileSync(f);if(next.equals(original))return original;
    const syntax=spawnSync(process.execPath,['--check',f],{encoding:'utf8',timeout:20000,windowsHide:true});ensure(syntax.status===0,'候选脚本语法校验失败，未替换原文件');return next;
  }finally{fs.rmSync(dir,{recursive:true,force:true});}
}
function context(o,p){
  if(process.platform!=='win32'){p.lines.push('Windows 跨调用 helper 补丁不适用于 macOS，未修改文件。');return;}
  const rt=runtime(o,p),rel=path.join('node_modules','@oai','sky','dist','project','cua','sky_js','src','targets','windows','internal','helper_transport.js');let count=0;
  for(const bin of rt.bins){const f=path.join(bin,rel),b=read(f);if(!b)continue;const h=hash(b);
    if(h==='3600ac240cd6cb7029f1e489df990cae22d72177350b8084412df1f3fa5bb60a'){count++;continue;}
    if(h!=='6423ba834f18139d55cdac2290c91cd9b24b568332b07cddd2a7eda043702b7c'){p.skip('当前 helper 不匹配已知跨调用错误，未应用旧补丁');continue;}
    let s=b.toString('utf8');const replace=(a,b)=>{ensure(s.split(a).length===2,'helper 锚点不唯一');s=s.replace(a,b);};
    replace('import{spawnSync as n,spawn as s}from"node:child_process";','import{AsyncLocalStorage as ComputerUseAsyncLocalStorage}from"node:async_hooks";/* computer_use_node_repl_request_context_patch */import{spawnSync as n,spawn as s}from"node:child_process";');
    replace('e(this,E,"f").set(a,{child:i,codexTurnMetadata:r,createElicitation:l,method:n,params:s,resolve:t,reject:o,timeout:u,turnScope:d}),i.stdin.write','e(this,E,"f").set(a,{child:i,codexTurnMetadata:r,createElicitation:l,method:n,params:s,resolve:t,reject:o,runInRequestContext:ComputerUseAsyncLocalStorage.snapshot(),timeout:u,turnScope:d}),i.stdin.write');
    replace('if(null!=s)return void e(this,f,"m",T).call(this,n,s);','if(null!=s)return void n.runInRequestContext((()=>e(this,f,"m",T).call(this,n,s)));');
    ensure(hash(Buffer.from(s))==='3600ac240cd6cb7029f1e489df990cae22d72177350b8084412df1f3fa5bb60a','helper 输出完整哈希不匹配');p.file(f,Buffer.from(s));count++;
  }p.lines.push(`已核对 ${count} 份已知跨调用 helper。修复保留审批，完成后需要新建工具会话。`);
}
// Minimal ASAR reader/writer preserves links, executable bits, unpacked files,
// every untouched byte and per-entry integrity. No npm/network dependency.
function archiveRead(file) {
  const raw=fs.readFileSync(file);ensure(raw.length>16&&raw.readUInt32LE(0)===4,'ASAR 头未识别');
  const size=raw.readUInt32LE(4),len=raw.readUInt32LE(12);ensure(len<64*1024*1024&&size+8<=raw.length&&len+16<=size+8,'ASAR 长度异常');
  const header=JSON.parse(raw.subarray(16,16+len).toString('utf8')),entries=[];
  function walk(files,prefix){for(const [name,e] of Object.entries(files)){ensure(!['.','..'].includes(name)&&!/[\\/]/.test(name),'ASAR 路径异常');const key=prefix+name;if(e.files)walk(e.files,key+'/');else if(!e.unpacked&&!e.link){const offset=Number(e.offset),length=e.size;ensure(Number.isSafeInteger(offset)&&offset>=0&&Number.isSafeInteger(length)&&length>=0&&size+8+offset+length<=raw.length,'ASAR 条目越界');entries.push({name:key,entry:e,bytes:raw.subarray(size+8+offset,size+8+offset+length)});}}}walk(header.files,'');
  return {header,entries,raw};
}
function archiveWrite(a){let offset=0;const data=[];for(const x of a.entries){x.entry.offset=String(offset);x.entry.size=x.bytes.length;offset+=x.bytes.length;data.push(x.bytes);if(x.entry.integrity){ensure(x.entry.integrity.algorithm==='SHA256','ASAR 完整性算法未识别');const blockSize=x.entry.integrity.blockSize;ensure(Number.isInteger(blockSize)&&blockSize>0,'ASAR 块大小异常');const blocks=[];for(let p=0;p<x.bytes.length;p+=blockSize)blocks.push(hash(x.bytes.subarray(p,p+blockSize)));x.entry.integrity={algorithm:'SHA256',hash:hash(x.bytes),blockSize,blocks};}}
  const h=Buffer.from(JSON.stringify(a.header)),padded=(4+h.length+3)&~3,head=Buffer.alloc(8+4+padded);head.writeUInt32LE(4,0);head.writeUInt32LE(4+padded,4);head.writeUInt32LE(padded,8);head.writeUInt32LE(h.length,12);h.copy(head,16);return Buffer.concat([head,...data]);}
function archivePlan(o,p) {
  const file=path.join(o.resources,'app.asar'),a=archiveRead(file);let count=0;
  // Only app.asar has a supported persistent install/restore plan. When the
  // renderer is separate, do not patch stale fallback assets in app.asar.
  const split=o.kind==='desktop'&&fs.statSync(path.join(o.resources,'webview.asar'),{throwIfNoEntry:false})?.isFile();
  const candidates=a.entries.filter(x=>x.name.endsWith('.js')&&(x.name.startsWith('.vite/build/')||(!split&&x.name.startsWith('webview/assets/'))));
  const jobs=o.kind==='proxy'?['proxy']:o.kind==='surface'?['surface']:o.kind==='discovery'?['discovery']:split?['browser','trusted']:['models','power','ultra','locale','goal','plugin','browser','trusted'];
  if(split)p.lines.push('此版本使用独立界面资源。请完全退出客户端，再从 Hub「增强启动」以适配 Fast 和 Ultra。深度修复仅检查主程序，不改写独立界面。');
  const modelAdapter=jobs.includes('models')?require('node:vm').runInNewContext(fs.readFileSync(path.join(__dirname,'renderer-adapter.js'),'utf8')):null;
  const modelCounts={fastUi:0,fastRequest:0,ultraModels:0,ultraHost:0};
  for(const job of jobs){let matched=0;
    for(const e of candidates){let text=e.bytes.toString('utf8'),next=null;
      if(job==='models'&&e.name.startsWith('webview/assets/')&&(text.includes('serviceTierAccess:')||text.includes('priority:')||text.includes('includeUltraReasoningEffort:'))){
        const adapted=modelAdapter(text,{persistentModelExperience:true,modelExperienceOnly:true});
        for(const key of Object.keys(modelCounts))if(adapted[key])modelCounts[key]++;
        if(adapted.source!==text)next=Buffer.from(adapted.source);
      }
      if(job==='proxy'&&text.includes('NODE_REPL_NODE_MODULE_DIRS')&&text.includes('CODEX_WINDOWS_REGISTERED_CORE'))next=Buffer.from(require('./patch-node-repl-proxy-env.cjs').patchSource(text).source);
      if(job==='surface'&&e.name.startsWith('.vite/build/')&&text.includes('CUA_REPL_ENABLED_SURFACES'))next=patchTemp('patches/computerUseSurface.cjs',e.bytes);
      if(job==='trusted'&&text.includes('NODE_REPL_TRUSTED_CODE_PATHS')&&e.name.startsWith('.vite/build/'))next=patchTemp('patches/nodeReplTrustedPaths.cjs',e.bytes);
      if(job==='power'&&text.includes('harborEnabled:')&&text.includes('isEverydayWorkMode:'))next=patchTemp('patches/powerSlider.cjs',e.bytes);
      if(job==='ultra'&&text.includes('chatgpt-ultra-effort-migration')&&text.includes('showUltraInModelPickerSlider'))next=patchTemp('patches/ultraSlider.cjs',e.bytes);
      if(job==='locale'&&text.includes('enable_i18n')&&text.includes('locale_source'))next=patchTemp('patches/locale.cjs',e.bytes);
      if(job==='goal'&&text.includes('3074100722')){
        const re=/([\w$]+)=([\w$]+)\(`3074100722`\)&&([\w$]+)\(([\w$]+)\?\.config,`goals`\)===!0&&([\w$]+)!==`cloud`(&&![\w$]+)?(?=,)/g;
        if([...text.matchAll(re)].length===1)next=Buffer.from(text.replace(re,(_,result,gate,config,c,mode,side='')=>`${result}=${mode}!==\`cloud\`${side}/*CODEXHUB_GOAL_V1*/`));
      }
      if(job==='plugin'&&text.includes('openPluginInstall')&&text.includes('authMethod:')){
        const re=/\{authMethod:([\w$]+)\}=([\w$]+)\(\),((?:\{data:[\w$]+\}=[\w$]+\(\),)?)([\w$]+)=([\w$]+)\(\1\),/g;
        if([...text.matchAll(re)].length===1)next=Buffer.from(text.replace(re,(_,auth,hook,middle,blocked)=>`{authMethod:${auth}}=${hook}(),${middle}${blocked}=!1/*CODEXHUB_PLUGIN_UI_V1*/,`));
        if(!next){const migrated=/\{authMethod:([\w$]+)\}=([\w$]+)\(\),([^;]{0,2500}?)([\w$]+)=([\w$]+)\(\1\),([\w$]+=[\w$]+\.kind===`manage`,)/g;
          if([...text.matchAll(migrated)].length===1)next=Buffer.from(text.replace(migrated,(_,auth,hook,middle,blocked,unused,tail)=>`{authMethod:${auth}}=${hook}(),${middle}${blocked}=!1/*CODEXHUB_PLUGIN_UI_V1*/,${tail}`));}
      }
      if(job==='plugin'&&text.includes('533078438')){
        const re=/\{authMethod:([\w$]+)\}=([\w$]+)\(\),([\w$]+)=([\w$]+)\(`533078438`\),([\w$]+)=([\w$]+)\(\1\),([\w$]+)=e&&\3&&\5,([\w$]+)=([\w$]+)\(\{hostId:([\w$]+)\}\),([\w$]+)=e&&\8&&!\5,/g;
        if([...text.matchAll(re)].length===1)next=Buffer.from(text.replace(re,(_,auth,hook,flag,gate,blocked,isBlocked,disabled,available,availability,host,enabled)=>`{authMethod:${auth}}=${hook}(),${flag}=${gate}(\`533078438\`),${blocked}=!1,${disabled}=e&&${flag}&&${blocked},${available}=${availability}({hostId:${host}}),${enabled}=e&&${available}&&!${blocked},/*CODEXHUB_PLUGIN_SIDEBAR_V1*/`));
      }
      if(job==='browser'){
        // Only complete independent sender/receiver objects; leave unknown hooks intact.
        const re=/inAppBrowserUse:([\w$]+)\.inAppBrowserUse,(mcpAppsBrowserUse:[^,}]+,)?inAppBrowserUseAllowed:\1\.inAppBrowserUseAllowed,((?:[\w$]+:[^,}]+,){0,10}?)browserPane:\1\.browserPane,((?:[\w$]+:[^,}]+,){0,8}?)externalBrowserUse:\1\.externalBrowserUse,externalBrowserUseAllowed:\1\.externalBrowserUseAllowed,((?:[\w$]+:[^,}]+,){0,6}?)computerUse:/g;
        let browserNext=text;
        if([...text.matchAll(re)].length===1)browserNext=text.replace(re,(_,v,m='',between,other,tail)=>`inAppBrowserUse:!0,${m}inAppBrowserUseAllowed:!0,${between}browserPane:!0,${other}externalBrowserUse:!0,externalBrowserUseAllowed:!0,${tail}computerUse:`);
        const receiver=/([\w$]+)=([\w$]+)===`win32`&&([\w$]+)\.CODEX_ELECTRON_ENABLE_WINDOWS_COMPUTER_USE===`1`\?\{\.\.\.([\w$]+),computerUse:!0,computerUseNodeRepl:!0\}:\4/g;
        if([...browserNext.matchAll(receiver)].length===1)browserNext=browserNext.replace(receiver,(_,result,platform,env,base)=>`${result}=${platform}===\`win32\`?{...${base},browserPane:!0,inAppBrowserUse:!0,inAppBrowserUseAllowed:!0,externalBrowserUse:!0,externalBrowserUseAllowed:!0,...${env}.CODEX_ELECTRON_ENABLE_WINDOWS_COMPUTER_USE===\`1\`?{computerUse:!0,computerUseNodeRepl:!0}:{}}:${base}`);
        if(browserNext!==text)next=Buffer.from(browserNext);
      }
      if(job==='discovery'&&e.name.startsWith('.vite/build/')&&text.includes('.imageGuidedAssets,')){
        const id='[A-Za-z_$][\\w$]*';const re=new RegExp(`(\\.\\.\\.${id}\\.${id}\\.imageGuidedAssets,autoInstallOptOutKey:[^,]+,isAvailable:)\\(\\{features:(${id})\\}\\)=>\\2\\.imageGuidedAssets(?=})`,'g');
        if([...text.matchAll(re)].length===1)next=Buffer.from(text.replace(re,'$1()=>!0/*CODEXHUB_IMAGE_GUIDED_DISCOVERY_V1*/,installWhenMissing:!1'));
      }
      if(next){matched++;if(!next.equals(e.bytes)){e.original??=e.bytes;e.bytes=next;count++;}}
    }
    if(job==='models'&&matched)p.lines.push(`新版模型控制：Fast 界面 ${modelCounts.fastUi}、请求 ${modelCounts.fastRequest}、Ultra 查询 ${modelCounts.ultraModels}、主机能力 ${modelCounts.ultraHost}；保留 requirements、模型能力及非本地主机行为。`);
    else if(job==='power'&&!matched&&candidates.some(e=>{const s=e.bytes.toString('utf8');return s.includes('composer.modelPicker.power')&&s.includes('PowerSlider')&&s.includes('selectedPowerSelection');}))p.lines.push('Power 拖动条：已识别原生实现，保留原有模型组合与可用性条件。');
    else if(matched)p.lines.push(`${({power:'Power 拖动条',ultra:'Ultra 偏好',locale:'语言设置',goal:'Goal 入口',plugin:'插件安装入口',browser:'浏览器主程序',trusted:'运行时可信路径',proxy:'子进程代理继承',surface:'Windows Any App',discovery:'Image-guided Assets 可发现性'})[job]}：匹配到 ${matched} 个支持的组件`);
    else p.skip(`${({models:'新版模型控制',power:'Power',ultra:'Ultra',locale:'语言',goal:'Goal',plugin:'插件入口',browser:'浏览器',trusted:'可信路径',proxy:'代理继承',surface:'Any App',discovery:'Image-guided Assets'})[job]}：当前布局未匹配、已开放或不适用，保留原代码`);
  }
    if(count){
    const syntaxDir=fs.mkdtempSync(path.join(os.tmpdir(),'hub-package-syntax-'));try{for(const e of candidates.filter(e=>e.original)){const f=path.join(syntaxDir,'candidate.'+(e.name.startsWith('.vite/build/')?'cjs':'mjs'));fs.writeFileSync(f,e.bytes);const checked=spawnSync(process.execPath,['--check',f],{encoding:'utf8',timeout:20000,windowsHide:true});ensure(checked.status===0,'候选客户端脚本语法校验失败，保留原程序');}}finally{fs.rmSync(syntaxDir,{recursive:true,force:true});}
    const next=archiveWrite(a);const verified=archiveReadBytes(next);ensure(verified.entries.length===a.entries.length,'候选 ASAR 校验失败');
    p.package={source:file,before:hash(a.raw),after:hash(next),bytes:next};p.lines.push('需要修复客户端安装文件；会准备独立备份后更新，Hub 保持运行。');
  }
}
function archiveReadBytes(b){const d=fs.mkdtempSync(path.join(os.tmpdir(),'hub-asar-check-'));try{const f=path.join(d,'app.asar');fs.writeFileSync(f,b);return archiveRead(f);}finally{fs.rmSync(d,{recursive:true,force:true});}}
function surface(o,p){if(process.platform!=='win32'){p.lines.push('Windows Any App 兼容补丁不适用于 macOS；请在系统设置中检查辅助功能与屏幕录制权限。');return;}
  plugins(o,p,['computer-use','unified-computer-use']);runtime(o,p,true);
  const source=marketplace(o);const desc=path.join(source,'plugins','unified-computer-use','.codex-plugin','plugin.json');
  if(!exists(desc)||!exists(path.join(source,'plugins','unified-computer-use','scripts','launch.mjs'))){archivePlan(o,p);return;}
  const version=json(desc).version,roots=[path.join(o.home,'marketplaces','openai-bundled-local','plugins','unified-computer-use'),path.join(o.home,'.tmp','bundled-marketplaces','openai-bundled','plugins','unified-computer-use'),path.join(o.home,'plugins','cache','openai-bundled','unified-computer-use',version)];
  const profiles=json(path.join(__dirname,'surface-profiles.json'));
  for(const root of roots)for(const profile of profiles){const f=path.join(root,...profile.RelativePath.split('\\')),b=p.get(f);if(!b)continue;
    const h=hash(b);if(h===profile.PatchedSha256.toLowerCase())continue;
    if(h!==profile.OriginalSha256.toLowerCase()){p.skip('旧版 Any App 文件完整哈希不匹配，已跳过');continue;}
    const original=b.toString();const newline=original.includes('\r\n')&&!/(?<!\r)\n/.test(original)?'\r\n':'\n';
    const replacement=profile.Replacement.replace(/\r\n/g,'\n').replace(/[\r\n]+$/,'').replace(/\n/g,newline);
    let next;if(profile.UseRegex){const re=/const surfaces = new Set\(\s*\(process\.env\.CUA_REPL_ENABLED_SURFACES \?\? "browser,computer"\)\.split\(","\)\.map\(\(surface\) => surface\.trim\(\)\)\.filter\(Boolean\)\s*\);/g;ensure([...original.matchAll(re)].length===1,'旧版 Any App 锚点不唯一');next=original.replace(re,replacement);}
    else{const anchor=profile.Anchor.replace(/\r\n/g,'\n').replace(/[\r\n]+$/,'').replace(/\n/g,newline);ensure(original.split(anchor).length===2,'旧版 Any App 说明锚点不唯一');next=original.replace(anchor,replacement);}
    ensure(hash(Buffer.from(next))===profile.PatchedSha256.toLowerCase(),'旧版 Any App 候选文件完整哈希不匹配，未替换');p.file(f,Buffer.from(next));
  }p.lines.push('已检查旧版 Any App 启动入口和运行时使用说明；保留审批及其他插件状态。');
}
function screenshot(o,p){
  if(process.platform!=='win32'||!(o.windowsBuild>=10240&&o.windowsBuild<22000)) {p.lines.push('本专项仅用于 Windows 10 的已知截图错误，当前系统不适用。');return;}
  if(!/SetIsBorderRequired|0x80004002|FrameArrived timed out/i.test(o.evidence??'')){p.lines.push('尚无已知截图错误的证据。可将截图失败提示粘贴到“错误提示”，再检查；未修改 helper。');return;}
  const profiles=json(path.join(__dirname,'win10-profiles.json')),rt=runtime(o,p);let count=0;
  for(const bin of rt.bins){const f=path.join(bin,'node_modules','@oai','sky','bin','windows','codex-computer-use.exe'),b=read(f);if(!b)continue;
    const h=hash(b),profile=profiles.find(x=>[x.OriginalSha256,x.PatchedSha256].some(v=>v.toLowerCase()===h));
    if(!profile){p.skip('截图 helper 完整哈希未匹配，未替换未知二进制');continue;}
    ensure(json(path.join(bin,'node_modules','@oai','sky','package.json')).version===profile.SkyVersion,'截图 helper 和运行时版本不一致');
    if(h===profile.PatchedSha256.toLowerCase()){count++;continue;}
    const next=Buffer.from(b);
    for(const r of profile.Regions){const original=Buffer.from(r.OriginalHex,'hex'),after=Buffer.from(r.PatchedHex,'hex');ensure(original.length===after.length&&r.Offset>=0&&r.Offset+original.length<=b.length&&b.subarray(r.Offset,r.Offset+original.length).equals(original),'截图 helper 字节区域不匹配');after.copy(next,r.Offset);}
    ensure(hash(next)===profile.PatchedSha256.toLowerCase(),'截图 helper 候选完整哈希未通过');p.file(f,next);count++;
  }p.lines.push(`已核对 ${count} 份受支持的 Windows 10 截图 helper。这里只修复已知截图兼容问题，保留审批和系统权限。`);
}
function run(o) {
  if(o.action==='restore'||['models','mcp','plugins','browser','ax'].includes(o.kind))return settings.run(o);
  ensure(['check','repair'].includes(o.action),'未知修复操作');
  const p=new Plan(o);
  if(typeof o.configCandidate==='string')p.file(path.join(o.home,'config.toml'),Buffer.from(o.configCandidate));
  switch(o.kind){
    case 'headers':browserHeaders(o,p);break;
    case 'context':context(o,p);break;
    case 'surface':surface(o,p);break;
    case 'screenshot':screenshot(o,p);break;
    case 'discovery':case 'desktop':archivePlan(o,p);break;
    case 'proxy':if(o.proxyEvidence===true)archivePlan(o,p);else p.lines.push('尚无“客户端已有代理、子进程丢失代理”的证据，本项没有修改客户端。');break;
    default:throw Error('此修复类别未识别');
  }
  const changed=p.ops.size,packageChanged=Boolean(p.package);let backup=null,packagePlan=null;
  if(o.action==='repair'){
    backup=p.commit();
    if(p.package){const dir=path.join(o.backupRoot,`${Date.now()}-${crypto.randomUUID()}-package`);fs.mkdirSync(dir,{recursive:true,mode:0o700});const prepared=path.join(dir,'prepared.asar');fs.writeFileSync(prepared,p.package.bytes,{flag:'wx',mode:0o600});packagePlan={source:p.package.source,sourceSha256:p.package.before,prepared,preparedSha256:p.package.after,backup:dir,relatedBackup:backup,home:o.home,resources:o.resources,kind:o.kind};fs.writeFileSync(path.join(dir,'package-plan.json'),bytes(packagePlan),{flag:'wx',mode:0o600});backup=dir;}
  }
  const summary=o.action==='check'?`检查完成：发现 ${changed} 个文件或连接需要处理${packageChanged?'，另有客户端安装文件需要修复':''}。检查没有更改用户文件。`:
    changed||packageChanged?'所选修复已准备或应用，请查看下方结果。':'本项没有需要应用的已识别修复，未修改文件。';
  return {message:[summary,...p.lines].join('\n\n'),backup,applied:o.action==='repair'&&(changed>0||packageChanged),canRestore:Boolean(backup),registry:p.registry,packagePlan,needsRepair:changed>0||packageChanged||p.registrationRequired===true,skipped:p.skipped};
}
module.exports={run,Plan,state,same,hash,archiveRead,archiveWrite,axValid};
if(require.main===module){try{console.log(JSON.stringify(run(JSON.parse(fs.readFileSync(0,'utf8').replace(/^\uFEFF/,'')))));}catch(e){console.log(JSON.stringify({error:e.message}));process.exitCode=1;}}
