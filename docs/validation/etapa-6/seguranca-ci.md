# Segurança, dependências e consistência do CI — Etapa 6.6

Data: 28/11/2026  
Branch: `main`  
Base: `61df914` (`feat: autoauditoria multi-stack da Etapa 6.5`)  
Aprovação recebida: **Proposta A + todas as Actions**

Este relatório registra a Etapa 6.6 sobre o próprio Vibe Coding Auditor. Nenhum contrato, regra determinística, manifesto de pacote, lockfile, código-fonte, nome de binário ou `bundle.active` foi alterado. As mudanças ficaram restritas a `.github/workflows/ci.yml` e à documentação.

## 1. Auditorias executadas

Comandos exatos e códigos de saída:

| Comando | Código | Resultado |
|---|---:|---|
| `npm --prefix apps/desktop audit --json` | `1` | 25 vulnerabilidades: 14 `high`, 11 `moderate`, 0 `critical`, 0 `low`, 0 `info` |
| `npm --prefix extensions/vscode audit --json` | `1` | 2 vulnerabilidades: 2 `moderate`, demais `0` |
| `npm --prefix apps/desktop audit --omit=dev --json` | `0` | 0 vulnerabilidades |
| `npm --prefix extensions/vscode audit --omit=dev --json` | `0` | 0 vulnerabilidades |
| `npm --prefix apps/desktop audit --omit=dev` | `0` | `found 0 vulnerabilities` |
| `npm --prefix extensions/vscode audit --omit=dev` | `0` | `found 0 vulnerabilities` |
| `npm --prefix apps/desktop ls --depth=0` | `0` | 16 dependências diretas, sem inconsistência |
| `npm --prefix extensions/vscode ls --depth=0` | `0` | 5 dependências diretas, sem inconsistência |
| `npm --prefix apps/desktop audit fix --dry-run --json` | `1` | `added=0 removed=0 changed=0`; os 25 alertas permanecem |
| `npm --prefix extensions/vscode audit fix --dry-run --json` | `1` | `added=0 removed=0 changed=0`; os 2 alertas permanecem |

O código `1` nas auditorias completas é o resultado normal do `npm audit` quando há alertas; não é falha operacional. `--omit=dev` retorna `0`, portanto nenhum alerta alcança dependência de produção. Nenhuma contagem histórica foi usada como estado atual.

`npm audit fix --force` não foi executado. As únicas correções oferecidas pelo registry são mudanças de major/downgrade ou estão indisponíveis; nenhuma foi aplicada sem baseline compatível.

## 2. Classificação de cada alerta

`Alcance` é `dev` porque todos os pacotes afetados pertencem a `devDependencies` e o audit com `--omit=dev` é limpo nos dois projetos. `Correção` reproduz o `fixAvailable` informado pelo npm na execução final; `sim` indica correção transitiva disponível que o `audit fix --dry-run` não conseguiu aplicar dentro das restrições atuais.

### Desktop — 25 alertas (5 diretos, 20 transitivos; 14 `high`, 11 `moderate`)

| Pacote | Relação | Severidade | Alcance | Correção |
|---|---|---|---|---|
| `@puppeteer/browsers` | transitivo | `high` | dev | `@wdio/local-runner@8.6.1` (major) |
| `@wdio/cli` | direto | `high` | dev | `@wdio/cli@8.6.1` (major) |
| `@wdio/config` | transitivo | `high` | dev | `@wdio/local-runner@8.6.1` (major) |
| `@wdio/globals` | transitivo | `moderate` | dev | `@wdio/cli@8.6.1` (major) |
| `@wdio/local-runner` | direto | `moderate` | dev | `@wdio/local-runner@8.6.1` (major) |
| `@wdio/mocha-framework` | direto | `high` | dev | `@wdio/mocha-framework@10.1.0` (major) |
| `@wdio/runner` | transitivo | `high` | dev | `@wdio/local-runner@8.6.1` (major) |
| `@wdio/tauri-service` | direto | `moderate` | dev | indisponível |
| `@wdio/utils` | transitivo | `high` | dev | `@wdio/local-runner@8.6.1` (major) |
| `archiver` | transitivo | `moderate` | dev | `@wdio/local-runner@8.6.1` (major) |
| `archiver-utils` | transitivo | `moderate` | dev | `@wdio/local-runner@8.6.1` (major) |
| `basic-ftp` | transitivo | `high` | dev | `@wdio/local-runner@8.6.1` (major) |
| `expect-webdriverio` | transitivo | `moderate` | dev | `@wdio/local-runner@8.6.1` (major) |
| `extract-zip` | transitivo | `high` | dev | `@wdio/local-runner@8.6.1` (major) |
| `get-uri` | transitivo | `high` | dev | `@wdio/local-runner@8.6.1` (major) |
| `glob` | transitivo | `moderate` | dev | `@wdio/local-runner@8.6.1` (major) |
| `minimatch` | transitivo | `moderate` | dev | `@wdio/local-runner@8.6.1` (major) |
| `mocha` | transitivo | `moderate` | dev | `@wdio/mocha-framework@10.1.0` (major) |
| `pac-proxy-agent` | transitivo | `high` | dev | `@wdio/local-runner@8.6.1` (major) |
| `proxy-agent` | transitivo | `high` | dev | `@wdio/local-runner@8.6.1` (major) |
| `readdir-glob` | transitivo | `moderate` | dev | `@wdio/local-runner@8.6.1` (major) |
| `serialize-javascript` | transitivo | `high` | dev | `@wdio/mocha-framework@10.1.0` (major) |
| `webdriver` | transitivo | `high` | dev | sim (transitiva) |
| `webdriverio` | direto | `high` | dev | `@wdio/local-runner@8.6.1` (major) |
| `zip-stream` | transitivo | `moderate` | dev | sim (transitiva) |

