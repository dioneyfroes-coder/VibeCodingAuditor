import { invoke } from '@tauri-apps/api/core';

type DiagnosticPayload = Record<string, unknown>;

function safePayload(payload: DiagnosticPayload): DiagnosticPayload {
  const out: DiagnosticPayload = {};
  for (const [key, value] of Object.entries(payload)) {
    if (typeof value === 'string') {
      out[key] = value.length > 2000 ? `${value.slice(0, 2000)}...` : value;
    } else if (value === null || typeof value === 'number' || typeof value === 'boolean') {
      out[key] = value;
    } else if (value === undefined) {
      out[key] = null;
    } else {
      try {
        const text = JSON.stringify(value);
        out[key] = text.length > 2000 ? `${text.slice(0, 2000)}...` : text;
      } catch {
        out[key] = String(value);
      }
    }
  }
  return out;
}

export function logFrontendEvent(event: string, payload: DiagnosticPayload = {}): void {
  const body = safePayload({ event, ...payload, at: new Date().toISOString() });
  try {
    void invoke('log_frontend_event', { event, payload: JSON.stringify(body) }).catch(() => {});
  } catch {
    // never break the UI because diagnostics failed
  }
  try {
    console.info('[vca]', event, body);
  } catch {
    // ignore
  }
}

export function installFrontendDiagnostics(): void {
  if (typeof window === 'undefined') return;
  const marker = '__vcaDiagnosticsInstalled__';
  const anyWindow = window as unknown as Record<string, unknown>;
  if (anyWindow[marker]) return;
  anyWindow[marker] = true;

  window.addEventListener('error', (event) => {
    logFrontendEvent('frontend.error', {
      message: event.message,
      filename: event.filename,
      lineno: event.lineno,
      colno: event.colno,
      stack: event.error instanceof Error ? event.error.stack ?? null : null,
    });
  });

  window.addEventListener('unhandledrejection', (event) => {
    const reason = event.reason;
    logFrontendEvent('frontend.unhandledrejection', {
      message: reason instanceof Error ? reason.message : String(reason),
      stack: reason instanceof Error ? reason.stack ?? null : null,
    });
  });

  window.addEventListener('load', () => {
    logFrontendEvent('frontend.window_load');
  });

  document.addEventListener('DOMContentLoaded', () => {
    logFrontendEvent('frontend.dom_content_loaded');
  });

  logFrontendEvent('frontend.diagnostics_installed', {
    userAgent: navigator.userAgent,
    location: window.location.href,
  });
}
