const assert=require('node:assert/strict');
const fs=require('node:fs/promises');
const path=require('node:path');
const net=require('node:net');
const {spawn}=require('node:child_process');
const {chromium}=require(path.join(process.env.USERPROFILE,'.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright'));
const root=path.resolve(__dirname,'..'),output=path.join(root,'target/choice-controls-review');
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
  catch(e){await page.screenshot({path:path.join(output,'failure.png'),fullPage:true});console.error((await page.locator('body').innerText()).slice(0,4000));throw e;}
 } finally {await browser?.close().catch(()=>{});if(child.exitCode===null)child.kill();await closed;}
}
const back=async page=>page.locator('header > button').first().click();
async function waitSave(file,predicate) {
 for(let i=0;i<100;i++){const value=await fs.readFile(file,'utf8').then(JSON.parse,()=>null);if(value&&predicate(value))return value;await new Promise(r=>setTimeout(r,100));}
 throw Error('Expected saved choice state in '+file);
}
async function icon(locator,expected) {
 await locator.waitFor();
 await locator.evaluate((el,expected)=>new Promise((resolve,reject)=>{
  const start=Date.now();function check(){if(el.dataset.controlIcon===expected)return resolve();if(Date.now()-start>4000)return reject(Error('Missing icon '+expected));setTimeout(check,20);}check();
 }),expected);
 const style=await locator.evaluate(el=>{const s=getComputedStyle(el,'::before');return {mask:s.maskImage,width:parseFloat(s.width)};});
 assert.ok(style.mask.includes('data:image/svg+xml')&&style.width>0,'visible vector icon '+expected);
}
async function feedback(page,kind) {
 const selected=page.locator('.answer-'+kind).first();await selected.waitFor();
 assert.equal(await selected.getAttribute('aria-pressed'),'true');
 assert.equal(await selected.evaluate(el=>getComputedStyle(el).backgroundColor),kind==='correct'?'rgb(215, 240, 223)':'rgb(251, 224, 221)');
 assert.equal(await selected.locator('.choice-mark').getAttribute('aria-hidden'),'true');
}
(async()=>{
 await fs.mkdir(output,{recursive:true});
 const profile=await fs.mkdtemp(path.join(root,'target/choice-controls-ui-'));
 await fs.mkdir(path.join(profile,'Saksham'),{recursive:true});
 const progress=path.join(profile,'Saksham/progress.json');
 await fs.writeFile(progress,JSON.stringify({math_language:'English',finished:['math/numbers-1-3']}));
 await run(profile,async page=>{
  await page.locator('[data-subject="math"]').click();await button(page,'Class 1').click();
  await page.getByRole('button',{name:/Rough Sheet/}).click();
  for(const [label,name] of [['Pen','pen'],['Eraser','eraser'],['Undo last stroke','undo'],['Clear writing','clear']]) {
    const control=button(page,label);await icon(control,name);
    assert.equal((await control.textContent()).trim(),'','writing tools are icon-only');
    assert.equal(await control.getAttribute('title'),label);
    const box=await control.boundingBox();assert.ok(Math.abs(box.width-48)<.1);assert.ok(Math.abs(box.height-48)<.1);
  }
  await icon(button(page,'Lock exercise').first(),'lock');await button(page,'Lock exercise').first().click();
  await icon(button(page,'Unlock exercise').first(),'unlock');await button(page,'Unlock exercise').first().click();
  await back(page);
  await page.getByRole('button',{name:/^Count and write · 1–3/}).last().click();
  await page.waitForFunction(()=>document.querySelectorAll('.answers button').length===4);
  await page.locator('.answers button').nth(3).click();await feedback(page,'wrong');
  assert.ok((await page.locator('.answer-feedback.incorrect').innerText()).includes('Try again'));
  assert.ok(await page.locator('.answer-feedback.incorrect').evaluate(el=>parseFloat(getComputedStyle(el).borderTopWidth)>0));
  await icon(button(page,'Next'),'next');
  assert.ok(await button(page,'Next').evaluate(el=>parseFloat(getComputedStyle(el).borderTopWidth)>0&&getComputedStyle(el).borderTopStyle!=='none'));
  for(const size of [{width:1280,height:800},{width:800,height:600}]) {
    await page.setViewportSize(size);
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1),'four choices fit landscape width');
  }
  await waitSave(progress,p=>Object.values(p.activity_drafts||{}).some(d=>d.selected===3&&d.missed));
  await page.screenshot({path:path.join(output,'wrong-selection.png'),fullPage:true});
 });
 await run(profile,async page=>{
  await page.locator('[data-subject="math"]').click();await button(page,'Class 1').click();
  await page.getByRole('button',{name:/^Count and write · 1–3/}).last().click();await feedback(page,'wrong');
  await page.locator('.answers').getByRole('button',{name:'1',exact:true}).click();await feedback(page,'correct');
  assert.equal(await page.locator('.answers button').count(),4);
  await icon(button(page,'Next'),'next');
  assert.equal(await page.locator('.answer-correct').evaluate(el=>getComputedStyle(el).opacity),'1');
  await page.screenshot({path:path.join(output,'correct-selection.png'),fullPage:true});
  await back(page);await back(page);
  await page.locator('[data-subject="en"]').click();await button(page,'Class 1').click();
  await page.getByRole('button',{name:/Worksheets/}).click();await page.locator('.worksheet-list button').first().click();
  await page.waitForFunction(()=>document.querySelectorAll('.worksheet-choices button').length===4);
  await page.locator('.worksheet-choices button').nth(1).click();await feedback(page,'wrong');
  await page.locator('.worksheet-choices button').first().click();await feedback(page,'correct');
  await back(page);await back(page);
  await button(page,'ABA Learning').click();await button(page,'Exercises').click();
  await page.locator('.aba-practice select').selectOption('fruit');
  await page.waitForFunction(()=>document.querySelectorAll('.picture-choices button').length===4);
  const answer=page.locator('.picture-choices button').filter({has:page.getByRole('img',{name:'Apple',exact:true})});
  await page.locator('.picture-choices button').nth(3).click();await feedback(page,'wrong');
  await answer.click();await feedback(page,'correct');
  await page.setViewportSize({width:800,height:600});
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1),'four picture choices fit landscape width');
  await page.screenshot({path:path.join(output,'picture-choices.png'),fullPage:true});
  await page.locator('.aba-practice select').selectOption('yes-no');
  await page.waitForFunction(()=>document.querySelectorAll('.picture-choices button').length===2);
 });
 await run(profile,async page=>{
  await page.getByRole('button',{name:/^(For parents|बड़ों के लिए)$/}).click();
  await page.getByLabel('Set a parent PIN').focus();
  const keys=page.getByRole('group',{name:'Numeric keypad'});
  for(const digit of ['1','2','3','4'])await button(keys,digit).click();
  await button(page,'Continue').click();await button(page,'Manage activities').click();
  await button(page,'New activity').click();await button(page,'Add exercise').click();
  await page.getByLabel('Answer format').waitFor();
  assert.equal(await page.getByLabel(/^Choice [1-4]$/).count(),4);
  await page.getByLabel('Answer format').selectOption('yes-no');
  await page.waitForFunction(()=>document.querySelectorAll('.authoring input').length>0&&Array.from(document.querySelectorAll('.authoring label')).filter(el=>/^Choice \d+$/.test(el.firstChild?.textContent.trim()||'')).length===2);
  assert.equal(await page.getByLabel('Choice 1',{exact:true}).inputValue(),'Yes');
  await page.getByLabel('Answer format').selectOption('true-false');
  await page.waitForFunction(()=>Array.from(document.querySelectorAll('.authoring input')).some(el=>el.value==='True'));
  assert.equal(await page.getByLabel('Choice 2',{exact:true}).inputValue(),'False');
  await page.getByLabel('Answer format').selectOption('four');
  await page.waitForFunction(()=>Array.from(document.querySelectorAll('.authoring label')).filter(el=>/^Choice \d+$/.test(el.firstChild?.textContent.trim()||'')).length===4);
 });
 const sheets=JSON.parse(await fs.readFile(path.join(root,'src/content/worksheets.json'),'utf8'));
 const legacy=sheets.find(s=>s.subject==='en'&&s.tasks.some(t=>t.kind==='choice'&&t.options.length>4&&t.correct>=4));
 const position=legacy.tasks.findIndex(t=>t.kind==='choice'&&t.options.length>4&&t.correct>=4),task=legacy.tasks[position];
 const legacyFile=path.join(profile,'Saksham/learner-work','worksheet-'+legacy.id+'.json');
 await fs.writeFile(legacyFile,JSON.stringify({position,drafts:{[position]:{taps:[3]}}}));
 await run(profile,async page=>{
  await page.locator('[data-subject="en"]').click();await button(page,'Class '+legacy.grade).click();
  await page.getByRole('button',{name:/Worksheets/}).click();
  await page.locator('.worksheet-list button').filter({hasText:legacy.title}).first().click();await feedback(page,'wrong');
  const labels=()=>page.locator('.worksheet-choices button').evaluateAll(nodes=>nodes.map(n=>n.textContent.replace(/^[✓✕]\s*/,'').trim()));
  const before=await labels();assert.equal(before.length,4);assert.ok(before.includes(task.options[task.correct]));
  await page.locator('.worksheet-choices button').first().click();
  await waitSave(legacyFile,p=>p.drafts[position].taps[0]===0);
  assert.deepEqual(await labels(),before,'restored extra choices do not move while answering');
  await page.locator('.worksheet-choices').getByRole('button',{name:task.options[task.correct],exact:true}).click();await feedback(page,'correct');
  await waitSave(legacyFile,p=>p.drafts[position].taps[0]===task.correct);
 });
 console.log('Four options, red/green accessible feedback, restart recovery, stable legacy worksheet indices, picture choices, binary formats, parent authoring, tablet layouts, and control icons passed.');
})().catch(e=>{console.error(e);process.exitCode=1});