### Extensão VS Code — 2 alertas (1 direto, 1 transitivo; 2 `moderate`)

| Pacote | Relação | Severidade | Alcance | Correção |
|---|---|---|---|---|
| `@vscode/vsce` | direto | `moderate` | dev | `@vscode/vsce@3.9.1` (major) |
| `minimatch` | transitivo | `moderate` | dev | `@vscode/vsce@3.9.1` (major) |

### Decisão sobre dependências

Nenhuma dependência npm foi atualizada. Motivos:

- Todos os alertas são de ferramentas de E2E/empacotamento usadas somente no desenvolvimento; os artefatos enviados ao usuário não incluem essas dependências.
- `webdriverio` está fixado em `9.33.1` porque a suíte E2E desktop validada depende do `@wdio/tauri-service` e do protocolo Tauri; as correções oferecidas são downgrade para `8.6.1` ou majors que ainda aparecem nos intervalos vulneráveis de outros pacotes.
- `@wdio/mocha-framework@10.1.0` resolveria parte dos alertas, mas exigiria migration major de todo o conjunto WDIO e novo baseline E2E.
- `@vscode/vsce@3.9.1` é downgrade major; a versão atual `4.1.1` continua gerando o `.vsix` com 10 arquivos e 15,57 kB.
- `npm audit fix --dry-run` não encontrou correção compatível; `npm audit fix --force` é explicitamente proibido pelo plano.

Os alertas permanecem visíveis e não são classificados como conformidade total.

## 3. Toolchain e Actions

### Node.js

`@wdio/cli@9.33.1` declara `node >=18.20.8 <19 || >=20.20.2 <21 || >=22.23.4 <23 || >=24.22.1 <25 || >=26.12.1`. O CI fixava `24.19.0`, abaixo do intervalo aceito, e o `npm install` local emitiu `EBADENGINE` para vários pacotes `@wdio`. A versão `24.22.3` é a mais recente da linha 24 LTS Krypton e consta como atualização de segurança no índice oficial de releases do Node.js.

Decisão: fixar `24.22.3` nos jobs `verify` e `e2e`. O host local continua usando `24.19.0`; por isso a validação da nova versão ficará registrada no CI remoto, não nesta máquina.

### Rust

Decisão: manter `1.98.1`. Ela é igual a `workspace.package.rust-version`, à toolchain instalada e ao toolchain fixado no CI desde a Etapa 1. Rust `1.100.0` foi publicado em 12/11/2026, mas a atualização exigiria novo baseline integral e não é necessária para corrigir aviso de depreciação ou vulnerabilidade observada.

### Actions

Consulta às APIs de releases do GitHub em 28/11/2026:

| Action | Antes | Depois | Runtime |
|---|---|---|---|
| `actions/checkout` | `v5` | `v7.0.1` | Node 24 |
| `actions/setup-node` | `v5` | `v7.1.0` | Node 24 |
| `actions/cache` | `v4` | `v6.1.0` | Node 24 |
| `actions/upload-artifact` | `v4` | `v7.0.2` | Node 24 |

O aviso do baseline (`actions/cache@v4` em Node 20) é eliminado. `upload-artifact@v4` também usava Node 20 e só apareceria na trilha de falha; a atualização cobre esse caminho. `checkout@v7` migrou para ESM e reforçou o tratamento de forks em `pull_request_target`/`workflow_run`; este workflow usa `pull_request`, portanto a nova proteção não altera o fluxo atual. `setup-node@v7` não usa o input `always-auth` neste workflow e continua recebendo `cache: npm` com os dois lockfiles explícitos.

Referências consultadas:

- <https://api.github.com/repos/actions/checkout/releases/latest>
- <https://api.github.com/repos/actions/setup-node/releases/latest>
- <https://api.github.com/repos/actions/cache/releases/latest>
- <https://api.github.com/repos/actions/upload-artifact/releases/latest>
- <https://raw.githubusercontent.com/actions/cache/v6.1.0/action.yml>
- <https://raw.githubusercontent.com/actions/upload-artifact/v7.0.2/action.yml>
- <https://nodejs.org/dist/index.json>

