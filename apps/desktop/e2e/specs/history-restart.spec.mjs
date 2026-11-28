//! E2E do histórico em janela real: o registro sobrevive ao reinício do app.

import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

import {
  captureFailure,
  clickAndSettle,
  projectWithContract,
  setDatabase,
  setProjectRoot,
  waitForText,
} from '../helpers.mjs';

const directory = mkdtempSync(path.join(tmpdir(), 'vca-history-restart-e2e-'));
const database = path.join(directory, 'auditor.db');

describe('Desktop Tauri — persistência do histórico', () => {
  before(async () => {
    await browser.switchToWindow(await browser.getWindowHandle());
  });

  afterEach(async function onTestEnd() {
    if (this.currentTest?.state === 'failed') {
      await captureFailure(this.currentTest.title);
    }
  });

  after(() => {
    rmSync(directory, { recursive: true, force: true });
  });

  it('mantém a execução registrada depois de reiniciar a aplicação', async () => {
    await setProjectRoot(projectWithContract);
    await setDatabase(database);
    await clickAndSettle('Registrar execução');
    await waitForText('#painel-historico li', 'Execução #');

    const line = await (await $('#painel-historico li')).getText();
    const idMatch = line.match(/Execução #(\d+)/);
    assert.ok(idMatch, `identificador ausente no histórico: ${line}`);
    const runId = Number(idMatch[1]);
    const before = browser.sessionId;

    // Encerra a sessão e abre uma nova: o processo Tauri é iniciado de novo,
    // mas o arquivo SQLite permanece no mesmo caminho.
    await browser.reloadSession();
    assert.notEqual(browser.sessionId, before, 'a sessão não foi reiniciada');
    await browser.switchToWindow(await browser.getWindowHandle());

    await setProjectRoot(projectWithContract);
    await setDatabase(database);
    await clickAndSettle('Atualizar histórico');
    await waitForText('#painel-historico', `Execução #${runId}`);
    assert.ok((await $$('#painel-historico li')).length >= 1);
  });
});
