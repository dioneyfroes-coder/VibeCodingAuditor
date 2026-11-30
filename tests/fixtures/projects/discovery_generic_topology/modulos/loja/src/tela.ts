import { invoke } from '@tauri-apps/api/core';

export function abrir() {
  return invoke('ping');
}
