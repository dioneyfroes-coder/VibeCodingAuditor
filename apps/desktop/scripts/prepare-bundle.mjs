import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const scriptDir = dirname(fileURLToPath(import.meta.url));
const workspaceRoot = resolve(scriptDir, '..', '..', '..');
const source = join(workspaceRoot, 'target', 'release', 'vibe-coding-auditor-cli.exe');
const destination = join(
  workspaceRoot,
  'apps',
  'desktop',
  'src-tauri',
  'resources',
  'cli',
  'vibe-coding-auditor-cli.exe',
);

const build = spawnSync('cargo', ['build', '--release', '-p', 'auditor-cli'], {
  cwd: workspaceRoot,
  stdio: 'inherit',
});
if (build.status !== 0) {
  process.exit(build.status ?? 1);
}

mkdirSync(dirname(destination), { recursive: true });
copyFileSync(source, destination);
console.log(`CLI preparada para o bundle: ${destination}`);
