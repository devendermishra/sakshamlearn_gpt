// Run after cargo build --locked. Each UI check uses an isolated learner profile.
const {spawnSync}=require('node:child_process');
const path=require('node:path');
const checks=process.argv.slice(2);
for(const file of checks.length?checks:['handwriting-render-ui.cjs','trace-guide-ui.cjs','single-practice-ui.cjs','english-spacing-ui.cjs','daily-exercises-ui.cjs','eraser-ui.cjs','exercise-lock-ui.cjs','handwriting-lifecycle-ui.cjs']) {
 console.log('\nChecking '+file);
 const result=spawnSync(process.execPath,[path.join(__dirname,file)],{stdio:'inherit',windowsHide:true,timeout:240000});
 if(result.error)console.error(result.error);
 if(result.status!==0)process.exit(result.status||1);
}
