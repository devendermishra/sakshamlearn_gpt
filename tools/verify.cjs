// Shared local/CI gate. Arguments select fixed checks, never shell commands.
const {spawnSync} = require('node:child_process');
const path = require('node:path');
const flags = new Set(process.argv.slice(2));
for (const flag of flags) if (!['--core', '--ui', '--format'].includes(flag)) throw Error('Unknown verification flag: ' + flag);
const root = path.resolve(__dirname, '..');
function run(command, args) {
  console.log('\n> ' + [command, ...args].join(' '));
  const result = spawnSync(command, args, {cwd: root, stdio: 'inherit', windowsHide: true});
  if (result.error) console.error(result.error);
  if (result.status !== 0) process.exit(result.status || 1);
}
run('cargo', ['fmt', '--all', ...(flags.has('--format') ? [] : ['--', '--check'])]);
const selection = flags.has('--core') ? ['-p', 'saksham-core'] : ['--workspace'];
run('cargo', ['clippy', '--locked', ...selection, '--all-targets', '--', '-D', 'warnings']);
run('cargo', ['test', '--locked', ...selection]);
run(process.execPath, ['--test', 'tests/trace.cjs', 'tests/pencil.cjs', 'tests/day-clock.cjs', 'tests/trace-guide.cjs', 'tests/english-spacing.cjs', 'tests/architecture.cjs']);
for (const script of ['check-js', 'check-architecture', 'check-docs']) run(process.execPath, ['tools/' + script + '.cjs', ...(script === 'check-architecture' ? ['--metadata-only'] : [])]);
if (!flags.has('--core')) run('cargo', ['build', '--locked']);
if (flags.has('--ui')) run(process.execPath, ['tools/test-ui.cjs']);
