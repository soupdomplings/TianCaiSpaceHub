const test=require('node:test');
const assert=require('node:assert/strict');
const {randomBytes,createCipheriv}=require('node:crypto');
const config=require.resolve('../miniprogram/config');
require.cache[config]={exports:'https://example.invalid'};
const {rpc,pair}=require('../miniprogram/lib/api');
test('long-poll RPC refreshes expired WeChat login once; the same expiry never replays a submitted turn',async()=>{
 const key=randomBytes(32);
 let logins=0, calls=0, rejectFirst=true;
 global.wx={
   getStorageSync:()=>key.toString('base64url'),
   arrayBufferToBase64:ab=>Buffer.from(ab).toString('base64'),
   base64ToArrayBuffer:s=>Uint8Array.from(Buffer.from(s,'base64')).buffer,
   getRandomValues:({length,success})=>success({randomValues:Uint8Array.from(randomBytes(length)).buffer}),
   login:({success})=>success({code:'session'+(++logins)}),
   request:({url,data,success})=>{
     if(url.endsWith('/login'))return success({statusCode:200,data:{token:data.code}});
     calls++;
     if(rejectFirst){rejectFirst=false;return success({statusCode:401,data:{message:'微信登录已过期'}});}
     const nonce=randomBytes(12),gcm=createCipheriv('aes-256-gcm',key,nonce);
     gcm.setAAD(Buffer.from(['tc-hub-v1',data.bindingId,data.requestId,'res'].join('|')));
     const body=Buffer.concat([gcm.update(JSON.stringify({status:200,body:{events:[{id:3}]}})),gcm.final(),gcm.getAuthTag()]);
     success({statusCode:200,data:{...data,nonce:nonce.toString('base64url'),ciphertext:body.toString('base64url')}});
   }
 };
 assert.deepEqual(await rpc('pc','GET','/clients/demo/sessions/example/events?after=2'),{events:[{id:3}]});
 assert.equal(logins,2);assert.equal(calls,2);
 rejectFirst=true;
 await assert.rejects(()=>rpc('pc','POST','/clients/demo/sessions/example/turns',{text:'once'}),/过期/);
 assert.equal(logins,2);assert.equal(calls,3);
});

test('pasted mobile code redeems the QR invite without transmitting its key', async () => {
 const deviceId = randomBytes(32).toString('base64url');
 const inviteId = randomBytes(32).toString('base64url');
 const key = randomBytes(32).toString('base64url');
 const code = ['HUB-PHONE1', deviceId, inviteId, key].join('.');
 const qr = JSON.stringify({ v: 1, deviceId, inviteId, key });
 const requests = [];
 const stored = [];
 global.wx = {
   base64ToArrayBuffer: value => Uint8Array.from(Buffer.from(value, 'base64')).buffer,
   setStorageSync: (...args) => stored.push(args),
   login: ({ success }) => success({ code: 'fixture' }),
   request: ({ url, data, success }) => {
     if (url.endsWith('/login')) return success({ statusCode: 200, data: { token: 'fixture' } });
     assert.ok(url.endsWith('/pair'));
     requests.push(data);
     if (requests.length === 1)
       return success({ statusCode: 200, data: { bindingId: 'fixture-phone', state: 'pending' } });
     success({ statusCode: 410, data: { message: '配对码过期或已经使用' } });
   }
 };
 await assert.rejects(() => pair('desktop-connection-code', 'code'), /手机连接码无效/);
 await assert.rejects(() => pair(code.slice(0, -1), 'code'), /手机连接码无效/);
 assert.equal(requests.length, 0);
 const result = await pair('  ' + code + '\n', 'code');
 assert.equal(result.state, 'pending');
 await assert.rejects(() => pair(qr), /已经使用/);
 assert.deepEqual(requests, Array(2).fill({ deviceId, inviteId, name: '我的微信' }));
 assert.deepEqual(stored, [['hub.v1.key.fixture-phone', key, true]]);
});
