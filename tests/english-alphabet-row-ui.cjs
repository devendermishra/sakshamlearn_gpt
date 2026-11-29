const assert=require('node:assert/strict');
const fs=require('node:fs/promises');
const path=require('node:path');
const net=require('node:net');
const {spawn}=require('node:child_process');
const {createHash}=require('node:crypto');
const {chromium}=require(path.join(process.env.USERPROFILE,'.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright'));
const root=path.resolve(__dirname,'..');
const button=(page,name)=>page.getByRole('button',{name,exact:true});
async function run(profile,check) {
 const server=net.createServer();await new Promise(r=>server.listen(0,'127.0.0.1',r));const port=server.address().port;await new Promise(r=>server.close(r));
 const webview=await fs.mkdtemp(path.join(profile,'webview-'));
 const child=spawn(path.join(root,'target/debug/saksham.exe'),[],{cwd:profile,windowsHide:true,stdio:'ignore',env:{...process.env,LOCALAPPDATA:profile,WEBVIEW2_USER_DATA_FOLDER:webview,WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:'--remote-debugging-port='+port}});
 const closed=new Promise(r=>child.once('exit',r));let browser;
 try {
  for(let i=0;i<160;i++){
   if(child.exitCode!==null)throw Error('Preview exited early');
   if(await fetch('http://127.0.0.1:'+port+'/json/version').then(r=>r.ok,()=>false))break;
   await new Promise(r=>setTimeout(r,250));
  }
  browser=await chromium.connectOverCDP('http://127.0.0.1:'+port);const context=browser.contexts()[0];
  const page=context.pages()[0]||await context.waitForEvent('page');page.setDefaultTimeout(15000);
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await button(page,'Basic').waitFor();
  try {await check(page);assert.deepEqual(errors,[]);}
  catch(e){await page.screenshot({path:path.join(root,'target/single-practice-failure.png'),fullPage:true});console.error((await page.locator('body').innerText()).slice(0,4000));throw e;}
 } finally {await browser?.close().catch(()=>{});if(child.exitCode===null)child.kill();await closed;}
}
async function ink(page,selector,index=0) {
 const canvas=page.locator(selector).nth(index);await canvas.waitFor();
 await page.waitForTimeout(100);
 await canvas.evaluate(c=>{
  const r=c.getBoundingClientRect();
  for(const [type,x] of [['pointerdown',.2],['pointermove',.7],['pointerup',.7]])
   c.dispatchEvent(new PointerEvent(type,{pointerType:'pen',pointerId:1,button:0,clientX:r.left+r.width*x,clientY:r.top+r.height*.5}));
 });
}
async function waitSave(file,predicate) {
 for(let i=0;i<100;i++) {const value=await fs.readFile(file,'utf8').then(JSON.parse,()=>null);if(value&&predicate(value))return value;await new Promise(r=>setTimeout(r,100));}
 throw Error('Saved work did not reach expected state: '+file);
}
const anyInk=data=>data.some(cell=>cell.length);
const back=async page=>page.locator('header > button').first().click();

