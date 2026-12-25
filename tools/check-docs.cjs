const fs = require('node:fs');
const path = require('node:path');
const root = path.resolve(__dirname, '..');
function walk(dir) { return fs.readdirSync(path.join(root,dir),{withFileTypes:true}).flatMap(e=>e.isDirectory()?walk(dir+'/'+e.name):/\.(md|mdc)$/.test(e.name)?[dir+'/'+e.name]:[]); }
const files=['AGENTS.md','CLAUDE.md','README.md','crates/saksham-core/AGENTS.md','crates/saksham-core/CLAUDE.md','tests/AGENTS.md','tests/CLAUDE.md','android/AGENTS.md','android/CLAUDE.md',...walk('docs'),...walk('.cursor/rules')];
const errors=[];
for(const file of files){
 const source=fs.readFileSync(path.join(root,file),'utf8');
 for(const match of source.matchAll(/\[[^\]]*\]\(([^\s)]+)\)/g)){
  const target=match[1].split('#')[0];if(!target||/^[\w+.-]+:/.test(target))continue;
  if(!fs.existsSync(path.resolve(root,path.dirname(file),target)))errors.push(file+': broken link '+target);
 }
 if(file.endsWith('CLAUDE.md')&&!source.includes('@AGENTS.md'))errors.push(file+': expected canonical guidance import');
}
if(errors.length){console.error(errors.join('\n'));process.exitCode=1;}else console.log('Agent imports and documentation links passed.');
