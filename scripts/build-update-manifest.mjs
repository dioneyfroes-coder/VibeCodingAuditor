import { mkdir, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

/// Monta o manifesto estático consumido pelo plugin de atualização do Tauri.
/// A assinatura é lida do arquivo .sig gerado pelo bundler; nada é buscado na rede.
export function buildManifest({ version, signature, url, notes = '', pubDate }) {
  if (!/^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$/.test(version)) {
    throw new Error(`versão inválida para o manifesto: ${version}`);
  }
  if (!/^https:\/\//.test(url)) {
    throw new Error('a URL da atualização deve usar HTTPS');
  }
  const signatureText = signature.trim();
  if (!signatureText) {
    throw new Error('a assinatura da atualização está vazia');
  }
  const date = pubDate ?? new Date().toISOString();
  if (typeof date !== 'string' || Number.isNaN(Date.parse(date))) {
    throw new Error(`data de publicação inválida: ${date}`);
  }

  return {
    version,
    notes,
    pub_date: date,
    platforms: {
      'windows-x86_64': {
        signature: signatureText,
        url,
      },
    },
  };
}

/// Lê os argumentos nomeados usados pelo workflow e pela validação local.
export function parseArguments(argv) {
  const allowed = new Set(['version', 'signature', 'url', 'output', 'notes-file', 'pub-date']);
  const values = {};
  for (let index = 0; index < argv.length; index += 1) {
    const flag = argv[index];
    if (!flag.startsWith('--') || !allowed.has(flag.slice(2))) {
      throw new Error(`argumento desconhecido: ${flag}`);
    }
    const key = flag.slice(2);
    const value = argv[index + 1];
    if (value === undefined || value.startsWith('--')) {
      throw new Error(`valor ausente para ${flag}`);
    }
    values[key] = value;
    index += 1;
  }
  for (const required of ['version', 'signature', 'url', 'output']) {
    if (!values[required]) {
      throw new Error(`argumento obrigatório ausente: --${required}`);
    }
  }
  return values;
}

async function main() {
  const args = parseArguments(process.argv.slice(2));
  const signature = await readFile(args.signature, 'utf8');
  const notes = args['notes-file'] ? await readFile(args['notes-file'], 'utf8') : '';
  const manifest = buildManifest({
    version: args.version,
    signature,
    url: args.url,
    notes,
    pubDate: args['pub-date'],
  });

  await mkdir(path.dirname(args.output), { recursive: true });
  await writeFile(args.output, `${JSON.stringify(manifest, null, 2)}\n`, 'utf8');
  console.log(args.output);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await main();
}
