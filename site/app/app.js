import * as pdfjs from './vendor/pdf.js';
pdfjs.GlobalWorkerOptions.workerSrc=new URL('./vendor/worker.js',location.href).href;
const {PDFDocument,degrees,rgb}=PDFLib;
const $=id=>document.getElementById(id), select=s=>document.querySelector(s);
for(const b of document.querySelectorAll('[data-icon]')){b.insertAdjacentHTML('afterbegin',icons[b.dataset.icon]);if(b.title)b.setAttribute('aria-label',b.title)}
const canvas=$('canvas'),layer=$('layer'),ctx=layer.getContext('2d'),viewer=$('viewer'),modal=select('dialog'),sidebar=select('aside');
let pdf,history=[],pos=0,number=1,title,mode='Read',zoom=1,saved,renderTask,epoch=0,timer,busy=false,stroke,down,ready=false,pageInfo,installEvent;
function toast(msg){$('toast').textContent=msg;$('toast').hidden=false;clearTimeout(timer);timer=setTimeout(()=>$('toast').hidden=true,3800)}
function locked(){return busy||!!stroke}
async function run(fn){
 if(busy)return;
 busy=true;$('busy').hidden=false;
 try{await fn()}catch(e){console.error(e);toast(e.message?.includes('encrypted')?'This protected file is read-only.':e.message||'Unable to process the PDF.')}
 finally{busy=false;$('busy').hidden=true}
}
const click=(id,fn)=>$(id).onclick=fn;
function node(tag,text,cl){let e=document.createElement(tag);e.textContent=text;if(cl)e.className=cl;return e}
function btn(text,fn,k){let b=node('button',text);if(k)b.insertAdjacentHTML('afterbegin',icons[k]);b.onclick=fn;return b}
function dialog(name,...items){$('heading').textContent=name;$('content').replaceChildren(...items);if(!modal.open)modal.showModal()}
click('dismiss',()=>modal.close());
function menu(title,items){dialog(title,...items.map(([icon,name,fn])=>btn(name,()=>{modal.close();fn()},icon)))}
function ask(title,hint,value,fn,pass=false){
 let el=node('input','');el.placeholder=hint;el.value=value;el.type=pass?'password':'text';el.setAttribute('aria-label',title);
 let ok=btn('Continue',()=>{if(!el.value.trim())return;modal.close();fn(el.value)});ok.className='primary';
 el.onkeydown=e=>{if(e.key==='Enter'){e.preventDefault();e.stopPropagation();ok.click()}};dialog(title,el,ok);el.focus();el.select();
}
function choose(accept,multiple,fn){let input=$('files');input.value='';input.accept=accept;input.multiple=multiple;input.onchange=()=>{if(input.files.length)fn([...input.files])};input.click()}
function download(blob,name){const a=node('a','');a.href=URL.createObjectURL(blob);a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(a.href),60000)}
const base=()=>title.replace(/\.pdf$/i,'');
function output(){return new Blob([history[pos]],{type:'application/pdf'})}
function dirty(){return pdf&&(marks.length>0||history[pos]!==saved)}
function sync(){
 $('undo').disabled=pos===0&&!marks.length;$('redo').disabled=!future.length&&(marks.length>0||pos+1===history.length);$('num').value=number;$('total').textContent='/ '+pdf.numPages;
 $('prev').disabled=number<=1;$('next').disabled=number>=pdf.numPages;
 $('filename').textContent=(dirty()?'• ':'')+title;$('fit').textContent=Math.round(zoom*100)+'%';
}
const tasks=new WeakMap();async function parse(bytes){
 let job=pdfjs.getDocument({data:bytes.slice(),cMapUrl:'./vendor/cmaps/',cMapPacked:true,standardFontDataUrl:'./vendor/standard_fonts/',wasmUrl:'./vendor/wasm/',iccUrl:'./vendor/iccs/',isEvalSupported:false});
 job.onPassword=(provide,reason)=>{const s=window.prompt(reason===2?'Incorrect password. Try again.':'Password for this PDF');if(s===null)provide(Error('Opening cancelled'));else provide(s)};
 const result=await job.promise;tasks.set(result,job);return result
}
async function show(doc,n){
 const old=pdf,keep=old&&n===number,scrollX=viewer.scrollLeft,scrollY=viewer.scrollTop,priorMode=mode,priorInk=$('color').value;pdf=doc;number=Math.min(Math.max(n,1),pdf.numPages);if(!keep)zoom=1;
 $('editor').hidden=false;$('home').hidden=true;document.body.classList.add('reading');sidebar.hidden=true;setMode('Read');
 await render(!keep);if(keep){viewer.scrollTop=scrollY;viewer.scrollLeft=scrollX;setMode(priorMode);$('color').value=priorInk}if(old)await tasks.get(old).destroy()
}
async function open(bytes,name,created=false){
 let doc=await parse(bytes);title=name;history=[bytes];pos=0;saved=created?null:bytes;
 let n=1;try{n=Number(localStorage.getItem('plica:'+doc.fingerprints[0]))||1}catch{}
 await show(doc,n)
}
async function render(reset=false){
 if(!pdf)return;
 const id=++epoch;ready=false;if(renderTask)renderTask.cancel();
 sync();
 try{
  const page=await pdf.getPage(number);if(id!==epoch)return;
  const raw=page.getViewport({scale:1});
  const width=Math.max(100,Math.min(viewer.clientWidth-24,940))*zoom;
  const dpr=Math.min(devicePixelRatio||1,2,Math.sqrt(10000000/(width*width*raw.height/raw.width)));
  const vp=page.getViewport({scale:width*dpr/raw.width});
  canvas.width=layer.width=Math.ceil(vp.width);canvas.height=layer.height=Math.ceil(vp.height);
  canvas.style.width=width+'px';canvas.style.height=(width*raw.height/raw.width)+'px';
  if(reset){viewer.scrollTop=0;viewer.scrollLeft=0}
  renderTask=page.render({canvasContext:canvas.getContext('2d'),viewport:vp});await renderTask.promise;
  if(id!==epoch)return;pageInfo=page;ready=true;repaint();
  try{localStorage.setItem('plica:'+pdf.fingerprints[0],String(number))}catch{}
  for(let b of $('entries').children)b.classList.toggle('active',+b.dataset.page===number);
 }catch(e){if(e.name!=='RenderingCancelledException'&&id===epoch)toast('Could not draw page '+number)}
}
function goto(n){if(locked()||!pdf)return;if(marks.length){flushInk().then(ok=>{if(ok)goto(n)});return}future=[];number=Math.min(pdf.numPages,Math.max(1,parseInt(n)||1));render(true)}
function scale(z){if(locked())return;zoom=Math.max(.4,Math.min(4,z));render()}
let resizeTimer;
new ResizeObserver(()=>{clearTimeout(resizeTimer);resizeTimer=setTimeout(()=>{if(pdf&&!locked())render()},100)}).observe(viewer);
async function commit(bytes,target){
 const doc=await parse(bytes);history.splice(pos+1);history.push(bytes);pos++;
 while(pos>1&&(history.length>14||history.reduce((n,b)=>n+b.byteLength,0)>100000000)){history.shift();pos--}
 await show(doc,target)
}
function edit(fn,target=number){
 run(async()=>{const doc=await PDFDocument.load(history[pos]);await fn(doc,doc.getPage(number-1));await commit(await doc.save(),target)})
}
function step(n){if(pos+n<0||pos+n>=history.length)return;run(async()=>{const doc=await parse(history[pos+n]);pos+=n;await show(doc,number)})}
async function append(doc,files){
 for(let f of files){let source=await PDFDocument.load(await f.arrayBuffer());let pages=await doc.copyPages(source,source.getPageIndices());for(let p of pages)doc.addPage(p)}
}
function openFiles(files){run(async()=>{if(files.length===1)await open(new Uint8Array(await files[0].arrayBuffer()),files[0].name);else{let doc=await PDFDocument.create();await append(doc,files);await open(await doc.save(),'Merged.pdf',true)}})}
click('open',()=>choose('application/pdf,.pdf',false,openFiles));
click('demo',()=>run(async()=>open(new Uint8Array(await (await fetch('sample.pdf')).arrayBuffer()),'Vectors.pdf')));
click('blank',()=>run(async()=>{let d=await PDFDocument.create();d.addPage([595,842]);await open(await d.save(),'Untitled.pdf',true)}));
click('combine',()=>choose('application/pdf,.pdf',true,openFiles));
click('photos',()=>choose('image/png,image/jpeg',true,files=>run(async()=>{
 const d=await PDFDocument.create();
 for(let f of files){const img=f.type==='image/png'?await d.embedPng(await f.arrayBuffer()):await d.embedJpg(await f.arrayBuffer());const {width,height}=img.scaleToFit(1190,1684);d.addPage([width,height]).drawImage(img,{x:0,y:0,width,height})}
 await open(await d.save(),'Photos.pdf',true)
})));
document.ondragover=e=>{e.preventDefault();if(!pdf)$('drop').classList.add('over')};
document.ondragleave=()=>$('drop').classList.remove('over');
document.ondrop=e=>{e.preventDefault();$('drop').classList.remove('over');if(pdf){toast('Close this document or use Tools to merge files.');return}const files=[...e.dataTransfer.files];if(files.length)openFiles(files)};
click('undo',()=>inkStep(-1));click('redo',()=>inkStep(1));
click('prev',()=>goto(number-1));click('next',()=>goto(number+1));
$('num').onchange=e=>goto(e.target.value);$('num').onkeydown=e=>{if(e.key==='Enter')e.target.blur()};
click('in',()=>scale(zoom+.2));click('out',()=>scale(zoom-.2));click('fit',()=>scale(1));
click('save',()=>{download(output(),base()+' - copy.pdf');saved=history[pos];sync()});
click('close',()=>{
 if(dirty()&&!confirm('Leave without saving a copy?'))return;
 epoch++;renderTask?.cancel();tasks.get(pdf).destroy();pdf=null;history=[];saved=null;pageInfo=null;canvas.width=layer.width=1;
 $('editor').hidden=true;$('home').hidden=false;document.body.classList.remove('reading','focus');$('entries').replaceChildren()
});
function print(){const url=URL.createObjectURL(output());const w=window.open(url,'_blank');if(!w)toast('Allow a new tab to print the PDF.');else w.addEventListener('load',()=>w.print());setTimeout(()=>URL.revokeObjectURL(url),120000)}
click('print',print);
click('rotate',()=>edit((d,p)=>p.setRotation(degrees((p.getRotation().angle+90)%360))));
function panel(t,entries){
 $('panelTitle').textContent=t;$('entries').replaceChildren();
 for(const [n,text] of entries){const b=btn(text,()=>{if(innerWidth<881)sidebar.hidden=true;goto(n)});b.dataset.page=n;if(n===number)b.classList.add('active');$('entries').append(b)}
 sidebar.hidden=false;sidebar.scrollTop=0
}
click('pages',()=>{if(!sidebar.hidden){sidebar.hidden=true;return}panel('Pages',Array.from({length:pdf.numPages},(_,i)=>[i+1,'Page '+(i+1)]));$('entries').children[number-1]?.scrollIntoView({block:'nearest'})});
click('hide',()=>sidebar.hidden=true);
async function pageText(i){return (await (await pdf.getPage(i)).getTextContent()).items.map(x=>x.str||'').join(' ')}
click('search',()=>ask('Find in PDF','Enter a word or phrase','',s=>run(async()=>{
 let hits=[];for(let i=1;i<=pdf.numPages;i++){let text=await pageText(i);let ix=text.toLowerCase().indexOf(s.toLowerCase());if(ix>=0)hits.push([i,i+'  ·  '+text.slice(Math.max(0,ix-20),ix+55)])}
 if(hits.length)panel(hits.length+' matching pages',hits);else toast('No matches in selectable text')
})));
click('focus',()=>{document.body.classList.toggle('focus');$('focus').innerHTML=icons[document.body.classList.contains('focus')?'minimize':'expand']});
function setMode(m){
 mode=m;layer.classList.toggle('read',m==='Read');
 for(let b of document.querySelectorAll('[data-mode]'))b.classList.toggle('active',b.dataset.mode===m);
 if(m==='Highlight')$('color').value='#ffce00';else if(m==='Sign'||m==='Text')$('color').value='#14294d';else if(m==='Draw')$('color').value='#174deb'
}
for(let b of document.querySelectorAll('[data-mode]'))b.onclick=()=>setMode(b.dataset.mode);
function point(e){const r=layer.getBoundingClientRect();return [(e.clientX-r.left)*layer.width/r.width,(e.clientY-r.top)*layer.height/r.height]}
function addOverlay(){
 const source=layer.toDataURL('image/png');
 edit((d,p)=>embedLayer(d,p,source))
}
async function embedLayer(d,p,source){let image=await d.embedPng(source);let {x,y,width:w,height:h}=p.getCropBox();
 let angle=(p.getRotation().angle%360+360)%360;let [dx,dy]=({0:[0,0],90:[w,0],180:[w,h],270:[0,h]})[angle];
 p.drawImage(image,{x:x+dx,y:y+dy,width:angle%180?h:w,height:angle%180?w:h,rotate:degrees(angle)})
}
let marks=[],future=[],active;
function drawMark(m,tail=false){
 const w=layer.width,h=layer.height;
 ctx.fillStyle=ctx.strokeStyle=m.color;ctx.lineCap=ctx.lineJoin='round';ctx.lineWidth=w/m.weight;
 const p=m.points;
 if(m.kind==='Highlight'){
  ctx.globalAlpha=.4;ctx.fillRect(p[0][0]*w,p[0][1]*h,(p.at(-1)[0]-p[0][0])*w,(p.at(-1)[1]-p[0][1])*h);ctx.globalAlpha=1;return;
 }
 const i=tail?Math.max(0,p.length-2):0;
 ctx.beginPath();ctx.moveTo(p[i][0]*w,p[i][1]*h);
 for(let j=i+1;j<p.length;j++)ctx.lineTo(p[j][0]*w,p[j][1]*h);
 if(p.length===1)ctx.lineTo(p[0][0]*w+.01,p[0][1]*h);
 ctx.stroke();
}
function repaint(){ctx.clearRect(0,0,layer.width,layer.height);for(const m of marks)drawMark(m);sync()}
function inkStep(dir){
 if(dir<0&&marks.length)future.push(marks.pop());
 else if(dir>0&&future.length)marks.push(future.pop());
 else {future=[];step(dir);return}
 repaint();
}
async function flushInk(){
 const pending=marks;
 const source=layer.toDataURL();
 busy=true;
 try{
  const doc=await PDFDocument.load(history[pos]);
  await embedLayer(doc,doc.getPage(number-1),source);
  const bytes=await doc.save();
  marks=[];future=[];
  await commit(bytes,number);
  return true;
 }catch(e){marks=pending;repaint();toast('Could not apply ink. Your strokes are still here.');return false}
 finally{busy=false}
}
document.addEventListener('click',async e=>{
 const button=e.target.closest('button');
 if(!pdf||!button||button.closest('dialog'))return;
 if(busy||stroke){e.preventDefault();e.stopImmediatePropagation();return}
 if(['undo','redo'].includes(button.id)||button.dataset.mode&&button.dataset.mode!=='Text')return;
 if(!marks.length){future=[];sync();return}
 e.preventDefault();e.stopImmediatePropagation();
 if(await flushInk())button.click();
},true);
function trackPoint(e){
 const [x,y]=point(e);active.points.push([x/layer.width,y/layer.height]);
}
layer.onpointerdown=e=>{
 if(locked()||!ready||!e.isPrimary||mode==='Read')return;
 if(mode==='Text'){
  const [x,y]=point(e);
  ask('Add text','Type here','',text=>{ctx.fillStyle=$('color').value;ctx.font=(layer.width/37)+'px sans-serif';ctx.fillText(text,x,y,Math.max(layer.width-x,1));addOverlay()});return
 }
 layer.setPointerCapture(e.pointerId);stroke=true;
 active={kind:mode,color:$('color').value,weight:mode==='Sign'?380:265,points:[]};
 trackPoint(e);drawMark(active);
};
layer.onpointermove=e=>{
 if(!stroke||!e.isPrimary)return;
 if(active.kind==='Highlight'){active.points.length=1;trackPoint(e);repaint();drawMark(active);return}
 const samples=e.getCoalescedEvents?.();
 for(const sample of samples?.length?samples:[e]){trackPoint(sample);drawMark(active,true)}
};
layer.onpointerup=e=>{
 if(!stroke||!e.isPrimary)return;
 trackPoint(e);stroke=false;marks.push(active);future=[];active=null;repaint();
};
layer.onpointercancel=()=>{stroke=false;active=null;repaint()};
function extract(){
 ask('Extract pages','Example: 1-3, 5',String(number),s=>run(async()=>{
  let indices=[];
  for(let part of s.split(',')){let m=/^\s*(\d+)(?:\s*-\s*(\d+))?\s*$/.exec(part);if(!m)throw Error('Enter page numbers or ranges');
   let a=+m[1],b=+(m[2]||a);if(a<1||a>b||b>pdf.numPages||indices.length+b-a>10000)throw Error('Invalid page range');
   for(let i=a;i<=b;i++)indices.push(i-1)}
  const src=await PDFDocument.load(history[pos]),dest=await PDFDocument.create();for(let p of await dest.copyPages(src,indices))dest.addPage(p);
  download(new Blob([await dest.save()],{type:'application/pdf'}),base()+' - pages.pdf')
 }))
}
function forms(){run(async()=>{
 const doc=await PDFDocument.load(history[pos]);const fields=doc.getForm().getFields();const inputs=[];
 for(const f of fields){
  const check=f instanceof PDFLib.PDFCheckBox;if(!check&&!(f instanceof PDFLib.PDFTextField)||f.isReadOnly())continue;
  const label=node('label',f.getName());const input=node('input','');
  if(check){input.type='checkbox';input.checked=f.isChecked();input.style.width='auto'}else input.value=f.getText()||'';
  label.append(input);inputs.push({label,input,check,f})
 }
 if(!inputs.length){toast('No editable text fields or checkboxes found.');return}
 const apply=btn('Apply changes',()=>{modal.close();run(async()=>{
  for(const {input,check,f} of inputs){if(check)input.checked?f.check():f.uncheck();else f.setText(input.value)}
  await commit(await doc.save(),number)
 })});apply.className='primary';dialog('Fill form',...inputs.map(i=>i.label),apply)
})}
function move(step){
 const k=number+step;if(k<1||k>pdf.numPages){toast('No page in that direction');return}
 edit((d,p)=>{d.removePage(number-1);d.insertPage(k-1,p)},k)
}
function mark(){
 const key='marks:'+pdf.fingerprints[0],marks=new Set(JSON.parse(localStorage.getItem(key)||'[]'));
 const toggle=btn(marks.has(number)?'Remove bookmark':'Bookmark page '+number,()=>{
  if(marks.has(number))marks.delete(number);else marks.add(number);localStorage.setItem(key,JSON.stringify([...marks]));mark()
 },'bookmark');
 dialog('Bookmarks',toggle,...[...marks].sort((a,b)=>a-b).map(i=>btn('Page '+i,()=>{modal.close();goto(i)},'file-text')))
}
function stamp(){
 ask('Watermark all pages','Enter a short label','DRAFT',value=>edit(async d=>{
  const font=await d.embedFont(PDFLib.StandardFonts.HelveticaBold);
  for(const page of d.getPages()){
   const {x,y,width,height}=page.getCropBox();
   const size=Math.min(72,height/5,width*.8/font.widthOfTextAtSize(value,1));
   page.drawText(value,{x:x+(width-font.widthOfTextAtSize(value,size))/2,y:y+(height-size)/2,
    size,font,opacity:.27,color:rgb(.1,.25,.6)});
  }
 }));
}
function cropPage(){
 ask('Crop each edge (%) · content remains in the file','0–40','5',value=>{
  const k=Number(value)/100;
  if(!Number.isFinite(k)||k<0||k>.4)return toast('Enter a percentage between 0 and 40.');
  edit((d,p)=>{
   const {x,y,width,height}=p.getMediaBox();
   p.setCropBox(x+k*width,y+k*height,width*(1-2*k),height*(1-2*k));
  });
 });
}
function exportPages(format){
 run(async()=>{
  const html=format==='html',parts=html?['<!doctype html><meta charset="utf-8"><title>PDF text</title>']:[];
  for(let i=1;i<=pdf.numPages;i++){
   const escaped=node('div',await pageText(i)).innerHTML;
   parts.push(html?'<h2>Page '+i+'</h2><p>'+escaped+'</p>':'## Page '+i+'\n\n    '+escaped.replace(/\n/g,'\n    '));
  }
  download(new Blob([parts.join('\n\n')],{type:html?'text/html':'text/markdown'}),base()+'.'+format);
 });
}
function compareText(){
 choose('application/pdf,.pdf',false,([file])=>run(async()=>{
  const other=await parse(new Uint8Array(await file.arrayBuffer()));
  try{
   const rows=[];
   for(let i=1;i<=Math.min(pdf.numPages,other.numPages);i++){
    const a=await pageText(i);
    const b=(await (await other.getPage(i)).getTextContent()).items.map(x=>x.str||'').join(' ');
    if(a!==b){
     let k=0;while(k<a.length&&a[k]===b[k])k++;
     rows.push([i,'Page '+i+' · '+(a.slice(k,k+40)||'∅')+' → '+(b.slice(k,k+40)||'∅')]);
    }
   }
   if(pdf.numPages!==other.numPages)toast('Page counts differ · '+pdf.numPages+' vs '+other.numPages);
   else if(!rows.length)toast('Extracted text matches. Images and layout were not compared.');
   if(rows.length)panel('Text changes · '+rows.length,rows);
  }finally{await tasks.get(other).destroy()}
 }));
}
function properties(){
 run(async()=>{
  const d=await PDFDocument.load(history[pos]);
  const fields=['Title','Author','Subject'].map(key=>{
   const label=node('label',key);
   const input=node('input','');input.value=d['get'+key]()||'';label.append(input);
   return {key,label,input};
  });
  dialog('Document properties',...fields.map(f=>f.label),btn('Apply',()=>{
   modal.close();edit(doc=>{for(const f of fields)doc['set'+f.key](f.input.value)});
  }));
 });
}
function insertImage(){
 choose('image/png,image/jpeg',false,([file])=>ask('Image width (% of page)','1–100','35',value=>{
  const w=Number(value);
  if(!(w>=1&&w<=100))return toast('Choose a width from 1 to 100.');
  edit(async(d,p)=>{
   const img=file.type==='image/png'?await d.embedPng(await file.arrayBuffer()):await d.embedJpg(await file.arrayBuffer());
   const box=p.getCropBox(),size=img.scaleToFit(box.width*w/100,box.height);
   p.drawImage(img,{x:box.x+(box.width-size.width)/2,y:box.y+(box.height-size.height)/2,...size});
  });
 }));
}
function extras(){
 menu('Edit and export',[
  ['files','Compare PDF text',compareText],['file-text','Document properties',properties],['image','Insert centered image',insertImage],
  ['file-text','Watermark all pages',stamp],['files','Crop current page',cropPage],
  ['file-check','Add page numbers',()=>edit(d=>d.getPages().forEach((p,i)=>{
   const {x,y,width}=p.getCropBox();
   p.drawText(String(i+1),{x:x+width/2-4,y:y+12,size:10});
  }))],
  ['file-text','Export HTML text',()=>exportPages('html')],
  ['file-text','Export Markdown text',()=>exportPages('md')],
  ['image','Download current page as JPEG',()=>canvas.toBlob(blob=>download(blob,base()+'-'+number+'.jpg'),'image/jpeg',.92)],
  ['files','Reverse page order',()=>edit(d=>{
   const pages=d.getPages();
   for(let i=0;i<pages.length;i++){d.removePage(0)} for(const page of pages.reverse())d.addPage(page)
  },pdf.numPages-number+1)]
 ]);
}
click('tools',()=>menu('Document tools',[
 ['file-text','Edit and export',extras],
 ['bookmark','Bookmarks',mark],['file-check','Fill PDF form',forms],
 ['files','Append PDFs',()=>choose('application/pdf,.pdf',true,files=>edit(d=>append(d,files)))],
 ['file-plus','Insert blank page',()=>edit((d,p)=>d.insertPage(number,[p.getWidth(),p.getHeight()]),number+1)],
 ['copy','Duplicate page',()=>edit(async(d,p)=>{const src=await PDFDocument.load(history[pos]);const [copy]=await d.copyPages(src,[number-1]);d.insertPage(number,copy)},number+1)],
 ['arrow-up','Move page earlier',()=>move(-1)],['arrow-down','Move page later',()=>move(1)],
 ['trash-2','Delete page',()=>{if(pdf.numPages===1)return toast('Keep at least one page');if(confirm('Delete page '+number+' from your working copy?'))edit(d=>d.removePage(number-1))}],
 ['file-down','Extract pages',extract],
 ['image','Download current page as PNG',()=>canvas.toBlob(blob=>download(blob,base()+'-'+number+'.png'))],
 ['file-text','Export text',()=>run(async()=>{let lines=[];for(let i=1;i<=pdf.numPages;i++)lines.push(await pageText(i));download(new Blob([lines.join('\n\n')],{type:'text/plain'}),base()+'.txt')})],
 ['printer','Print PDF',print]
]));
function theme(dark){document.documentElement.classList.toggle('dark',dark);$('theme').innerHTML=icons[dark?'sun':'moon']}
theme(localStorage.getItem('theme')==='dark');
click('theme',()=>{const dark=!document.documentElement.classList.contains('dark');theme(dark);localStorage.setItem('theme',dark?'dark':'light')});
click('help',()=>{let link=node('a','Plica on GitHub ↗');link.href='https://github.com/wmashr/plica';dialog('About Plica',node('p','Open a PDF, choose a tool and mark the page. Sketch continuously. Save a copy to include your ink. Save a copy before closing the tab.'),node('p','Use the arrow keys to turn pages, Ctrl+F to search and Ctrl+S to save. This app processes documents in your browser. Page positions and bookmarks stay on this device.'),node('p','Made by wmashr. Based on Paperbat by Vijay Brara and contributors. Web edition uses Mozilla PDF.js, pdf-lib and Lucide.'),link)});
window.addEventListener('beforeinstallprompt',e=>{e.preventDefault();installEvent=e});
click('install',()=>{
 const install=btn('Install Plica',async()=>{modal.close();await installEvent.prompt();installEvent=null},'monitor-down');install.className='primary';
 let logo=node('img','');logo.src='icon.png';logo.width=54;logo.alt='Plica';
 dialog('Set up Plica',logo,node('p','Open Plica in its own window and use the cached PDF tools offline. Documents stay on your device.'),installEvent?install:node('p','In Chrome or Edge, use the browser menu to install this page as an app. On iPhone or iPad, open Safari, tap Share and choose Add to Home Screen.'))
});
if('serviceWorker' in navigator)navigator.serviceWorker.register('./sw.js').catch(()=>toast('Offline setup is unavailable'));
window.addEventListener('beforeunload',e=>{if(dirty()){e.preventDefault();e.returnValue=''}});
window.onkeydown=e=>{
 if(!pdf||modal.open||locked()||e.target.matches('input'))return;
 const mod=e.ctrlKey||e.metaKey,key=e.key.toLowerCase();
 if(mod&&['s','f','z','y'].includes(key)){e.preventDefault();$(({s:'save',f:'search',z:e.shiftKey?'redo':'undo',y:'redo'})[key]).click()}
 else if(key==='arrowright'||key==='pagedown')goto(number+1);
 else if(key==='arrowleft'||key==='pageup')goto(number-1);
 else if(key==='escape'){if(stroke)return;setMode('Read');sidebar.hidden=true;document.body.classList.remove('focus');$('focus').innerHTML=icons.expand}
};

