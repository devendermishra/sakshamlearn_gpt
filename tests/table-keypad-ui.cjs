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
  try { await check(page); } catch(error) { console.error((await page.locator('body').innerText()).slice(-6500)); throw error; }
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

  const choices=page.locator('.table-answer-choices');
  await choices.waitFor();
  assert.equal(await choices.locator('button').count(),5);
  assert.equal(await page.locator('.table-number-pad').count(),0);
  assert.equal(await page.locator('.table-answer-entry input').count(),0);
  assert.equal(await button(page,'Check').count(),0);
  assert.equal(await button(page,'Next').isDisabled(),true);
  for(const viewport of [{width:360,height:800},{width:800,height:900},{width:1280,height:900}]) {
   await page.setViewportSize(viewport);
   await choices.scrollIntoViewIfNeeded();
   const box=await choices.boundingBox();
   assert.ok(box.x>=0&&box.x+box.width<=viewport.width);
   for(const b of await choices.locator('button').all()) {
    const r=await b.boundingBox();assert.ok(r.width>=48&&r.height>=48);
   }
   await page.screenshot({path:path.join(output,`table-five-choices-${viewport.width}.png`),fullPage:true});
  }
  const labels=await choices.locator('button').allTextContents();
  const wrong=labels.find(label=>label.trim()!=='10').trim();
  await choices.getByRole('button',{name:wrong,exact:true}).click();
  await page.locator('.table-answer-entry .incorrect').waitFor();
  assert.equal(await button(page,'Next').isDisabled(),true);
  await saved(p=>p.answers[task]?.table_entry.wrong&&p.corrections.includes(task));
  await choices.getByRole('button',{name:'10',exact:true}).click();
  await page.locator('.table-answer-entry .correct').waitFor();
  await saved(p=>p.answers[task]?.table_entry.correct[0]);
  assert.match(await page.locator('.table-fact-equation').innerText(),/10 × 1 = 10/);
  await button(page,'Next').click();
  await page.getByText('10 × 2 = ?',{exact:true}).waitFor();
  const second=await choices.locator('button').allTextContents();
  const wrongSecond=second.find(label=>label.trim()!=='20').trim();
  await choices.getByRole('button',{name:wrongSecond,exact:true}).click();
  await saved(p=>p.answers[task]?.table_entry.index===1&&p.answers[task].table_entry.wrong);
  globalThis.secondChoices=second;
  await button(page,'Take a break · थोड़ा आराम').click();
  await saved(p=>p.paused);
 });
 await run(profile,async page=>{

  await button(page,'Daily exercise plans · रोज़ के अभ्यास').click();
  await button(page,'Continue · जारी रखें').click();
  const choices=page.locator('.table-answer-choices');
  await choices.waitFor();
  assert.match(await page.locator('.table-fact-equation').innerText(),/10 × 2 =/);
  assert.deepEqual((await choices.locator('button').allTextContents()).map(s=>s.replace(' ✕','')),globalThis.secondChoices);
  assert.equal(await button(page,'Next').isDisabled(),true,'Wrong answer survives restart');
  await button(page,'Lock exercise').click();
  for(let fact=2;fact<=10;fact++) {
   await page.waitForFunction(fact=>document.querySelector('.table-fact-equation')?.textContent.startsWith(`10 × ${fact} =`),fact);
   console.log('Checking fact',fact);
   await choices.getByRole('button',{name:String(fact*10),exact:true}).click();
   await page.locator('.table-answer-entry .correct').waitFor();
   if(fact<10)await button(page,'Next').click();
  }
  assert.equal(await button(page,'Next').isDisabled(),true,'Final advance respects exercise lock');
  await saved(p=>p.answers[task]?.table_entry.correct.every(Boolean)&&!p.completed.includes(task));
  await button(page,'Unlock exercise').click();
  await button(page,'Next').click();
  await saved(p=>p.completed.includes(task));
 });
 console.log('Verified five large daily table choices, immediate checking, wrong/retry feedback, explicit next, restart recovery and final lock.');
})().catch(error=>{console.error(error);process.exitCode=1;});




