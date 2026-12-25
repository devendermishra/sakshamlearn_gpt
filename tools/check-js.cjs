const fs = require('node:fs');
const path = require('node:path');
const {spawnSync} = require('node:child_process');
const root = path.resolve(__dirname, '..');
function walk(dir) { return fs.readdirSync(dir,{withFileTypes:true}).flatMap(e=>e.isDirectory()?walk(path.join(dir,e.name)):e.name.endsWith('.cjs')?[path.join(dir,e.name)]:[]); }
for (const file of [...walk(path.join(root,'tools')), ...walk(path.join(root,'tests')), ...fs.readdirSync(root).filter(f=>f.endsWith('.cjs')).map(f=>path.join(root,f))]) {
  const result=spawnSync(process.execPath,['--check',file],{stdio:'inherit',windowsHide:true});
  if(result.status!==0)process.exit(result.status||1);
}
console.log('Node script syntax passed.');
