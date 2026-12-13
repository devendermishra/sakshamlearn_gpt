const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const path = require('node:path');
const net = require('node:net');
const {spawn} = require('node:child_process');
const {chromium} = require(path.join(process.env.USERPROFILE, '.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright'));
const root = path.resolve(__dirname, '..');
const output = path.join(root, 'target/daily-exercises-review');
const button = (page, name) => page.getByRole('button', {name, exact:true});
async function run(profile, check) {
 const server=net.createServer();
 await new Promise(r=>server.listen(0,'127.0.0.1',r));
 const port=server.address().port;
 await new Promise(r=>server.close(r));
 const endpoint='http://127.0.0.1:'+port;
 const webview=await fs.mkdtemp(path.join(profile,'webview-'));
 const child=spawn(path.join(root,'target/debug/saksham.exe'),[],{cwd:profile,windowsHide:true,stdio:'ignore',env:{...process.env,LOCALAPPDATA:profile,WEBVIEW2_USER_DATA_FOLDER:webview,WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:'--remote-debugging-port='+port}});
 const closed=new Promise(r=>child.once('exit',r));
 let browser;
 try {
  for(let i=0;i<160;i++) {
   if(child.exitCode!==null) throw Error('Preview exited early');
   if(await fetch(endpoint+'/json/version').then(r=>r.ok,()=>false)) break;
   await new Promise(r=>setTimeout(r,250));
  }
  browser=await chromium.connectOverCDP(endpoint);
  const context=browser.contexts()[0];
  const page=context.pages()[0]||await context.waitForEvent('page');
  page.setDefaultTimeout(15000);
  await button(page,'Daily exercise plans · रोज़ के अभ्यास').waitFor();
  // Block internet access while retaining the desktop shell's loopback IPC.
  await context.route('**/*', route=>{
   const url=new URL(route.request().url());
   const local=url.hostname==='dioxus.index.html'||url.hostname==='localhost'||url.hostname==='127.0.0.1'||url.hostname.endsWith('.localhost');
   return /^https?:$/.test(url.protocol)&&!local ? route.abort() : route.continue();
  });
  try { await check(page); }
  catch(error) {
   await page.screenshot({path:path.join(output,'failure.png'),fullPage:true}).catch(()=>{});
   console.error((await page.locator('body').innerText()).slice(0,5000));
   throw error;
  }
 } finally {
  await browser?.close().catch(()=>{});
  if(child.exitCode===null) child.kill();
  await closed;
 }
}
async function waitSave(file,predicate) {
 for(let i=0;i<80;i++) {
  const data=await fs.readFile(file,'utf8').then(JSON.parse,()=>null);
  if(data&&predicate(data)) return data;
  await new Promise(r=>setTimeout(r,100));
 }
 throw Error('Expected saved daily work: '+file);
}
const open=async page=>{
 await button(page,'Daily exercise plans · रोज़ के अभ्यास').click();
 await page.getByRole('heading',{name:'Daily exercise plans · रोज़ के अभ्यास',exact:true}).waitFor();
};
(async()=>{
 await fs.mkdir(output,{recursive:true});
 const profile=await fs.mkdtemp(path.join(root,'target/daily-exercises-ui-'));
 const file=path.join(profile,'Saksham/learner-work/daily-exercises.json');
 await fs.mkdir(path.join(profile,'Saksham'),{recursive:true});
 await fs.writeFile(path.join(profile,'Saksham/progress.json'),JSON.stringify({math_language:'English'}));
 const reading='lesson/en/en1-read-only-01/0/read';
 const hindi='lesson/hi/hi1-read-only-01/0/read';
 const overview=async page=>{const b=button(page,'Back to day · दिन पर लौटें');if(await b.count())await b.click();};
 const choose=async(page,subject,id)=>{
  const section=page.locator(`[data-daily-subject="${subject}"]`);
  if(!await page.locator(`[data-task-id="${id}"]`).isVisible()) await section.locator('summary').click();
  await page.locator(`[data-task-id="${id}"]`).click();
 };
 let basicId,mathId;
 await run(profile,async page=>{
  assert.equal(await page.getByRole('option',{name:'Class 2',exact:true}).count(),0);
  await open(page);
  assert.equal(await page.locator('[data-daily-subject]').count(),4);
  assert.equal(await button(page,'Combined · 60 days').count(),0);
  assert.equal(await button(page,'Class 2 · 60 days').count(),0);
  for(const [label,count] of [['Class 1 · 30 days',30],['Class 1 · 60 days',60]]) {
   await button(page,label).click();
   await page.waitForFunction(expected=>document.querySelectorAll('[data-day]').length===expected,count);
   if(!await page.locator('[data-day="1"]').isVisible())await page.getByText('Choose a day · दिन चुनें',{exact:true}).click();
   assert.equal(await page.locator('[data-day]').count(),count);
   await page.locator(`[data-day="${count}"]`).click();
   await page.getByRole('heading',{name:new RegExp(`^Day ${count} ·.*Class 1$`)}).waitFor();
   await page.locator('[data-day="1"]').click();
  }
  await choose(page,'en',reading);
  await page.locator('.reading-only').waitFor();
  assert.ok(await page.locator('.reading-only .learning-text').evaluate(el=>parseFloat(getComputedStyle(el).fontSize)>=28));
  assert.equal(await page.locator('.reading-only').count(),1);
  assert.equal(await page.locator('.answers button, canvas').count(),0);
  await button(page,'Lock exercise').click();await page.waitForFunction(()=>document.querySelector('.reading-only button')?.disabled);assert.ok(await button(page,'Mark done').isDisabled());
  await button(page,'Unlock exercise').click();
  await page.waitForFunction(()=>document.querySelector('.reading-only button')?.disabled===false);
  for(const width of [1280,1024,800]) {
   await page.setViewportSize({width,height:800});
   assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
   await page.screenshot({path:path.join(output,`reading-${width}.png`),fullPage:true});
  }
  await button(page,'Mark done').click();
  const saved=await waitSave(file,p=>p.completed.includes(reading));
  const evidence=Object.values(saved.lessons.evidence.attempts).filter(a=>a.exercise_id.includes('en1-read-only-01'));
  assert.equal(evidence.length,1);assert.equal(evidence[0].correct,null);assert.equal(evidence[0].mode,'Reading');
  await overview(page);await button(page,'Class 1 · 30 days').click();
  await page.locator('[data-daily-subject="en"] summary').click();
  assert.ok((await page.locator(`[data-task-id="${reading}"]`).innerText()).includes('✓'));
  await choose(page,'hi',hindi);await page.locator('.reading-only').waitFor();
  assert.equal(await page.locator('.reading-only').getAttribute('lang'),'hi');
  await button(page,'पूरा किया').click();await waitSave(file,p=>p.completed.includes(hindi));
  await overview(page);await button(page,'Class 1 · 60 days').click();
  const section=page.locator('[data-daily-subject="basic"]');
  await section.getByRole('button',{name:'Start / Resume · शुरू / जारी',exact:true}).click();
  const canvas=page.locator('#pencil-workspace canvas');await canvas.scrollIntoViewIfNeeded();const box=await canvas.boundingBox();
  await page.mouse.move(box.x+40,box.y+40);await page.mouse.down();await page.mouse.move(box.x+110,box.y+65,{steps:10});await page.mouse.up();
  const ink=await waitSave(file,p=>p.active&&p.pencil[p.active]?.length);basicId=ink.active;
  await button(page,'Take a break · थोड़ा आराम').click();await waitSave(file,p=>p.paused);
 });
 await run(profile,async page=>{
  await open(page);await button(page,'Continue · जारी रखें').click();
  await page.locator('#pencil-workspace canvas').waitFor();
  await button(page,'Mark complete · पूरा चिह्नित करें').click();await waitSave(file,p=>p.completed.includes(basicId));
  await overview(page);
  const math=page.locator('[data-daily-subject="math"]');await math.locator('summary').click();
  mathId=await math.locator('[data-task-id^="lesson/math/numbers-1-3/"]').first().getAttribute('data-task-id');
  await page.locator(`[data-task-id="${mathId}"]`).click();
  await page.locator('.answers').getByRole('button',{name:'2',exact:true}).click();
  await waitSave(file,p=>p.answers[mathId]?.correction_required);assert.ok(await button(page,'Next').isDisabled());
  await button(page,'Take a break · थोड़ा आराम').click();await waitSave(file,p=>p.paused);
 });
 await run(profile,async page=>{
  await open(page);await button(page,'Continue · जारी रखें').click();
  assert.ok(await button(page,'Next').isDisabled());
  await page.locator('.answers').getByRole('button',{name:'1',exact:true}).click();await button(page,'Next').click();
  await waitSave(file,p=>p.completed.includes(mathId));
  await overview(page);await choose(page,'en',reading);await button(page,'Mark done').click();
  const p=await waitSave(file,p=>p.completed.includes(reading));assert.equal(p.completed.filter(id=>id===reading).length,1);
 });
 // Version 2 Class 2 navigation is archived; Class 1 work and ink survive migration.
 const old=JSON.parse(await fs.readFile(file,'utf8'));old.version=2;old.selected_plan='class2';old.active='lesson/en/en2-old/0/read';old.completed.push(old.active);
 const original=JSON.stringify(old);await fs.writeFile(file,original);
 await run(profile,async page=>{await open(page);await page.locator('.daily-pane').waitFor();});
 const migrated=JSON.parse(await fs.readFile(file,'utf8'));assert.equal(migrated.version,3);assert.equal(migrated.selected_plan,'combined');
 assert.ok(migrated.completed.includes(reading));assert.ok(migrated.legacy.completed.includes('lesson/en/en2-old/0/read'));assert.ok(migrated.pencil[basicId].length);
 assert.equal(await fs.readFile(file.replace(/\.json$/,'.v2.backup.json'),'utf8'),original);
 const normal=await fs.readFile(path.join(profile,'Saksham/progress.json'),'utf8').then(JSON.parse,()=>({finished:[]}));assert.equal(normal.finished.length,0);
 const corrupt=await fs.mkdtemp(path.join(root,'target/daily-exercises-corrupt-'));const corruptFile=path.join(corrupt,'Saksham/learner-work/daily-exercises.json');
 await fs.mkdir(path.dirname(corruptFile),{recursive:true});await fs.writeFile(corruptFile,'{broken');
 await run(corrupt,async page=>{await open(page);await page.getByRole('alert').filter({hasText:'Saved practice could not be opened.'}).waitFor();});
 assert.equal(await fs.readFile(corruptFile,'utf8'),'{broken');
 const standalone=await fs.mkdtemp(path.join(root,'target/reading-only-standalone-'));
 for(let attempt=0;attempt<2;attempt++) await run(standalone,async page=>{
  await page.locator('[data-subject="en"]').click();await button(page,'Read and understand').click();
  await page.getByRole('button',{name:/^Reading only · 01/}).click();await page.locator('.reading-only').waitFor();
  assert.equal(await page.locator('.answers button,canvas').count(),0);
  await button(page,'Mark done').click();await page.getByRole('heading',{name:'Practice complete',exact:true}).waitFor();
  const saved=await waitSave(path.join(standalone,'Saksham/progress.json'),p=>p.finished.includes('en/en1-read-only-01'));
  assert.equal(saved.finished.length,1);assert.ok(!saved.reviews['en/en1-read-only-01']);
 });
 console.log('Class 1 daily plans, reading, locking, handwriting, restart, correction and migration passed. '+output);
})().catch(e=>{console.error(e);process.exitCode=1;});
