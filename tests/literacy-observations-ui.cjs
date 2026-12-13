const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const path = require('node:path');
const net = require('node:net');
const {spawn} = require('node:child_process');
const {chromium} = require(path.join(path.dirname(process.execPath), '../node_modules/playwright'));
const root = path.resolve(__dirname, '..');
const output = path.join(root, 'target/literacy-observations-review');
const button = (page, name) => page.getByRole('button', {name, exact:true});
async function run(profile, check) {
 const server = net.createServer();
 await new Promise(r=>server.listen(0,'127.0.0.1',r));
 const port=server.address().port;
 await new Promise(r=>server.close(r));
 const endpoint='http://127.0.0.1:'+port;
 const child=spawn(path.join(root,'target/debug/saksham.exe'),[],{cwd:profile,windowsHide:true,stdio:['ignore','pipe','pipe'],
  env:{...process.env,LOCALAPPDATA:profile,WEBVIEW2_USER_DATA_FOLDER:await fs.mkdtemp(path.join(profile,'webview-')),
   WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:'--remote-debugging-port='+port}});
 let browser;
 let log=''; const append=d=>{log=(log+d).slice(-200000);}; child.stdout.on('data',append);child.stderr.on('data',append);
 child.once('exit',(code,signal)=>{ log+=`\nExit: ${code}, signal: ${signal}\n`; });
 const closed=new Promise(r=>child.once('exit',r));
 try {
  for(let i=0;i<160;i++) {
   if(child.exitCode!==null) throw Error('Preview exited early');
   if(await fetch(endpoint+'/json/version').then(r=>r.ok,()=>false)) break;
   await new Promise(r=>setTimeout(r,250));
  }
  browser=await chromium.connectOverCDP(endpoint);
  const page=browser.contexts()[0].pages()[0];
  page.setDefaultTimeout(15000);
  await page.setViewportSize({width:1280,height:800});
  await page.locator('[data-subject="en"]').waitFor({timeout:60000});
  try { await check(page); } catch(e) {
   await page.screenshot({path:path.join(output,'failure.png'),fullPage:true}).catch(()=>{});
  console.error(await page.locator('main').innerText().catch(()=>'')); throw e;
  }
 } finally { await browser?.close().catch(()=>{}); if(child.exitCode===null) child.kill(); await closed; await fs.writeFile(path.join(profile,'preview.log'),log); if(log.includes('panicked')) console.error(log); }
}
async function read(file) {return JSON.parse(await fs.readFile(file,'utf8'));}
async function waitSaved(file,predicate) {
 for(let i=0;i<60;i++) {const data=await read(file).catch(()=>null); if(data && predicate(data)) return data; await new Promise(r=>setTimeout(r,100));}
 throw Error('Expected saved data: '+file);
}
async function home(page) {
 const subject=page.getByRole('button',{name:/^⌂ /});
 if(await subject.count()) await subject.click();
 await page.getByRole('button',{name:/^‹ Subjects$|^‹ विषय$/}).click();
 await page.getByRole('heading',{name:'अपना विषय चुनो',exact:true}).waitFor();
}
async function penStroke(page) {
 const canvas=page.locator('#paragraph-copy-ink canvas').first(); await canvas.scrollIntoViewIfNeeded();
 const b=await canvas.boundingBox();
 await page.mouse.move(b.x+b.width*.1,b.y+b.height*.35);
 await page.mouse.down();
 await page.mouse.move(b.x+b.width*.3,b.y+b.height*.35,{steps:12});
 await page.mouse.up();
}
async function unlock(page,pin='1234') {await page.locator('input[type=password]').fill(pin); await button(page,'Unlock').click();}
(async()=>{
 await fs.mkdir(output,{recursive:true});
 const profile=await fs.mkdtemp(path.join(root,'target/literacy-observations-ui-'));
 const folder=path.join(profile,'Saksham/learner-work');
 const observations=path.join(folder,'aba-observations.json');
 await run(profile,async page=>{
  for(const [subject,reading,mark,foundation,handwriting,paragraph] of [
   ['hi','केवल पढ़ना','पढ़ लिया चिह्नित करें','कक्षा 1 की नींव','वाक्य और अनुच्छेद की लिखाई','हमारा बगीचा'],
   ['en','Reading only','Mark read','Class 1 foundations','Sentence and paragraph handwriting','Our garden']]) {
   await page.locator(`[data-subject="${subject}"]`).click();
   await button(page,reading).click();
   await page.waitForFunction(()=>document.querySelectorAll('[data-reading-only] select option').length===18);
   assert.equal(await page.locator('[data-reading-only] select option').count(),18);
   assert.equal(await page.locator('[data-reading-only] canvas,[data-reading-only] input').count(),0);
   await button(page,mark).click();
   await waitSaved(path.join(folder,`reading-only-${subject}.json`),p=>p.completed.includes('school-morning'));
   await button(page,foundation).click();
   await page.waitForFunction(()=>document.querySelectorAll('[data-reading-only] select option').length===6);
   assert.equal(await page.locator('[data-reading-only] select option').count(),6);
   await page.screenshot({path:path.join(output,`reading-${subject}.png`),fullPage:true});
   assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'Reading page must fit tablet width');
   await page.locator('header button').first().click();
   await button(page,handwriting).click();
   await button(page,paragraph).click();
   await page.locator('#paragraph-copy-ink canvas').first().waitFor();
   await penStroke(page);
   await waitSaved(path.join(folder,`paragraph-${subject}-2-copy-garden.json`),p=>p.some(row=>row.length));
   await page.screenshot({path:path.join(output,`paragraph-${subject}.png`),fullPage:true});
   await home(page);
  }
  await page.locator('[data-subject="aba"]').click();
  await button(page,'Behaviour observations').click();
  assert.equal(await page.locator('[data-observation-private]').count(),0);
  await unlock(page);
  await page.getByLabel('Behaviour',{exact:true}).selectOption('hand-flapping');
  await page.getByLabel('Date and time (IST)',{exact:true}).fill('2026-12-12T09:30');
  await page.getByLabel('Duration (seconds, optional)',{exact:true}).fill('12');
  await page.getByLabel('Context',{exact:true}).fill('During a story');
  await button(page,'Save event').click();
  const saved=await waitSaved(observations,p=>p.events.length===1);
  await button(page,'Edit event').click();
  await page.getByLabel('Notes',{exact:true}).fill('Observed calmly');
  await button(page,'Save event').click();
  await waitSaved(observations,p=>p.events[0].notes==='Observed calmly' && p.events[0].id===saved.events[0].id);
  await page.getByLabel('Date filter',{exact:true}).fill('2026-12-12');
  assert.match(await page.locator('.observation-log').innerText(),/2026-12-12: 1/);
  await page.screenshot({path:path.join(output,'observations.png'),fullPage:true});
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'Observation page must fit tablet width');
  await page.evaluate(()=>window.dispatchEvent(new Event('saksham:pause')));
  await page.locator('input[type=password]').waitFor();
  assert.equal(await page.locator('[data-observation-private]').count(),0);
  await unlock(page,'9999');
  await page.getByRole('alert').filter({hasText:'Incorrect PIN.'}).waitFor();
  await unlock(page);
  await button(page,'Calendar').click();await button(page,'Behaviour observations').click();
  assert.equal(await page.locator('[data-observation-private]').count(),0);
 });
 await run(profile,async page=>{
  await page.locator('[data-subject="en"]').click(); await button(page,'Reading only').click();
  assert.equal(await page.locator('[data-reading-only] select').inputValue(),'0');
  await home(page); await page.locator('[data-subject="en"]').click();
  await button(page,'Sentence and paragraph handwriting').click(); await button(page,'Our garden').click();
  await page.locator('#paragraph-copy-ink canvas').first().waitFor();
  const ink=await read(path.join(folder,'paragraph-en-2-copy-garden.json')); assert.ok(ink.some(row=>row.length));
  await page.waitForFunction(()=>{const c=document.querySelector('#paragraph-copy-ink canvas');return c && c.getContext('2d').getImageData(0,0,c.width,c.height).data.some((v,i)=>i%4===3 && v>0);});
  await home(page);await page.locator('[data-subject="aba"]').click();await button(page,'Behaviour observations').click();await unlock(page);
  await page.getByText('Observed calmly',{exact:false}).waitFor();
  await button(page,'Delete event').click(); await button(page,'Keep event').click(); assert.equal((await read(observations)).events.length,1);
  await button(page,'Delete event').click(); await button(page,'Confirm delete').click();await waitSaved(observations,p=>p.events.length===0);
  await button(page,'हिंदी').click();
  await page.getByRole('heading',{name:'व्यवहार अवलोकन',exact:true}).waitFor();
  await page.screenshot({path:path.join(output,'observations-hi.png'),fullPage:true});
 });
 // Unreadable files must display errors rather than overwrite saved data.
 await fs.writeFile(path.join(folder,'reading-only-en.json'),'broken');
 await fs.writeFile(path.join(folder,'paragraph-en-2-copy-garden.json'),'broken');
 await fs.writeFile(observations,'broken');
 await run(profile,async page=>{
  await page.locator('[data-subject="en"]').click(); await button(page,'Reading only').click();
  await page.getByRole('alert').filter({hasText:'could not be opened'}).waitFor();
  assert.equal(await page.locator('[data-reading-only] select').count(),0);
  await page.locator('header button').first().click();
  await button(page,'Sentence and paragraph handwriting').click(); await button(page,'Our garden').click();
  await page.getByRole('alert').filter({hasText:'Saved handwriting could not be opened'}).waitFor();
  assert.equal(await page.locator('#paragraph-copy-ink').count(),0);
  await home(page);await page.locator('[data-subject="aba"]').click();
  await button(page,'English').click(); await button(page,'Behaviour observations').click(); await unlock(page);
  await page.getByRole('alert').filter({hasText:'Saved observations could not be opened'}).waitFor();
 });
 assert.equal(await fs.readFile(observations,'utf8'),'broken');
 const failureProfile=await fs.mkdtemp(path.join(root,'target/literacy-save-failures-'));
 const failureFolder=path.join(failureProfile,'Saksham/learner-work');
 await run(failureProfile,async page=>{
  await page.locator('[data-subject="en"]').click(); await button(page,'Reading only').click();
  await page.locator('[data-reading-only] select').waitFor();
  const readingFile=path.join(failureFolder,'reading-only-en.json');
  await fs.mkdir(readingFile,{recursive:true}); await button(page,'Mark read').click();
  await page.getByRole('alert').filter({hasText:'Reading progress could not be saved'}).waitFor();
  await fs.rmdir(readingFile); await button(page,'Mark read').click();
  await waitSaved(readingFile,p=>p.completed.includes('school-morning'));
  await page.locator('header button').first().click();await button(page,'Sentence and paragraph handwriting').click();await button(page,'Our garden').click();
  await page.locator('#paragraph-copy-ink canvas').first().waitFor();
  const paragraphFile=path.join(failureFolder,'paragraph-en-2-copy-garden.json');
  await fs.mkdir(paragraphFile);await penStroke(page);
  await page.getByRole('alert').filter({hasText:'Handwriting could not be saved'}).waitFor();
  await fs.rmdir(paragraphFile);await button(page,'Try saving again').click();await waitSaved(paragraphFile,p=>p.some(row=>row.length));
  await home(page);await page.locator('[data-subject="aba"]').click();await button(page,'Behaviour observations').click();await unlock(page);
  await page.getByLabel('Behaviour',{exact:true}).selectOption('custom');await page.getByLabel('Behaviour name',{exact:true}).fill('Rocking');
  const eventsFile=path.join(failureFolder,'aba-observations.json');await fs.mkdir(eventsFile);
  await button(page,'Save event').click();await page.getByRole('alert').filter({hasText:'Observations could not be saved'}).waitFor();
  assert.equal(await page.getByLabel('Behaviour name',{exact:true}).inputValue(),'Rocking');
  await fs.rmdir(eventsFile);await button(page,'Save event').click();await waitSaved(eventsFile,p=>p.events.length===1 && p.events[0].custom_name==='Rocking');
 });
 console.log('Literacy and observation UI checks passed. Screenshots: '+output);
})().catch(e=>{console.error(e);process.exitCode=1;});
