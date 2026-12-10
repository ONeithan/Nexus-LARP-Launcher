import { Component, StrictMode, type ErrorInfo, type ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import './index.css';
import App from './App';

interface ErrorBoundaryState {
  error: Error | null;
  info: string;
}

class RootErrorBoundary extends Component<{ children: ReactNode }, ErrorBoundaryState> {
  state: ErrorBoundaryState = { error: null, info: '' };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { error, info: '' };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    this.setState({ error, info: info.componentStack ?? '' });
  }

  render() {
    if (this.state.error) {
      return (
        <div className="min-h-screen w-screen bg-[#09090F] text-[#F4F4F5] flex items-center justify-center p-6">
          <div className="max-w-2xl w-full rounded-2xl border border-rose-500/40 bg-[#11111B] p-6 space-y-4">
            <div className="text-base font-bold text-rose-300">
              Nexus LARP Launcher — Render Error
            </div>
            <p className="text-xs text-[#D4D4D8] font-mono break-all">
              {this.state.error.message}
            </p>
            {(this.state.error.stack || this.state.info) && (
              <pre className="text-[11px] font-mono text-[#A1A1AA] bg-[#09090F] border border-white/10 rounded-xl p-3 max-h-56 overflow-auto whitespace-pre-wrap">
                {[this.state.error.stack, this.state.info].filter(Boolean).join('\n')}
              </pre>
            )}
            <button
              type="button"
              onClick={() => window.location.reload()}
              className="px-4 py-2 rounded-xl text-xs font-semibold bg-[#8B5CF6] text-white cursor-pointer"
            >
              Recarregar / Reload
            </button>
          </div>
        </div>
      );
    }
    return this.props.children;
  }
}

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <RootErrorBoundary>
      <App />
    </RootErrorBoundary>
  </StrictMode>,
);