### Novo gate no CI

O job `verify` passou a executar, depois do `npm ci` das duas pastas:

```yaml
- name: Auditar dependências de produção da desktop
  working-directory: apps/desktop
  run: npm audit --omit=dev

- name: Auditar dependências de produção da extensão
  working-directory: extensions/vscode
  run: npm audit --omit=dev
```

Os alertas dev-only conhecidos não bloqueiam o CI; uma futura vulnerabilidade em dependência de produção passa a falhar o job.

## 4. Permissões, segredos e artefatos

- O workflow declara somente `permissions: contents: read` no nível raiz; nenhum job acrescenta `write`.
- Nenhum segredo é passado para scripts. `GITHUB_TOKEN` aparece apenas na configuração implícita do checkout.
- `scripts/windows/install-msedgedriver.ps1` acrescenta ao `GITHUB_PATH` somente o diretório temporário do runner.
- `scripts/windows/run-deelevated.ps1` usa diretório temporário com GUID, devolve a saída e propaga o código de saída; não lê segredos.
- A publicação de artefatos continua condicionada a `failure()`, com `if-no-files-found: ignore` e `retention-days: 7`.
- `include-hidden-files` não foi habilitado. Consequentemente, os logs ocultos de `.vscode-test` continuam **fora** do artefato; isso evita expor configurações locais da host de teste, mas reduz diagnóstico. Screenshots de falha e `apps/desktop/logs/**` permanecem no escopo.
- Varredura dos logs E2E locais disponíveis em `apps/desktop/logs` não encontrou `dratz`, `OneDrive`, `SECRET`, `TOKEN`, `GITHUB_`, senhas ou conteúdo de `auditor.toml`.

## 5. Matriz multiplataforma

A matriz Linux/macOS **não** foi adicionada nesta subetapa. O workspace inclui o crate desktop com Tauri; `cargo check --workspace` nesses sistemas exigiria instalar bibliotecas de sistema (por exemplo WebKit2GTK no Linux) e um novo baseline. O E2E desktop continua exclusivo do Windows, plataforma de referência do instalador inicial. A avaliação fica registrada para 6.7/6.8, sem promessa de E2E desktop em outras plataformas.

## 6. Verificação focada

| Comando | Código | Resultado |
|---|---:|---|
| `npm --prefix apps/desktop audit --omit=dev` | `0` | `found 0 vulnerabilities` |
| `npm --prefix extensions/vscode audit --omit=dev` | `0` | `found 0 vulnerabilities` |
| `npx --yes js-yaml .github/workflows/ci.yml` | `0` | YAML do workflow válido |
| `npm --prefix apps/desktop audit fix --dry-run --json` | `1` | nenhuma mudança automática aplicável |
| `npm --prefix extensions/vscode audit fix --dry-run --json` | `1` | nenhuma mudança automática aplicável |

## 7. Suíte completa final

| Comando | Código | Resultado |
|---|---:|---|
| `cargo fmt --all --check` | `0` | sem diferenças de formatação |
| `cargo check --workspace --all-targets` | `0` | todos os alvos compilados |
| `cargo test --workspace` | `0` | 327 testes: 13 + 7 + 6 na CLI, 285 no núcleo, 16 no desktop; 0 falhas |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | `0` | sem avisos |
| `cargo build --release -p auditor-cli` | `0` | binário release gerado |
| `node --test tests/e2e/cli/cli.e2e.test.mjs` | `0` | 10 testes, 10 passaram, 0 falharam |
| `npm --prefix apps/desktop test` | `0` | 43 testes, 43 passaram, 0 falharam |
| `npm --prefix apps/desktop run build` | `0` | frontend compilado |
| `npm --prefix extensions/vscode test` | `0` | 20 testes, 20 passaram, 0 falharam |
| `npm --prefix extensions/vscode run package` | `0` | 10 arquivos, 15,57 kB |
| `git diff --check` | `0` | apenas avisos LF/CRLF esperados do OneDrive |

## 8. Limitações que permanecem

- Os 25 alertas de desenvolvimento da desktop e os 2 da extensão continuam existindo; o gate cobre somente dependências de produção.
- As correções disponíveis exigem mudanças major/downgrade e novo baseline E2E; nenhuma foi aplicada nesta etapa.
- A validação local foi feita com Node `24.19.0`; a execução com `24.22.3` depende do CI remoto. O workflow remoto ainda não foi executado após estas mudanças, portanto o resultado local não substitui a execução do CI.
- Logs ocultos da host VS Code não são publicados como artefato por decisão de privacidade.
- Rust permanece em `1.98.1`; atualização para `1.100.0` fica fora do escopo até baseline específico.
- Matriz Linux/macOS e distribuição foram diferidas para 6.7/6.8.
- Esta subetapa não reexecutou E2E desktop nem validação manual em host real da extensão; a suíte E2E da CLI passou localmente.
