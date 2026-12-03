import { lazy, Suspense } from 'react';
import { GlassCard, LivePill } from './components/ui';
import { Popup } from './pages/Popup';

const DesignPreview = import.meta.env.DEV
  ? lazy(() => import('./pages/DesignPreview').then((m) => ({ default: m.DesignPreview })))
  : null;

export function App() {
  const params = new URLSearchParams(window.location.search);
  if (params.get('window') === 'popup') {
    return <Popup />;
  }

  const isDesignRoute =
    import.meta.env.DEV &&
    (window.location.pathname === '/design' || window.location.hash === '#/design');

  if (isDesignRoute && DesignPreview) {
    return (
      <Suspense fallback={null}>
        <DesignPreview />
      </Suspense>
    );
  }

  return (
    <main style={{ maxWidth: 640, margin: '48px auto', padding: '0 24px' }}>
      <GlassCard>
        <h1 style={{ fontSize: '1.9rem', marginBottom: 8 }}>Copse</h1>
        <p style={{ color: 'var(--text-muted)', marginBottom: 18 }}>
          Phase 0 scaffold ready.
        </p>
        <LivePill label="Idle" />
      </GlassCard>
    </main>
  );
}

export default App;
