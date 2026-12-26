const test = require('node:test');
const assert = require('node:assert/strict');
const {dependencyViolations,sourceViolations,check} = require('../tools/check-architecture.cjs');
test('repository dependency metadata obeys the core policy',()=>assert.deepEqual(check(),[]));
test('dependency policy checks actual package identity, aliases, build and target dependencies',()=>{
  assert.deepEqual(dependencyViolations([{name:'serde',kind:null},{name:'syn',kind:'dev'}]),[]);
  for(const dep of [{name:'dioxus',rename:'serde',kind:null},{name:'syn',kind:null},{name:'serde',kind:'build'},{name:'serde',kind:null,target:'cfg(windows)'}])assert.ok(dependencyViolations([dep]).length,JSON.stringify(dep));
});
test('test dependencies resolve from the repository',()=>{
  assert.ok(sourceViolations('tests/example.cjs',"require(path.join(process.env.USERPROFILE,'"+"codex-"+"runtimes/playwright'))").length);
  assert.deepEqual(sourceViolations('tests/example.cjs',"require('playwright')"),[]);
});
