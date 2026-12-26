const fs = require('node:fs');
const path = require('node:path');
const {spawnSync} = require('node:child_process');
const root = path.resolve(__dirname, '..');
const requested = process.argv.slice(2);
const files = requested.length ? requested : fs.readdirSync(path.join(root, 'tests')).filter(f => f.endsWith('-ui.cjs')).sort();
for (const file of files) {
  if (!/^[\w-]+\.cjs$/.test(file)) throw Error('Expected a test filename: ' + file);
  console.log('\nChecking ' + file);
  // Exhaustive glyph rendering covers hundreds of models; keep it bounded while
  // allowing its full catalog to run on slower CI workers. Other checks stay short.
  const timeout = file === 'handwriting-render-ui.cjs' ? 900000 : 240000;
  const result = spawnSync(process.execPath, [path.join(root, 'tests', file)], {cwd: root, stdio: 'inherit', windowsHide: true, timeout});
  if (result.error) console.error(result.error);
  if (result.status !== 0) process.exit(result.status || 1);
}
