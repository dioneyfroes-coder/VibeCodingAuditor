import { Component, type ErrorInfo, type ReactNode } from 'react';

import { logFrontendEvent } from './diagnostics.js';

type Props = { children: ReactNode };
type State = { message: string | null; stack: string | null };

export class ErrorBoundary extends Component<Props, State> {
  public state: State = { message: null, stack: null };

  public static getDerivedStateFromError(error: unknown): State {
    if (error instanceof Error) {
      return { message: `${error.name}: ${error.message}`, stack: error.stack ?? null };
    }
    return { message: String(error), stack: null };
  }

  public componentDidCatch(error: unknown, info: ErrorInfo): void {
    logFrontendEvent('frontend.react_error_boundary', {
      message: error instanceof Error ? error.message : String(error),
      stack: error instanceof Error ? error.stack ?? null : null,
      componentStack: info.componentStack ?? null,
    });
  }

  public render(): ReactNode {
    if (!this.state.message) {
      return this.props.children;
    }
    return (
      <main style={{ padding: 24, fontFamily: 'ui-sans-serif, system-ui, sans-serif', color: '#e6edf7', background: '#0f1724', minHeight: '100vh' }}>
        <h1 style={{ marginTop: 0 }}>A interface encontrou um erro</h1>
        <p>O aplicativo registrou o erro localmente para diagnóstico. Feche e reabra a janela.</p>
        <pre style={{ whiteSpace: 'pre-wrap', background: '#182335', padding: 12, borderRadius: 8, border: '1px solid #31425a' }}>
          {this.state.message}
          {this.state.stack ? `\n\n${this.state.stack}` : ''}
        </pre>
      </main>
    );
  }
}
