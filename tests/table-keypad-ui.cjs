const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const path = require('node:path');
const net = require('node:net');
const {spawn} = require('node:child_process');
const {chromium} = require(path.join(path.dirname(process.execPath), '../node_modules/playwright'));
const root = path.resolve(__dirname, '..');
const output = path.join(root, 'target', 'practice-review');
const button = (page, name) => page.getByRole('button', {name, exact:true});
async function port() {
 const server = net.createServer();
 await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
 const result = server.address().port;
 await new Promise(resolve => server.close(resolve)); return result;
}
async function run(profile, check) {
 const endpoint = 'http://127.0.0.1:' + await port();
 const processProfile = await fs.mkdtemp(path.join(profile, 'webview-'));
 const child = spawn(path.join(root, 'target/debug/saksham.exe'), [], {
  cwd:profile, windowsHide:true, stdio:'ignore',
  env:{...process.env, LOCALAPPDATA:profile, WEBVIEW2_USER_DATA_FOLDER:processProfile,
   WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:'--remote-debugging-port='+new URL(endpoint).port},
 });
 const closed = new Promise(resolve=>child.once('exit',resolve));
 let browser;
 try {
  for(let i=0;i<160;i++) {
   if(child.exitCode!==null) throw Error('Preview exited early');
   if(await fetch(endpoint+'/json/version').then(r=>r.ok,()=>false)) break;
   await new Promise(resolve=>setTimeout(resolve,250));
  }
  browser=await chromium.connectOverCDP(endpoint);
  const context=browser.contexts()[0];
  const page=context.pages()[0] || await context.waitForEvent('page');
  page.setDefaultTimeout(15000);
  await check(page);
 } finally {
  await browser?.close().catch(()=>{});
  if(child.exitCode===null) child.kill();
  await closed;
 }
}
(async()=>{
 await fs.mkdir(output,{recursive:true});
 const profile=await fs.mkdtemp(path.join(root,'target/table-keypad-'));
 const file=path.join(profile,'Saksham/learner-work/daily-exercises.json');
 let task;
 async function saved(predicate) {
  for(let i=0;i<80;i++) {
   const data=await fs.readFile(file,'utf8').then(JSON.parse).catch(()=>null);
   if(data&&predicate(data))return data;
   await new Promise(r=>setTimeout(r,100));
  }
  throw Error('Table draft was not saved');
 }
 await run(profile,async page=>{
  await button(page,'गणित').click(); await button(page,'English').click(); await button(page,'‹ Subjects').click();
  await button(page,'Daily exercise plans · रोज़ के अभ्यास').click();
  await button(page,'Class 2 · 60 days').click();
  await page.getByText('Choose a day · दिन चुनें',{exact:true}).click();
  for(let day=1;day<=60&&!task;day++) {
   await page.locator(`[data-day="${day}"]`).click();
   await page.getByRole('heading',{name:new RegExp(`^Day ${day} ·`)}).waitFor();
   task=await page.locator('[data-task-id^="lesson/math/table-10/"]').evaluateAll(nodes=>nodes[0]?.dataset.taskId);
  }
  assert.ok(task,'Scheduled ten times table exists');
  await page.locator('[data-daily-subject="math"] summary').click();
  await page.locator(`[data-task-id="${task}"]`).click();

  await page.getByLabel('10 × 1 =',{exact:true}).waitFor();
  assert.equal(await page.locator('.table-number-pad button').count(),11);
  assert.equal(await button(page,'Show keypad').count(),0);
  assert.equal(await button(page,'Hide keypad').count(),0);
  assert.equal(await button(page,'Next').isDisabled(),true);
  for(const viewport of [{width:800,height:900},{width:1280,height:900}]) {
   await page.setViewportSize(viewport);
   const pad=page.locator('.table-number-pad');
   await pad.scrollIntoViewIfNeeded();
   const box=await pad.boundingBox();
   assert.ok(box.x>=0&&box.x+box.width<=viewport.width);
   const buttons=await pad.locator('button').all();
   for(const b of buttons) {const r=await b.boundingBox();assert.ok(r.width>=48&&r.height>=48);}
   const first=await buttons[0].boundingBox(),third=await buttons[2].boundingBox(),fourth=await buttons[3].boundingBox();
   assert.ok(Math.abs(first.y-third.y)<2&&fourth.y>first.y,'Three-column number pad');
   await page.screenshot({path:path.join(output,`table-number-pad-${viewport.width}.png`),fullPage:true});
  }
  const pad=page.locator('.table-number-pad');
  await pad.getByRole('button',{name:'9',exact:true}).click();
  await button(page,'Check').click();
  await page.locator('.table-answer-entry .incorrect').waitFor();
  assert.equal(await page.getByLabel('10 × 1 =',{exact:true}).inputValue(),'9','Wrong answer retained');
  await pad.getByRole('button',{name:'Backspace',exact:true}).click();
  await pad.getByRole('button',{name:'1',exact:true}).click();
  await pad.getByRole('button',{name:'0',exact:true}).click();
  await button(page,'Check').click();
  await page.locator('.table-answer-entry .correct').waitFor();
  await saved(p=>p.answers[task]?.table_entry.correct[0]);
  assert.equal(await page.getByLabel('10 × 1 =',{exact:true}).count(),1,'No automatic advance');
  await button(page,'Next').click();
  await page.getByLabel('10 × 2 =',{exact:true}).fill('2');
  await saved(p=>p.answers[task]?.table_entry.index===1&&p.answers[task].table_entry.answers[1]==='2');
  await button(page,'Take a break · थोड़ा आराम').click();
  await saved(p=>p.paused);
 });
 await run(profile,async page=>{

  await button(page,'Daily exercise plans · रोज़ के अभ्यास').click();
  await button(page,'Continue · जारी रखें').click();
  const input=page.getByLabel('10 × 2 =',{exact:true});
  await input.waitFor();assert.equal(await input.inputValue(),'2');
  await button(page,'Lock exercise').click();
  for(let fact=2;fact<=10;fact++) {
   const field=page.getByLabel(`10 × ${fact} =`,{exact:true});
   await field.fill(fact===2?'२०':String(fact*10));
   await button(page,'Check').click();
   await page.locator('.table-answer-entry .correct').waitFor();
   if(fact<10)await button(page,'Next').click();
  }
  assert.equal(await button(page,'Next').isDisabled(),true,'Final advance respects exercise lock');
  await saved(p=>p.answers[task]?.table_entry.correct.every(Boolean)&&!p.completed.includes(task));
  await button(page,'Unlock exercise').click();
  await button(page,'Next').click();
  await saved(p=>p.completed.includes(task));
 });
 console.log('Verified single-fact daily table, visible touch pad, wrong/retry feedback, explicit next, Hindi digits, restart recovery and final lock.');
})().catch(error=>{console.error(error);process.exitCode=1;});




