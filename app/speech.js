// TinyASR from dkaraush/tinyasr, Apache-2.0. See vendor/TinyASR-LICENSE.txt.
const root='https://raw.githubusercontent.com/dkaraush/tinyasr/82df8aaa266baacd80f54f80459028dd24e55b31/models/';
const packs={en:'en-ru-uk',si:'gu-bn-pa-si-or-as'};
async function asset(url){
 const cache=await caches.open('plica-speech-v1');
 let r=await cache.match(url);
 if(!r){
  r=await fetch(url,{credentials:'omit'});
  if(!r.ok)throw Error('Download failed. Please retry online.');
  await cache.put(url,r.clone());
 }
 return r;
}
async function unpack(file){
 const r=await asset(root+file);
 return new Uint8Array(await new Response(r.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
}
let api,model,lang;
function put(bytes){
 const ptr=api.tinyasr_alloc(bytes.length);
 new Uint8Array(api.memory.buffer,ptr,bytes.length).set(bytes);
 return ptr;
}
function read(ptr){
 const b=new Uint8Array(api.memory.buffer);
 return new TextDecoder().decode(b.subarray(ptr,b.indexOf(0,ptr)));
}
async function load(code){
 lang=code;
 const wasm=await (await asset('./vendor/tinyasr.wasm')).arrayBuffer();
 api=(await WebAssembly.instantiate(wasm,{env:{now:()=>performance.now()/1000}})).instance.exports;
 const data=await unpack(packs[code]+'.tzf.gz'),vad=await unpack('silero_vad.onnx.gz');
 const a=put(data),b=put(vad),err=api.tinyasr_alloc(512);
 model=api.tinyasr_load(a,data.length,b,vad.length,err,512);
 if(!model)throw Error(read(err)||'Unable to load language pack.');
 for(const [p,n] of [[a,data.length],[b,vad.length],[err,512]])api.tinyasr_dealloc(p,n);
 postMessage({ready:true});
}
function transcribe(samples){
 const err=api.tinyasr_alloc(512),name=put(new TextEncoder().encode(lang+'\0'));
 const f=api.tinyasr_file_new(model,name,1,err,512);
 if(!f)throw Error(read(err));
 const words=[];
 function collect(){
  for(let p;(p=api.tinyasr_file_next(f));)for(const word of JSON.parse(read(p)))words.push(word.text);
 }
 for(let i=0;i<samples.length;i+=80000){
  const batch=samples.subarray(i,i+80000),p=put(new Uint8Array(batch.buffer,batch.byteOffset,batch.byteLength));
  api.tinyasr_file_push(f,p,batch.length);collect();api.tinyasr_dealloc(p,batch.byteLength);
 }
 api.tinyasr_file_finish(f);collect();api.tinyasr_file_free(f);
 api.tinyasr_dealloc(name,lang.length+1);api.tinyasr_dealloc(err,512);
 postMessage({text:words.join(' ')});
}
onmessage=async({data})=>{
 try{if(data.lang)await load(data.lang);else transcribe(data.audio)}
 catch(e){postMessage({error:e.message})}
};
