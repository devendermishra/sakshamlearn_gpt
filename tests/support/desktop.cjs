// Shared desktop process ownership. Every caller supplies an isolated profile.
const fs = require('node:fs');
const path = require('node:path');
const {spawn} = require('node:child_process');
const children = new Set();
process.once('exit', () => { for (const child of children) if (child.exitCode === null) child.kill(); });
function spawnPreview(_preview, args, options) {
  const executable = process.env.SAKSHAM_DESKTOP_EXE || path.resolve(__dirname, '../..', 'target/debug/saksham.exe');
  if (!fs.existsSync(executable)) throw Error('Desktop preview missing. Run cargo build --locked first: ' + executable);
  if (!options?.env?.LOCALAPPDATA || !options.env.WEBVIEW2_USER_DATA_FOLDER) throw Error('UI checks must use an isolated learner and WebView profile.');
  const child = spawn(executable, args, {...options, windowsHide: true});
  children.add(child);
  child.completion = new Promise(resolve => {
    child.once('exit', code => { children.delete(child); resolve(code); });
    child.once('error', error => { children.delete(child); child.exitCode = 1; console.error('Desktop preview failed to start:', error.message); resolve(1); });
  });
  return child;
}
module.exports = {spawnPreview};
