const assert=require('node:assert/strict');
const fs=require('node:fs/promises');
const path=require('node:path');
const net=require('node:net');
const {spawn}=require('node:child_process');
const {chromium}=require(path.join(process.env.USERPROFILE,'.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright'));
const root=path.resolve(__dirname,'..'),output=path.join(root,'target/branding-review');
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

(async()=>{
 await fs.mkdir(output,{recursive:true});
 const profile=await fs.mkdtemp(path.join(root,'target/branding-ui-'));
 await run(profile,async page=>{
  await page.context().route('**/*',route=>{
   const url=new URL(route.request().url());
   const local=['dioxus.index.html','127.0.0.1','localhost'].includes(url.hostname)||url.hostname.endsWith('.localhost');
   return /^https?:$/.test(url.protocol)&&!local?route.abort():route.continue();
  });
  await page.waitForFunction(()=>document.querySelector('.app-brand img')?.naturalWidth>0);
  assert.equal(await page.locator('.app-brand').getAttribute('aria-label'),'सक्षम · कक्षा 1');
  assert.equal((await page.locator('.app-class-badge').innerText()).trim(),'कक्षा 1');
  for(const width of [1280,1024,800]) {
   await page.setViewportSize({width,height:800});
   assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
   await page.screenshot({path:path.join(output,`home-${width}.png`),fullPage:true});
  }
  await page.locator('[data-subject="en"]').click();
  await page.waitForFunction(()=>document.querySelector('.app-class-badge')?.textContent==='Class 1');
  assert.equal((await page.locator('.app-brand strong').innerText()).trim(),'Saksham');
  assert.equal(await page.locator('.app-brand img').getAttribute('src').then(s=>s.startsWith('data:image/png;base64,')),true);
  await page.screenshot({path:path.join(output,'english-800.png'),fullPage:true});
  await page.locator('header > button').first().click();
  await button(page,'Daily exercise plans · रोज़ के अभ्यास').click();
  await page.locator('.daily-pane').waitFor();
  assert.equal(await page.locator('.app-brand').count(),1);
  await page.screenshot({path:path.join(output,'daily-800.png'),fullPage:true});
 });
 const icon=await fs.readFile(path.join(root,'assets/saksham-icon.png'),'base64');
 const vector=await fs.readFile(path.join(root,'android/saksham_class1_badge.xml'),'utf8');
 const layers=await fs.readFile(path.join(root,'android/saksham_class1.xml'),'utf8');
 const badgeSize=Number(layers.match(/android:width="(\d+)dp"/)[1])/48*100;
 const badgeInset=Number(layers.match(/android:right="(\d+)dp"/)[1])/48*100;
 const paths=[...vector.matchAll(/<path\s+([\s\S]*?)\/>/g)].map(m=>'<path '+m[1].replaceAll('android:fillColor','fill').replaceAll('android:strokeColor','stroke').replaceAll('android:strokeWidth','stroke-width').replaceAll('android:pathData','d')+'/>').join('');
 const browser=await chromium.launch({channel:'msedge',headless:true});
 try {
  const page=await browser.newPage({viewport:{width:800,height:420}});
  await page.setContent(`<style>body{font:20px system-ui;background:#f6f4eb;display:flex;gap:48px;padding:36px}.icon{position:relative;width:192px;height:192px;overflow:hidden}.icon img{width:100%;height:100%}.icon svg{position:absolute;width:${badgeSize}%;height:${badgeSize}%;right:${badgeInset}%;bottom:${badgeInset}%}.round{border-radius:50%}p{margin-top:18px}</style>`+['Square launcher','Round launcher'].map((title,i)=>`<section><div class="icon ${i?'round':''}"><img src="data:image/png;base64,${icon}"><svg viewBox="0 0 24 24">${paths}</svg></div><p>Saksham Class 1</p><small>${title}</small></section>`).join(''));
  await page.locator('.icon img').first().evaluate(img=>img.decode());
  await page.screenshot({path:path.join(output,'launcher-preview.png')});
 } finally {await browser.close();}
 console.log('Bilingual Saksham Class 1 branding, embedded offline logo, header navigation and 800/1024/1280 layouts passed. Launcher vector preview saved.');
})().catch(e=>{console.error(e);process.exitCode=1;});
