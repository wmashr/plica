const version='plica-pdf-3';
const shell=['./','./index.html','./style.css','./icons.js','./app.js','./speech.js','./vendor/TinyASR-LICENSE.txt','./manifest.webmanifest','./icon.png','./plica.png','./sample.pdf','./vendor/pdf.js','./vendor/worker.js','./vendor/write.js'];
self.addEventListener('install',e=>e.waitUntil(caches.open(version).then(c=>c.addAll(shell)).then(()=>self.skipWaiting())));
self.addEventListener('activate',e=>e.waitUntil((async()=>{for(const key of await caches.keys())if(key.startsWith('plica-pdf-')&&key!==version)await caches.delete(key);await self.clients.claim()})()));
self.addEventListener('fetch',e=>{
 const url=e.request.url;if(!url.startsWith(self.registration.scope)||e.request.method!=='GET')return;
 e.respondWith((async()=>{const c=await caches.open(version);const old=await c.match(e.request);if(old)return old;const resp=await fetch(e.request);if(resp.ok&&url.startsWith(self.registration.scope+'vendor/'))await c.put(e.request,resp.clone());return resp})())
});


