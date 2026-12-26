const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const path = require('node:path');
const {chromium} = require('playwright');

(async () => {
 const root=path.resolve(__dirname,'..'), out=path.join(root,'target/handwriting-review');
 await fs.mkdir(out,{recursive:true});
 const scripts=await Promise.all(['trace.js','trace_guide.js','ink.js'].map(f=>fs.readFile(path.join(root,'src',f),'utf8')));
 const css=await fs.readFile(path.join(root,'src/style.css'),'utf8');
 const browser=await chromium.launch({channel:'msedge',headless:true});
 try {
  const page=await browser.newPage({viewport:{width:1260,height:900},deviceScaleFactor:1});
  let fonts='';
  for(const [family,file] of [['Kalam','Kalam-Regular.ttf'],['Noto Sans Devanagari','NotoSansDevanagari-Regular.ttf'],['Patrick Hand','PatrickHand-Regular.ttf']])
   fonts+=`@font-face{font-family:"${family}";src:url(data:font/ttf;base64,${await fs.readFile(path.join(root,'assets',file),'base64')})}`;
  await page.setContent(`<style>${css}${fonts}body{margin:12px}#review{display:grid;grid-template-columns:repeat(5,1fr);gap:10px}.sample h2{margin:0;font-size:18px}.sample .ink-grid{grid-template-columns:repeat(2,var(--cell))}.sample p{display:none}</style><h1>School handwriting: model / tracing</h1><main id="review"></main>`);
  const consonants='क ख ग घ ङ च छ ज झ ञ ट ठ ड ढ ण त थ द ध न प फ ब भ म य र ल व श ष स ह क्ष त्र ज्ञ श्र'.split(' ');
  const hindi=['अ','आ','इ','ई','उ','ऊ','ऋ','ए','ऐ','ओ','औ','अं','अः',...consonants];
  const variants=consonants.flatMap(c=>['ा','ि','ी','ु','ू','ृ','े','ै','ो','ौ','ं','ः'].map(m=>c+m));
  const models=[...'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz',...hindi,...variants];
  const layoutOnly=process.argv.includes('--layout-only');
  const renderStarted=Date.now();
  console.log(`Rendering ${layoutOnly?0:models.length} alphabet/matra models.`);
  for(const [index,model] of (layoutOnly?[]:models).entries()) {
   if(index%50===0)console.log(`Model ${index+1}/${models.length} (${model}); elapsed ${Math.round((Date.now()-renderStarted)/1000)}s.`);
   const id='review-'+index, englishPaper=/[a-z]/i.test(model);
   await page.evaluate(({id,model,englishPaper})=>{
    const el=document.createElement('section');el.id=id;el.className='ink sample '+(englishPaper?'ink-english':'ink-hindi');
    el.style.cssText=`--cell:106px;--height:${englishPaper?42.4:84.8}px;--columns:6;--english-gap:4.24px`;
    el.innerHTML='<h2></h2><p class="instructions"></p><div class="ink-grid"></div><p role="status"></p>';
    el.querySelector('h2').textContent=model;document.querySelector('#review').append(el);
   },{id,model,englishPaper});
   const config={id,model,initial:[],readonly:true,square:false,plain:false,englishPaper,english:true,lines:1};
   const stats=await page.evaluate(new Function(`return (async()=>{const config=${JSON.stringify(config)};${scripts.join('\n')}
    const mask=template(cells[1],1),w=cells[1].width,h=cells[1].height;let x0=w,x1=0,y0=h,y1=0,pixels=0;
    for(let y=0;y<h;y++)for(let x=0;x<w;x++)if(mask[(y*w+x)*4+3]>100){pixels++;x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y);}
    const marks=guide(cells[1],1).marks||[];
    const seen=new Uint8Array(w*h);let components=0;
    for(let start=0;start<w*h;start++)if(!seen[start]&&mask[start*4+3]>100){
      components++;const stack=[start];seen[start]=1;
      while(stack.length){const i=stack.pop(),x=i%w,y=Math.floor(i/w);
        for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++){
          const next=i+dy*w+dx;
          if(x+dx>=0&&x+dx<w&&y+dy>=0&&y+dy<h&&!seen[next]&&mask[next*4+3]>100){seen[next]=1;stack.push(next);}
        }
      }
    }
    cells.slice(2).forEach(c=>c.remove());return {pixels,x0,x1,y0,y1,w,h,marks,components};})()`));
   assert.ok(stats.pixels>30,model+' has a model');
   assert.ok(stats.x0>0 && stats.x1<stats.w-1 && stats.y0>0 && stats.y1<stats.h-1,model+' is not clipped');
   if(['i','j','अं','अः','कं','कः'].includes(model)) {
    if(!stats.marks.length) { console.log('Missing dot',model,stats);await page.screenshot({path:path.join(out,'dot-debug.png'),fullPage:true}); }
    assert.ok(stats.marks.length>0,model+' retains round letter dots');
   }
   if(model==='l'||model==='M') assert.ok(Math.abs(stats.y1-135)<8,model+' sits on the baseline');
   if(model==='l') assert.ok(stats.x1-stats.x0<15,'l is a straight school stroke');
   if(model==='कै'||model==='कौ') {
    assert.equal(stats.components,1,model+' upper matra joins the main glyph');
    assert.ok(stats.y0<72,model+' has an upper matra');
    assert.ok(stats.y1>=140,model+' reaches the writing line');
   }
  }
  console.log(`Model coverage completed in ${Math.round((Date.now()-renderStarted)/1000)}s; checking layout and undo.`);
  if(!layoutOnly)await page.screenshot({path:path.join(out,'alphabet-and-matras.png'),fullPage:true});

  // The production CSS and renderer must preserve old ink in physical units at
  // different viewport widths, while filling the available row.
  for(const englishPaper of [false,true]) for(const width of [800,1260]) {
   await page.setViewportSize({width,height:900});
   await page.evaluate(({englishPaper})=>{
    document.querySelector('#review').innerHTML='';
    const el=document.createElement('section');el.id='wide';el.className='ink ink-available-width '+(englishPaper?'ink-english':'ink-hindi');
    el.style.cssText=`--cell:${englishPaper?453.54:362.83}px;--height:${englishPaper?60.47:90.71}px;--columns:1;--english-gap:6.05px`;
    el.innerHTML='<p class="instructions"></p><div class="ink-grid"></div><p role="status"></p>';
    document.body.append(el);
   },{englishPaper});
   assert.equal(await page.locator('#wide .ink-grid').evaluate(el=>getComputedStyle(el).backgroundColor),'rgb(233, 236, 235)','outer writing margins are grey');
   const config={id:'wide',model:'',initial:[[[[.5,.6],[.7,.6]]]],readonly:true,square:false,plain:false,englishPaper,english:true,lines:1,availableWidth:true};
   const result=await page.evaluate(new Function(`return (async()=>{const config=${JSON.stringify(config)};${scripts.join('\n')}
    return {ratio:widthRatio,saved:savedInk(),x:ink[0][0][0][0],width:grid.getBoundingClientRect().width,pane:container.getBoundingClientRect().width};})()`));
   assert.equal(result.width,result.pane,'row fills available width');
   assert.ok(Math.abs(result.x*result.ratio-.5)<1e-10,'legacy x remains in calibrated units');
   for(let i=0;i<2;i++) for(let axis=0;axis<2;axis++)
    assert.ok(Math.abs(result.saved[0][0][i][axis]-config.initial[0][0][i][axis])<1e-10,'legacy data round trips');
   const inkLeft=()=>page.locator('#wide canvas').evaluate(c=>{
    const data=c.getContext('2d').getImageData(0,0,c.width,c.height).data;
    let left=c.width;for(let y=0;y<c.height;y++)for(let x=0;x<c.width;x++)if(data[(y*c.width+x)*4+3]>100)left=Math.min(left,x);
    return left/c.width*c.getBoundingClientRect().width;
   });
   const before=await inkLeft();
   await page.setViewportSize({width:width===800?1260:800,height:900});await page.waitForTimeout(100);
   assert.ok(Math.abs(await inkLeft()-before)<1,'resizing keeps saved ink in physical units');
   await page.locator('#wide').evaluate(el=>el.remove());
  }
  // Erased strokes are retained in undo history. Resizing must convert those
  // stored points too, so restoring a stroke keeps its physical position.
  await page.setViewportSize({width:800,height:900});
  await page.evaluate(()=>{
   const el=document.createElement('section');el.id='undo-wide';el.className='ink ink-english ink-available-width';
   el.style.cssText='--cell:453.54px;--height:60.47px;--columns:1;--english-gap:6px';
   el.innerHTML='<p class="instructions"></p><div class="ink-grid"></div><p role="status"></p><button data-ink-tool="pen">Pen</button><button data-ink-tool="eraser">Eraser</button><button data-undo>Undo</button><button data-clear>Clear</button>';
   document.body.append(el);HTMLCanvasElement.prototype.setPointerCapture=()=>{};
  });
  const editable={id:'undo-wide',model:'',initial:[[[[.5,.6],[.7,.6]]]],readonly:false,square:false,plain:false,englishPaper:true,english:true,lines:1,availableWidth:true,allowMouse:true};
  await page.evaluate(({config,scripts})=>{
   window.widthLifetime=new Function('config','dioxus',`return (async()=>{${scripts.join('\n')}})()`)(config,{send:()=>{}});
  },{config:editable,scripts});
  await page.locator('#undo-wide canvas').waitFor();
  const inkPosition=()=>page.locator('#undo-wide canvas').evaluate(c=>{
   const data=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let left=c.width,count=0;
   for(let y=0;y<c.height;y++)for(let x=0;x<c.width;x++)if(data[(y*c.width+x)*4+3]>100){left=Math.min(left,x);count++;}
   return {left:left/c.width*c.getBoundingClientRect().width,count};
  });
  const original=await inkPosition();
  await page.locator('#undo-wide [data-ink-tool="eraser"]').click();
  await page.locator('#undo-wide canvas').evaluate(c=>{
   const r=c.getBoundingClientRect(),x=r.left+453.54*.6,y=r.top+r.height*.6;
   for(const type of ['pointerdown','pointerup'])c.dispatchEvent(new PointerEvent(type,{pointerType:'pen',pointerId:1,button:0,clientX:x,clientY:y}));
  });
  assert.equal((await inkPosition()).count,0,'stroke is erased');
  await page.setViewportSize({width:1260,height:900});await page.waitForTimeout(100);
  await page.locator('#undo-wide [data-undo]').click();
  const restored=await inkPosition();assert.ok(restored.count>0);
  assert.ok(Math.abs(restored.left-original.left)<1,'undo after resizing restores physical alignment');
  await page.locator('#undo-wide').evaluate(el=>el.remove());await page.evaluate(()=>widthLifetime);
  console.log(`${layoutOnly?'Layout':models.length+' alphabet/matra models'}, actual dots, baseline alignment, responsive legacy ink, and resize/eraser undo passed. Review: ${out}`);
 } finally {await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1});
