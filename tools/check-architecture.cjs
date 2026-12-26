const fs = require('node:fs');
const path = require('node:path');
const {spawnSync} = require('node:child_process');
const root = path.resolve(__dirname, '..');
const runtime = new Set(['serde', 'serde_json', 'time', 'sha2', 'rand']);
const development = new Set(['syn', 'proc-macro2']);
function dependencyViolations(dependencies) {
  const errors=[];
  for(const dep of dependencies){
    const allowed=dep.kind==='dev'?development:dep.kind==null?runtime:new Set();
    if(!allowed.has(dep.name))errors.push('unreviewed core '+(dep.kind||'runtime')+' dependency: '+dep.name);
    if(dep.rename&&dep.rename!==dep.name)errors.push('core dependency aliases require explicit architecture review: '+dep.name+' as '+dep.rename);
    if(dep.target)errors.push('core must not gain target-specific dependencies: '+dep.name);
  }
  return errors;
}
function sourceViolations(file, source) {
  return file.endsWith('.cjs')&&/require\([^\n]*(?:codex-runtimes|process\.execPath)[^\n]*playwright/.test(source)?['test uses a machine-specific Playwright dependency']:[];
}
function files(dir){return fs.readdirSync(path.join(root,dir),{withFileTypes:true}).flatMap(e=>e.isDirectory()?files(dir+'/'+e.name):[dir+'/'+e.name]);}
function check(){
  const result=spawnSync('cargo',['metadata','--locked','--offline','--format-version','1','--no-deps'],{cwd:root,encoding:'utf8',windowsHide:true});
  if(result.error||result.status!==0)return ['Cargo metadata failed: '+(result.error?.message||result.stderr)];
  let metadata;try{metadata=JSON.parse(result.stdout);}catch(error){return ['Cargo metadata returned invalid JSON: '+error.message];}
  const core=metadata.packages.find(p=>p.name==='saksham-core');
  if(!core)return ['Core package missing from Cargo metadata.'];
  const errors=dependencyViolations(core.dependencies);
  for(const file of [...files('tests'),...files('tools'),...fs.readdirSync(root).filter(f=>f.endsWith('.cjs'))]){
    if(file.endsWith('.cjs'))for(const error of sourceViolations(file,fs.readFileSync(path.join(root,file),'utf8')))errors.push(file+': '+error);
  }
  return errors;
}
if(require.main===module){
  const flags=process.argv.slice(2);if(flags.some(f=>f!=='--metadata-only'))throw Error('Expected no arguments or --metadata-only.');
  const errors=check();
  if(errors.length){console.error(errors.join('\n'));process.exitCode=1;}
  else if(flags.includes('--metadata-only'))console.log('Cargo dependency policy and portable test dependencies passed.');
  else {
    const result=spawnSync('cargo',['test','--locked','-p','saksham-core','--test','architecture'],{cwd:root,stdio:'inherit',windowsHide:true});
    if(result.error)console.error(result.error);
    process.exitCode=result.status === 0 ? 0 : (result.status || 1);
  }
}
module.exports={dependencyViolations,sourceViolations,check};