function quickNote(){
 const note=node('textarea',''),status=node('p','Type a note or download a TinyASR pack (~35 MB) once. Audio stays on this device.'),
 language=node('select',''),load=btn('Download / load TinyASR',prepare),mic=btn('Record up to 60 seconds',record);
 note.placeholder='Notes for page '+number;note.rows=5;note.maxLength=850;
 for(const [code,text] of [['en','English'],['si','සිංහල · Sinhala']])language.add(new Option(text,code));
 const save=btn('Insert note page after page '+number,()=>{
  if(!note.value.trim())return;
  const c=document.createElement('canvas');c.width=1190;c.height=1684;
  const g=c.getContext('2d');g.fillStyle='#fff';g.fillRect(0,0,c.width,c.height);g.fillStyle='#194dee';g.font='bold 38px sans-serif';
  g.fillText('Notes   /   Page '+number,76,112);g.fillStyle='#172436';g.font='32px sans-serif';
  let y=201;
  for(const line of note.value.split('\n')){
   let row='';
   for(const word of line.split(/(\s+)/)){
    if(g.measureText(row+word).width>1038&&row){g.fillText(row,76,y,1038);y+=49;row=''}
    row+=word;
   }
   g.fillText(row,76,y,1038);y+=49;
  }
  if(y>1650){status.textContent='Shorten the note to fit one page.';return}
  modal.close();
  edit(async d=>{
   const img=await d.embedPng(c.toDataURL());
   d.insertPage(number,[595,842]).drawImage(img,{width:595,height:842,x:0,y:0});
  },number+1);
 });
 let worker,stream,rec,timer,closed=false;
 function stop(){clearTimeout(timer);if(rec?.state==='recording')rec.stop();stream?.getTracks().forEach(t=>t.stop())}
 function reset(){stop();worker?.terminate();load.disabled=false;mic.disabled=true;language.disabled=false;save.disabled=false}
 function failed(msg){reset();status.textContent=msg||'Unable to start speech recognition.'}
 function prepare(){
  reset();load.disabled=language.disabled=true;status.textContent='Loading language pack…';
  worker=new Worker('./speech.js');
  worker.onerror=e=>failed(e.message);
  worker.onmessage=({data})=>{
   if(data.error)return failed(data.error);
   mic.disabled=save.disabled=false;mic.textContent='Record up to 60 seconds';
   if(data.ready){status.textContent='Ready for on-device dictation.';return}
   if(data.text)note.value+=(note.value?' ':'')+data.text;
   status.textContent=data.text?'Review your note before inserting it.':'No speech detected. Try again.';
  };
  worker.postMessage({lang:language.value});
 }
 async function record(){
  if(rec?.state==='recording'){stop();return}
  try{
   mic.disabled=save.disabled=true;
   stream=await navigator.mediaDevices.getUserMedia({audio:true});
   if(closed){stop();return}
   rec=new MediaRecorder(stream);const chunks=[];
   rec.ondataavailable=e=>chunks.push(e.data);
   rec.onstop=async()=>{
    stop();if(closed)return;
    mic.disabled=true;status.textContent='Transcribing locally…';
    try{
     const audio=await new OfflineAudioContext(1,1,16000).decodeAudioData(await new Blob(chunks).arrayBuffer());
     if(!closed)worker.postMessage({audio:audio.getChannelData(0)});
    }catch{failed('Could not decode audio. Try recording again.')}
   };
   rec.start();mic.textContent='Stop recording';mic.disabled=false;status.textContent='Recording…';timer=setTimeout(stop,60000);
  }catch{failed('Recording unavailable. Check microphone permission or type your note.')}
 }
 mic.disabled=true;save.className='primary';const credit=node('a','TinyASR · Apache 2.0');credit.href='./vendor/TinyASR-LICENSE.txt';credit.target='_blank';
 const remove=btn('Remove downloaded speech packs',async()=>{
  reset();
  try{await caches.delete('plica-speech-v1');status.textContent='Speech downloads removed.'}
  catch{status.textContent='Could not clear the speech cache.'}
 });
 dialog('Quick note',note,save,status,language,load,mic,remove,credit);
 modal.addEventListener('close',()=>{closed=true;reset()},{once:true});
}
click('note',quickNote);
