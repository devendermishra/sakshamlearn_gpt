const fs = require('node:fs');
const path = require('node:path');
const root = path.resolve(__dirname, '..');
function sourceViolations(file, source) {
  const errors = [];
  if (file.startsWith('crates/saksham-core/src/')) {
    if (/\b(?:dioxus|jni|ndk_context|saksham)::|\bcrate::(?:presentation|infrastructure|platform|persistence)::/.test(source)) errors.push('core imports an app/framework adapter');
    if (/\b(?:std::)?(?:fs|net|process|thread|env)::|\b(?:SystemTime|OffsetDateTime)::(?:now|now_utc)|\bstd::io\b|\buse\s+std::\{[^;]*\b(?:fs|io|net|process|thread|env)\b/.test(source)) errors.push('core performs host I/O or reads wall time');
    if (/include_(?:str|bytes)!\([^\n]*\/src\//.test(source)) errors.push('core embeds app source');
    if (file.includes('/domain/') && /\bcrate::application::|\buse\s+crate::\{[^;]*\bapplication\b/.test(source)) errors.push('domain depends on application');
  }
  if (file.startsWith('src/infrastructure/') && /\b(?:dioxus|crate::presentation|crate::persistence)::|\buse\s+crate::\{[^;]*\b(?:presentation|persistence)\b/.test(source)) errors.push('infrastructure depends on presentation');
  if (file.endsWith('.cjs') && /require\([^\n]*(?:codex-runtimes|process\.execPath)[^\n]*playwright/.test(source)) errors.push('test uses a machine-specific Playwright dependency');
  return errors;
}
function files(dir) {
  return fs.readdirSync(path.join(root, dir), {withFileTypes: true}).flatMap(e => e.isDirectory() ? files(dir + '/' + e.name) : [dir + '/' + e.name]);
}
function check() {
  const errors = [];
  const manifest = fs.readFileSync(path.join(root, 'crates/saksham-core/Cargo.toml'), 'utf8');
  const dependencies = manifest.split('[dependencies]')[1]?.split(/\n\[/)[0] || '';
  const allowed = new Set(['serde', 'serde_json', 'time', 'sha2', 'rand']);
  for (const match of dependencies.matchAll(/^([\w-]+)\s*=/gm)) if (!allowed.has(match[1])) errors.push('unreviewed core dependency: ' + match[1]);
  if (/^\[(?:target\.|build-dependencies|dev-dependencies)/m.test(manifest)) errors.push('review extra core dependency sections in the architecture guard');
  for (const file of [...files('crates/saksham-core/src'), ...files('src/infrastructure'), ...files('tests'), ...fs.readdirSync(root).filter(f => f.endsWith('.cjs'))]) {
    if (/\.(rs|cjs)$/.test(file)) for (const issue of sourceViolations(file, fs.readFileSync(path.join(root, file), 'utf8'))) errors.push(file + ': ' + issue);
  }
  return errors;
}
if (require.main === module) {
  const errors = check();
  if (errors.length) { console.error(errors.join('\n')); process.exitCode = 1; }
  else console.log('Architecture boundaries and dependency allowlist passed.');
}
module.exports = {sourceViolations, check};