(async()=>{
 const output=path.join(root,'target/alphabet-row-review');await fs.mkdir(output,{recursive:true});
 const profile=await fs.mkdtemp(path.join(root,'target/alphabet-row-ui-'));
 const directory=path.join(profile,'Saksham/learner-work');await fs.mkdir(directory,{recursive:true});
 const file=path.join(directory,'trace-en-1-letter-M.json');
 const old=Array.from({length:6},()=>[]);old[1]=[[[.25,.5],[.75,.5]]];old[4]=[[[.5,.5],[.7,.5]]];
 await fs.writeFile(file,JSON.stringify(old));
 async function fullRow(page,selector) {
  await page.locator(selector+' canvas').first().waitFor();
  const stats=await page.locator(selector).evaluate(el=>{
   const grid=el.querySelector('.ink-grid'),cs=Array.from(grid.querySelectorAll('canvas'));
   const data=cs[0].getContext('2d').getImageData(0,0,cs[0].width,cs[0].height).data;
   let left=cs[0].width,right=0;
   for(let y=0;y<cs[0].height;y++)for(let x=0;x<cs[0].width;x++)if(data[(y*cs[0].width+x)*4+3]>100){left=Math.min(left,x);right=Math.max(right,x);}
   return {count:cs.length,width:grid.getBoundingClientRect().width,pane:el.getBoundingClientRect().width,
    trace:cs[0].getBoundingClientRect().width,copy:cs[1]?.getBoundingClientRect().width,
    extent:(right-left)/cs[0].width,height:cs[0].getBoundingClientRect().height};
  });
  assert.equal(stats.count,2);assert.ok(Math.abs(stats.width-stats.pane)<1);
  assert.equal(stats.trace,stats.width);assert.equal(stats.copy,stats.width);
  assert.ok(stats.extent>.8,'letters repeat across the full row');
  assert.ok(Math.abs(stats.height-16*96/25.4)<1,'calibrated English guide height');
 }
 await run(profile,async page=>{
  await page.locator('[data-subject="en"]').click();await button(page,'Class 1').click();
  await page.getByRole('button',{name:/Tracing Practice/}).click();await button(page,'Capital letters A–Z').click();
  await page.locator('.tracing-practice select').selectOption({label:'M'});
  for(const size of [{width:1280,height:800},{width:800,height:600}]) {
   await page.setViewportSize(size);await page.waitForTimeout(150);await fullRow(page,'#practice-trace-ink');
  }
  await ink(page,'#practice-trace-ink canvas',1);
  const saved=await waitSave(file,p=>p.length===2&&p[1]?.length===2);
  assert.ok(Math.abs(saved[0][0][0][0]*145-50)<.001,'old tracing ink retains its physical x coordinate');
  assert.equal(saved[0][0][0][1],.5);
  await page.screenshot({path:path.join(output,'capital-full-row.png'),fullPage:true});
  await back(page);await button(page,'Trace the alphabet').click();
  await page.locator('.letter-picker').getByRole('button',{name:'e',exact:true}).click();
  await page.locator('#trace-ink[data-letter-placement="middle"]').waitFor();
  await page.getByText('Write e in the white band.',{exact:true}).waitFor();
  await fullRow(page,'#trace-ink');
  await page.screenshot({path:path.join(output,'letter-e-lesson-placement.png'),fullPage:true});
  await back(page);
  await page.locator('.letter-picker').getByRole('button',{name:'g',exact:true}).click();
  await page.locator('#trace-ink[data-letter-placement="descending"]').waitFor();
  await fullRow(page,'#trace-ink');
  await page.screenshot({path:path.join(output,'alphabet-lesson-full-row.png'),fullPage:true});
  await back(page);await back(page);await back(page);
  await page.locator('[data-subject="hi"]').click();await button(page,'कक्षा 1').click();await button(page,'स्वर').click();
  await page.locator('.letter-picker').getByRole('button',{name:'अ',exact:true}).click();
  await page.locator('#trace-ink .ink-example canvas').waitFor();
  const layout=await page.locator('#trace-ink').evaluate(el=>{
   const example=el.querySelector('.ink-example'),grid=el.querySelector('.ink-grid'),a=example.getBoundingClientRect(),b=grid.getBoundingClientRect();
   return {sample:!!example.querySelector('canvas[data-cell="0"]'),placeholder:!!grid.querySelector('canvas[data-cell="6"]'),
    count:grid.querySelectorAll('canvas').length,aligned:Math.abs(a.right-b.left)<1,
    underneath:document.elementFromPoint(a.x+a.width/2,a.bottom+a.height/2)?.tagName};
  });
  assert.equal(layout.sample,true);assert.equal(layout.placeholder,false);assert.equal(layout.count,10);assert.equal(layout.aligned,true);
  assert.notEqual(layout.underneath,'CANVAS','the unused ruled cell under the sample is gone');
  for(let i=0;i<10;i++)await ink(page,'#trace-ink .ink-grid canvas',i);
  await waitSave(path.join(profile,'Saksham/progress.json'),p=>Object.values(p.samples||{}).some(s=>s.model==='अ'&&s.ink.length===12&&s.ink.every((cell,i)=>i===0||i===6?cell.length===0:cell.length===1)));
  await page.screenshot({path:path.join(output,'sample-without-unused-cell.png'),fullPage:true});
 });
 await run(profile,async page=>{
  await page.locator('[data-subject="en"]').click();await button(page,'Class 1').click();
  await page.getByRole('button',{name:/Tracing Practice/}).click();await button(page,'Capital letters A–Z').click();
  await page.locator('.tracing-practice select').selectOption({label:'M'});await fullRow(page,'#practice-trace-ink');
  assert.equal((JSON.parse(await fs.readFile(file,'utf8')))[1].length,2);
 });

 const scripts=await Promise.all(['trace.js','trace_guide.js','ink.js'].map(f=>fs.readFile(path.join(root,'src',f),'utf8')));
 const css=await fs.readFile(path.join(root,'src/style.css'),'utf8');
 const font=await fs.readFile(path.join(root,'assets/PatrickHand-Regular.ttf'),'base64');
 const browser=await chromium.launch({channel:'msedge',headless:true});
 try {
  const page=await browser.newPage({viewport:{width:800,height:600}});
  await page.setContent(`<style>${css}@font-face{font-family:"Patrick Hand";src:url(data:font/ttf;base64,${font})}body{padding:24px}</style>`);
  for(const width of [800,1280]) {
   await page.setViewportSize({width,height:800});
   for(const model of 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz') {
    await page.evaluate(()=>{
     document.querySelector('#row')?.remove();
     const el=document.createElement('section');el.id='row';el.className='ink ink-english ink-available-width';
     el.style.cssText=`--cell:${145*96/25.4}px;--height:${16*96/25.4}px;--columns:1;--english-gap:${1.6*96/25.4}px`;
     el.innerHTML='<p class="instructions"></p><div class="ink-grid"></div><p role="status"></p>';document.body.append(el);
    });
    const config={id:'row',model,initial:[],readonly:true,square:false,plain:false,englishPaper:true,english:true,lines:1,
     availableWidth:true,lineTrace:true,alphabetRow:true};
    const result=await page.evaluate(new Function(`return (async()=>{const config=${JSON.stringify(config)};${scripts.join('\n')}
      const mask=template(cells[0],0),w=cells[0].width,h=cells[0].height,buckets=new Set();let left=w,right=0,y0=h,y1=0;
      for(let y=0;y<h;y++)for(let x=0;x<w;x++)if(mask[(y*w+x)*4+3]>100){buckets.add(Math.floor(x/180));left=Math.min(left,x);right=Math.max(right,x);y0=Math.min(y0,y);y1=Math.max(y1,y);}
      const blank=cells[1].getContext('2d').getImageData(0,0,cells[1].width,cells[1].height).data;
      return {placement:container.dataset.letterPlacement,upper:getComputedStyle(grid).getPropertyValue('--letter-upper-fill').trim(),middle:getComputedStyle(grid).getPropertyValue('--letter-middle-fill').trim(),lower:getComputedStyle(grid).getPropertyValue('--letter-lower-fill').trim(),background:getComputedStyle(grid).backgroundImage,w,h,left,right,y0,y1,repeats:buckets.size,blank:blank.some((v,i)=>i%4===3&&v),marks:(guide(cells[0],0).marks||[]).length};})()`));
    const upper=/^[A-Zbdfhijklt]$/.test(model),lower=/^[Qgjpqy]$/.test(model);
    assert.equal(result.placement,upper?(lower?'full':'tall'):(lower?'descending':'middle'),model+' placement');
    assert.equal(result.upper,upper?'#fff':'#e9eceb');
    assert.equal(result.middle,'#fff');
    assert.equal(result.lower,lower?'#fff':'#e9eceb');
    assert.ok(result.background.includes('rgb(255, 255, 255)'),model+' writing band stays white');
    if(width===800&&'eMgij'.includes(model))await page.locator('#row').screenshot({path:path.join(output,`placement-${model}.png`)});
    assert.ok(result.repeats>=Math.floor(result.w/180),model+' repeats across the row');
    assert.ok(result.left<180&&result.right>result.w-180,model+' fills both ends');
    assert.ok(result.y0>0&&result.y1<result.h-1&&result.right<result.w-3,model+' is not clipped');
    assert.equal(result.blank,false,'copy row is blank');
    if(model==='i'||model==='j')assert.equal(result.marks,result.repeats,model+' keeps one round dot per repetition');
   }
  }
 } finally {await browser.close();}
 console.log('Letter-specific white writing bands with grey unused segments and full-row tracing for all 52 English letters at two widths, lesson and practice paths, calibrated guides, legacy ink conversion, and restart passed.');
})().catch(e=>{console.error(e);process.exitCode=1});




