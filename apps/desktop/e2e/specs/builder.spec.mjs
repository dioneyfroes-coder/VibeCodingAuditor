//! E2E do Architecture Builder em janela real: diff e confirmação separada.

import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

import {
  button,
  captureFailure,
  clickEnabled,
  setProjectRoot,
  waitForText,
} from '../helpers.mjs';

const projectRoot = mkdtempSync(path.join(tmpdir(), 'vca-builder-e2e-'));
const contractPath = path.join(projectRoot, 'auditor.toml');
const emptyRoot = path.join(tmpdir(), `vca-builder-e2e-clean-${process.pid}`);

const steps = [
  'Descoberta',
  'Escopo',
  'Organização',
  'Módulos',
  'Domínios',
  'Regras',
  'Exceções',
  'Dependências',
  'Revisão',
];

describe('Desktop Tauri — Architecture Builder', () => {
  before(async () => {
    await browser.switchToWindow(await browser.getWindowHandle());
  });

  afterEach(async function onTestEnd() {
    if (this.currentTest?.state === 'failed') {
      await captureFailure(this.currentTest.title);
    }
  });

  after(async () => {
    try {
      if (await (await button('Fechar')).isExisting()) {
        await clickEnabled('Fechar');
      }
      await setProjectRoot(emptyRoot);
    } catch (error) {
      console.log(`[e2e] limpeza da interface: ${error.message}`);
    }
    rmSync(projectRoot, { recursive: true, force: true });
  });

  it('cria auditor.toml somente depois do diff e da confirmação explícita', async () => {
    await setProjectRoot(projectRoot);
    await clickEnabled('Detectar projeto');
    await waitForText('.status-linha', 'descoberta');
    await clickEnabled('Definir arquitetura');
    await waitForText('#painel-builder h3', `Etapa 1 de ${steps.length} — Descoberta`);

    for (let index = 1; index < steps.length; index += 1) {
      await clickEnabled('Próxima');
      await waitForText(
        '#painel-builder h3',
        `Etapa ${index + 1} de ${steps.length} — ${steps[index]}`,
      );
    }

    assert.equal(
      await (await button('Criar contrato')).isExisting(),
      false,
      'a gravação não pode aparecer antes da validação e do diff',
    );
    await clickEnabled('Validar rascunho');
    await waitForText('#painel-builder', 'Diferenças em auditor.toml');
    await waitForText('#painel-builder', 'criação');
    assert.equal(existsSync(contractPath), false, 'a revisão do diff não pode gravar');

    await clickEnabled('Criar contrato');
    await waitForText('.confirmacao', 'Criar auditor.toml com o texto revisado');
    assert.equal(
      existsSync(contractPath),
      false,
      'a primeira confirmação não pode gravar o contrato',
    );

    await clickEnabled('Confirmar gravação');
    await browser.waitUntil(() => existsSync(contractPath), {
      timeout: 20_000,
      timeoutMsg: 'a confirmação final não gravou auditor.toml',
    });
    await waitForText('#painel-builder', 'Contrato aprovado v3');

    const text = readFileSync(contractPath, 'utf8');
    assert.match(text, /schema_version\s*=\s*3/);
  });
});
