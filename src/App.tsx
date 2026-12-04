import { lazy, Suspense } from 'react';
import { MainWindow } from './pages/MainWindow';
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

  return <MainWindow />;
}

export default App;
