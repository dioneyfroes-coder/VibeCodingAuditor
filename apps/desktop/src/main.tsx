import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import App from './App';
import { ErrorBoundary } from './ErrorBoundary';
import { installFrontendDiagnostics, logFrontendEvent } from './diagnostics';
import './styles.css';

function showBootFailure(message: string): void {
  const text = document.getElementById('boot-status-text');
  const detail = document.getElementById('boot-status-detail');
  if (text) {
    text.textContent = 'A interface não conseguiu iniciar.';
  }
  if (detail) {
    detail.textContent = message;
  }
}

installFrontendDiagnostics();

const container = document.getElementById('root');
if (!container) {
  const message = 'Elemento #root não encontrado.';
  logFrontendEvent('boot.root_missing', { message });
  showBootFailure(message);
  throw new Error(message);
}

try {
  logFrontendEvent('boot.react_render_start');
  createRoot(container).render(
    <StrictMode>
      <ErrorBoundary>
        <App />
      </ErrorBoundary>
    </StrictMode>,
  );
  logFrontendEvent('boot.react_render_requested');
} catch (error) {
  const message = error instanceof Error ? `${error.name}: ${error.message}` : String(error);
  logFrontendEvent('boot.react_render_failed', { message });
  showBootFailure(message);
  throw error;
}
