import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const scriptDir = dirname(fileURLToPath(import.meta.url));
export const REPOSITORY_ROOT = resolve(scriptDir, '..');

/// Lê a versão de um campo `version` em um arquivo TOML simples.
export function workspaceVersion(text) {
  const section = text.match(/\[workspace\.package\]([\s\S]*?)(?:\n\[|\s*$)/);
  const version = section?.[1].match(/^\s*version\s*=\s*"([^"]+)"\s*$/m);
  if (!version) {
    throw new Error('versão do workspace ausente em Cargo.toml');
  }
  return version[1];
}

/// Lê a versão de um manifesto JSON.
export function jsonVersion(text, source) {
  const version = JSON.parse(text).version;
  if (typeof version !== 'string' || version.length === 0) {
    throw new Error(`versão ausente em ${source}`);
  }
  return version;
}

/// Versões dos quatro manifestos que precisam avançar juntos.
export function readVersions(root = REPOSITORY_ROOT) {
  const cargo = workspaceVersion(readFileSync(join(root, 'Cargo.toml'), 'utf8'));
  const tauri = jsonVersion(
    readFileSync(join(root, 'apps', 'desktop', 'src-tauri', 'tauri.conf.json'), 'utf8'),
    'tauri.conf.json',
  );
  const desktop = jsonVersion(
    readFileSync(join(root, 'apps', 'desktop', 'package.json'), 'utf8'),
    'apps/desktop/package.json',
  );
  const extension = jsonVersion(
    readFileSync(join(root, 'extensions', 'vscode', 'package.json'), 'utf8'),
    'extensions/vscode/package.json',
  );
  return { cargo, tauri, desktop, extension };
}

/// Confirma que todos os manifestos apontam para a mesma versão.
export function assertMatchingVersions(versions) {
  const entries = Object.entries(versions);
  const unique = [...new Set(entries.map(([, version]) => version))];
  if (unique.length !== 1) {
    const detail = entries.map(([name, version]) => `${name}=${version}`).join(', ');
    throw new Error(`versões inconsistentes: ${detail}`);
  }
  return unique[0];
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    console.log(assertMatchingVersions(readVersions()));
  } catch (error) {
    console.error(error instanceof Error ? error.message : error);
    process.exit(1);
  }
}
