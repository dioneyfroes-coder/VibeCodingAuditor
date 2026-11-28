import { invoke } from '@tauri-apps/api/core';

export async function load() {
  await invoke<{ ok: boolean }>('known_command', {});
  await invoke('missing_command');
  await invoke(dynamicName);
  await invoke(`template_${name}`);
}
