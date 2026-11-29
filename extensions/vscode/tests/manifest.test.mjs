import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';

const manifest = JSON.parse(
  await readFile(new URL('../package.json', import.meta.url), 'utf8'),
);

test('o menu de pasta não exige auditor.toml', () => {
  const entries = manifest.contributes.menus['explorer/context'];
  const audit = entries.find((entry) => entry.command === 'vibeCodingAuditor.audit');

  assert.ok(audit, 'o comando de auditoria deve aparecer no menu de contexto');
  assert.equal(audit.when, 'explorerResourceIsFolder');
  assert.ok(!JSON.stringify(manifest).includes('projectConfigured'));
});

test('o comando de auditoria continua disponível na paleta', () => {
  assert.ok(
    manifest.contributes.commands.some(
      (command) => command.command === 'vibeCodingAuditor.audit',
    ),
  );
});

test('o painel de detalhes do achado aparece na paleta', () => {
  const details = manifest.contributes.commands.find(
    (command) => command.command === 'vibeCodingAuditor.showFindingDetails',
  );
  assert.ok(details, 'o comando de detalhes deve aparecer na paleta');
  assert.match(details.title, /Ver detalhes do achado/);
});

test('o check-up rápido aparece na paleta e no menu de pasta', () => {
  const commands = manifest.contributes.commands;
  const checkup = commands.find((command) => command.command === 'vibeCodingAuditor.checkup');
  assert.ok(checkup, 'o comando de check-up deve aparecer na paleta');
  assert.match(checkup.title, /Check-up rápido/);

  const entries = manifest.contributes.menus['explorer/context'];
  assert.ok(
    entries.some(
      (entry) => entry.command === 'vibeCodingAuditor.checkup' && entry.when === 'explorerResourceIsFolder',
    ),
  );
});
