const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const path = require('node:path');
const {chromium} = require(path.join(process.env.USERPROFILE, '.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright'));

(async () => {
 const root = path.resolve(__dirname, '..');
 const scripts = (await Promise.all(['trace.js','trace_guide.js','ink.js'].map(f => fs.readFile(path.join(root,'src',f),'utf8')))).join('\n');
 const css = await fs.readFile(path.join(root,'src/style.css'),'utf8');
 const out = path.join(root,'target/hindi-rough-review');await fs.mkdir(out,{recursive:true});
 const browser = await chromium.launch({channel:'msedge',headless:true});
 try {
  const page = await browser.newPage({viewport:{width:1280,height:900}});
  let fonts = '';
  for (const [family,file] of [['Kalam','Kalam-Regular.ttf'],['Noto Sans Devanagari','NotoSansDevanagari-Regular.ttf']])
   fonts += `@font-face{font-family:"${family}";src:url(data:font/ttf;base64,${await fs.readFile(path.join(root,'assets',file),'base64')})}`;
  await page.setContent(`<style>${css}${fonts}#review{display:grid;grid-template-columns:repeat(4,1fr);gap:10px;max-width:none}.sample .ink-grid{grid-template-columns:repeat(2,var(--cell))}.sample p{display:none}.sample h2{font-size:22px}</style><main id="review"></main>`);
  const forms = ['','ा','ि','ी','ु','ू','े','ै','ो','ौ','ं','ः'];
  const results = [];
  for (const [i,model] of [...forms.map(m=>'भ'+m),...forms.map(m=>'म'+m),'रू','मेला','मैना','भोला','भूमि','रूप'].entries()) {
   const id = 'glyph-'+i;
   await page.evaluate(({id,model}) => {
    const el=document.createElement('section');el.id=id;el.className='ink ink-hindi sample';
    el.style.cssText='--cell:130px;--height:117px;--columns:6';
    el.innerHTML='<h2></h2><p class="instructions"></p><div class="ink-grid"></div><p role="status"></p>';
    el.querySelector('h2').textContent=model;document.querySelector('main').append(el);
   }, {id,model});
   const config={id,model,initial:[],readonly:true,square:false,plain:false,englishPaper:false,english:true,lines:1};
   const result=await page.evaluate(new Function(`return (async()=>{const config=${JSON.stringify(config)};${scripts}
    const canvas=cells[1],mask=template(canvas,1),w=canvas.width,h=canvas.height;
    let x0=w,x1=0,y0=h,y1=0,components=0;const seen=new Uint8Array(w*h);
    for(let y=0;y<h;y++)for(let x=0;x<w;x++)if(mask[(y*w+x)*4+3]>100){x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y);}
    for(let start=0;start<seen.length;start++)if(!seen[start]&&mask[start*4+3]>100){
     components++;const pending=[start];seen[start]=1;
     while(pending.length){const n=pending.pop(),x=n%w,y=Math.floor(n/w);
      for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++){const next=n+dy*w+dx;
       if(x+dx>=0&&x+dx<w&&y+dy>=0&&y+dy<h&&!seen[next]&&mask[next*4+3]>100){seen[next]=1;pending.push(next);}
      }
     }
    }
    const paths=guide(canvas,1),links=new Map();let edges=0;
    for(const p of paths){if(p.length<2)continue;const a=p[0].join(','),b=p.at(-1).join(',');
     if(!links.has(a))links.set(a,[]);if(!links.has(b))links.set(b,[]);links.get(a).push(b);links.get(b).push(a);edges++;
    }
    let groups=0;const visited=new Set();
    for(const a of links.keys())if(!visited.has(a)){groups++;const todo=[a];visited.add(a);while(todo.length)for(const b of links.get(todo.pop()))if(!visited.has(b)){visited.add(b);todo.push(b);}}
    // Match the solid sample and validation source pixel-for-pixel.
    const solid=cells[0].getContext('2d').getImageData(0,0,w,h).data;
    let mismatch=0;for(let n=3;n<mask.length;n+=4)if(mask[n]!==solid[n])mismatch++;
    cells.slice(2).forEach(c=>c.remove());return {model,x0,x1,y0,y1,w,h,components,cycles:edges-links.size+groups,mismatch};})()`));
   assert.ok(result.x0>0&&result.x1<result.w-1&&result.y0>0&&result.y1<result.h-1,model+' is not clipped');
   assert.equal(result.mismatch,0,model+' sample equals validation mask');
   if (/^[मभ]/u.test(model)&&model.length<=2) assert.ok(result.cycles>0,model+' retains its loop in the dotted guide');
   results.push(result);
  }
  for (const base of ['म','भ']) for(const matra of ['ु','ू','े','ै','ो','ौ']) {
   const r=results.find(r=>r.model===base+matra);
   assert.equal(r.components,results.find(r=>r.model===base).components,base+matra+' matra connects to the base');
   if (['े','ै','ो','ौ'].includes(matra)) assert.ok(r.y0<65,base+matra+' occupies the upper band');
   else assert.ok(r.y1>155,base+matra+' occupies the lower band');
  }
  await page.screenshot({path:path.join(out,'bh-ma-ru.png'),fullPage:true});
  console.log('Reviewed all Bh and Ma forms, Ru, and word shaping:',JSON.stringify(results));

  // Production paper dimensions: one calibrated 10-by-6 sheet, one pointer
  // gesture across many printed squares, with save/undo/erase/reopen checks.
  async function mount(initial=[]) {
   await page.setContent(`<style>${css}</style><main><h2>Exercise</h2><details class="embedded-rough" open><summary>Rough work</summary><section id="rough" class="ink ink-square ink-full-sheet" style="--cell:41.57px;--height:41.57px;--columns:10;--rows:6;--english-gap:0px"><div class="ink-scroll"><div class="ink-trace-layout"><div class="ink-grid"></div></div></div><div class="actions"><button data-ink-tool="pen">Pen</button><button data-ink-tool="eraser">Eraser</button><button data-undo>Undo</button><button data-clear>Clear</button></div><p role="status"></p></section></details></main>`);
   const config={id:'rough',model:'',initial,readonly:false,square:true,plain:false,englishPaper:false,english:true,lines:6,blankColumns:10,noteColumns:0,fullSheet:true,allowMouse:true};
   await page.evaluate(({config,scripts})=>{
    window.messages=[];window.lifetime=new Function('config','dioxus',`return (async()=>{${scripts}})()`)(config,{send:m=>messages.push(structuredClone(m))});
   },{config,scripts});
   await page.locator('#rough canvas').waitFor();
  }
  await mount();assert.equal(await page.locator('#rough canvas').count(),1);
  for(const width of [1280,1024,800,360]) {
   await page.setViewportSize({width,height:800});
   const boxes=await page.evaluate(()=>{const p=document.querySelector('.ink-scroll').getBoundingClientRect(),c=document.querySelector('canvas').getBoundingClientRect();return {left:c.left,mid:(c.left+c.right)/2,parentMid:(p.left+p.right)/2,width:c.width,top:document.querySelector('h2').getBoundingClientRect().top};});
   assert.ok(Math.abs(boxes.width-415.7)<1,'paper retains calibration');
   if(width>=800)assert.ok(Math.abs(boxes.mid-boxes.parentMid)<1,'sheet is centered');
   else assert.ok(boxes.left>=0,'overflow keeps left edge reachable');
   assert.ok(boxes.top<30,'main content stays near the top');
  }
  await page.setViewportSize({width:1024,height:800});
  async function stroke(from,to) {
   const box=await page.locator('#rough canvas').boundingBox();
   await page.mouse.move(box.x+from[0]*box.width,box.y+from[1]*box.height);await page.mouse.down();
   await page.mouse.move(box.x+to[0]*box.width,box.y+to[1]*box.height,{steps:30});await page.mouse.up();
  }
  for(const [from,to] of [[[.03,.1],[.97,.1]],[[.1,.03],[.1,.97]],[[.03,.03],[.97,.97]]])await stroke(from,to);
  const saved=await page.evaluate(()=>messages.at(-1).ink);
  assert.equal(saved.length,1);assert.equal(saved[0].length,3);
  assert.ok(saved[0][2].at(-1)[0]>.95&&saved[0][2].at(-1)[1]>.95,'diagonal crosses the whole grid');
  await page.getByRole('button',{name:'Undo',exact:true}).click();
  assert.equal(await page.evaluate(()=>messages.at(-1).ink[0].length),2,'one undo removes one cross-grid stroke');
  await mount(saved);await page.getByRole('button',{name:'Eraser',exact:true}).click();await stroke([.5,.05],[.5,.2]);
  assert.equal(await page.evaluate(()=>messages.at(-1).ink[0].length),2,'eraser removes a continuous stroke');
  await page.getByRole('button',{name:'Undo',exact:true}).click();
  assert.deepEqual(await page.evaluate(()=>messages.at(-1).ink),saved,'undo restores saved work');
  await page.getByRole('button',{name:'Clear',exact:true}).click();
  assert.deepEqual(await page.evaluate(()=>messages.at(-1).ink),[[]]);
  await mount(saved);await page.screenshot({path:path.join(out,'continuous-rough.png')});
  console.log('Passed: continuous rough strokes, undo, erasing, clear, reload, calibration and responsive centering.');
 } finally {await browser.close();}
})().catch(error=>{console.error(error);process.exitCode=1;});
