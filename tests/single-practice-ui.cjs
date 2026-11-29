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
 const profile=await fs.mkdtemp(path.join(root,'target/single-practice-ui-'));
 const directory=path.join(profile,'Saksham/learner-work');
 let english,hindi,rough,otherRough,mathTask;
 await run(profile,async page=>{
  await page.locator('[data-subject="en"]').click();
  await page.getByRole('button',{name:/Tracing Practice/}).click();
  await button(page,'Capital letters A–Z').click();
  const picker=page.locator('.tracing-practice select');
  await picker.waitFor();
  assert.equal(await picker.locator('option').count(),26);
  await picker.selectOption({label:'M'});
  await ink(page,'#practice-trace-ink canvas');await ink(page,'#practice-trace-ink canvas',1);
  english=path.join(directory,'trace-en-2-letter-M.json');
  await waitSave(english,data=>data[0]?.length===1&&data[1]?.length===1);
  await button(page,'Lock exercise').first().click();
  await page.waitForFunction(()=>document.querySelector('.tracing-practice select')?.disabled);
  assert.equal(await picker.isDisabled(),true);assert.equal(await button(page,'Next').isDisabled(),true);
  await button(page,'Unlock exercise').first().click();
  await button(page,'Next').click();
  await page.waitForFunction(()=>document.querySelector('.tracing-practice select')?.value==='13');
  assert.equal(await picker.inputValue(),'13');
  await ink(page,'#practice-trace-ink canvas');
  await waitSave(path.join(directory,'trace-en-2-letter-N.json'),data=>data[0]?.length===1&&!data[1]?.length);
  await button(page,'Previous').click();
  await waitSave(english,data=>data[0]?.length===1&&data[1]?.length===1);
  await button(page,'‹ All tracing practice').click();
  await button(page,'Small letters a–z').click();await picker.selectOption({label:'l'});
  assert.equal(await picker.locator('option').count(),26);
  await back(page);await button(page,'Class 1').click();
  await page.getByRole('button',{name:/Tracing Practice/}).click();await button(page,'Capital letters A–Z').click();
  await picker.waitFor();
  assert.equal(await picker.locator('option').count(),26);
  await back(page);await back(page);
  await page.locator('[data-subject="hi"]').click();
  await page.getByRole('button',{name:/बिंदियों पर लिखो/}).click();
  await button(page,'एक अक्षर').click();
  await page.locator('.tracing-practice select').waitFor();
  assert.ok(await page.locator('.tracing-practice select option').count()>45);
  await page.locator('.tracing-practice select').selectOption({label:'ऋ'});
  await button(page,'‹ सभी लिखाई अभ्यास').click();await button(page,'एक बारहखड़ी').click();
  const consonant=page.locator('.tracing-practice select').nth(0),form=page.locator('.tracing-practice select').nth(1);
  await consonant.selectOption({label:'क'});await form.selectOption({label:'कै'});
  assert.equal(await form.locator('option').count(),12);
  await ink(page,'#practice-trace-ink canvas');
  hindi=path.join(directory,'trace-hi-2-barakhadi-क-7.json');await waitSave(hindi,anyInk);
  await consonant.selectOption({label:'ख'});
  await page.waitForFunction(()=>document.querySelectorAll('.tracing-practice select')[1]?.value==='0');
  assert.equal(await form.inputValue(),'0');
  await consonant.selectOption({label:'क'});await form.selectOption({label:'कै'});
  await waitSave(hindi,anyInk);
  await back(page);await back(page);

  await button(page,'Daily exercise plans · रोज़ के अभ्यास').click();
  await page.locator('[data-daily-subject="math"] summary').click();
  const tasks=page.locator('[data-daily-subject="math"] [data-task-id]');
  mathTask=await tasks.first().getAttribute('data-task-id');
  await tasks.first().click();
  const scratch=page.locator('.embedded-rough');assert.equal(await scratch.getAttribute('open'),null);
  await scratch.locator('summary').click();await ink(page,'#exercise-rough-ink canvas');
  rough=path.join(directory,'rough-exercise-'+createHash('sha256').update('daily-'+mathTask).digest('hex')+'.json');
  await waitSave(rough,anyInk);
  const daily=path.join(directory,'daily-exercises.json');
  const progress=await waitSave(daily,p=>p.active===mathTask);assert.ok(!progress.completed.includes(mathTask),'rough work does not complete answers');
  await scratch.locator('summary').click();await scratch.locator('summary').click();await ink(page,'#exercise-rough-ink canvas');
  await waitSave(rough,data=>data[0]?.length===2);
  await button(page,'Back to day · दिन पर लौटें').click();
  if(!await tasks.nth(1).isVisible())await page.locator('[data-daily-subject="math"] summary').click();
  const other=await tasks.nth(1).getAttribute('data-task-id');await tasks.nth(1).click();
  await page.locator('.embedded-rough summary').click();await ink(page,'#exercise-rough-ink canvas');
  otherRough=path.join(directory,'rough-exercise-'+createHash('sha256').update('daily-'+other).digest('hex')+'.json');
  await waitSave(otherRough,data=>data[0]?.length===1);
  await button(page,'Class 1 · 30 days').click();
  if(await button(page,'Back to day · दिन पर लौटें').count())await button(page,'Back to day · दिन पर लौटें').click();
  if(!await page.locator(`[data-task-id="${mathTask}"]`).isVisible())await page.locator('[data-daily-subject="math"] summary').click();
  await page.locator(`[data-task-id="${mathTask}"]`).click();
  await page.locator('.embedded-rough summary').click();await ink(page,'#exercise-rough-ink canvas');
  await waitSave(rough,data=>data[0]?.length===3);
 });
 await run(profile,async page=>{
  await page.locator('[data-subject="en"]').click();await page.getByRole('button',{name:/Tracing Practice/}).click();await button(page,'Capital letters A–Z').click();
  await page.locator('.tracing-practice select').selectOption({label:'M'});await ink(page,'#practice-trace-ink canvas');
  await waitSave(english,data=>data[0]?.length===2&&data[1]?.length===1);
  await back(page);await back(page);await button(page,'Daily exercise plans · रोज़ के अभ्यास').click();
  await page.locator('.embedded-rough summary').click();await ink(page,'#exercise-rough-ink canvas');
  await waitSave(rough,data=>data[0]?.length===4);
  await waitSave(otherRough,data=>data[0]?.length===1);
 });
 console.log('Single-letter practice, barahkhadi selection, locking, independent saves, rough-work isolation, cross-plan sharing, and restart recovery passed.');
})().catch(e=>{console.error(e);process.exitCode=1});
