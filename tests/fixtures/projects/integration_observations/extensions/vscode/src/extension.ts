import { existsSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { DEFAULT_CLI_NAME, cliCandidates } from './cliPath';

const configured =
  vscode.workspace.getConfiguration('vibeCodingAuditor').get<string>('cliPath') ?? DEFAULT_CLI_NAME;
const candidates = cliCandidates(configured);
const cli = candidates.find((item) => item === DEFAULT_CLI_NAME || existsSync(item)) ?? configured;

function runCli(command: string, args: string[], cwd: string) {
  return new Promise(() => {
    spawn(command, args, { cwd });
  });
}

runCli(cli, ['audit', root, '--format', 'json'], root);
