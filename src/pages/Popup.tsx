import { useCallback, useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

interface Cursor {
  last_used_at: number;
  id: number;
}

interface ClipboardItem {
  id: number;
  kind: string;
  text_content: string | null;
  byte_size: number;
  source_app: string | null;
  pinned: boolean;
  last_used_at: number;
}

interface ListItemsResponse {
  items: ClipboardItem[];
  next_cursor: Cursor | null;
  total_count: number;
}

const PAGE_SIZE = 15;

export function Popup() {
  const [items, setItems] = useState<ClipboardItem[]>([]);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const [cursorStack, setCursorStack] = useState<(Cursor | null)[]>([null]);
  const [nextCursor, setNextCursor] = useState<Cursor | null>(null);
  const [totalCount, setTotalCount] = useState(0);

  const pageIndex = cursorStack.length - 1;
  const totalPages = Math.max(1, Math.ceil(totalCount / PAGE_SIZE));

  const loadPage = useCallback(async (cursor: Cursor | null) => {
    try {
      const res = await invoke<ListItemsResponse>('list_items', {
        tab: 'history',
        cursor,
        limit: PAGE_SIZE,
      });
      setItems(res.items);
      setNextCursor(res.next_cursor);
      setTotalCount(res.total_count);
      setSelectedIndex(0);
    } catch {
      // Ignore errors in preview
    }
  }, []);

  useEffect(() => {
    document.body.setAttribute('data-acrylic', 'true');
    void (async () => {
      await loadPage(null);
    })();

    const unlisten = listen('popup-opened', () => {
      setCursorStack([null]);
      loadPage(null);
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, [loadPage]);

  const pasteSelected = useCallback(
    async (plainText: boolean) => {
      const item = items[selectedIndex];
      if (!item) return;
      try {
        await invoke('paste_item', { id: item.id, plainText });
      } catch {
        // Ignore
      }
    },
    [items, selectedIndex],
  );

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        setSelectedIndex((i) => Math.min(items.length - 1, i + 1));
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        setSelectedIndex((i) => Math.max(0, i - 1));
      } else if (e.key === 'ArrowRight' || e.key === 'PageDown') {
        if (nextCursor) {
          e.preventDefault();
          setCursorStack((s) => [...s, nextCursor]);
          loadPage(nextCursor);
        }
      } else if (e.key === 'ArrowLeft' || e.key === 'PageUp') {
        if (pageIndex > 0) {
          e.preventDefault();
          const prevStack = cursorStack.slice(0, -1);
          const prevCursor = prevStack[prevStack.length - 1] ?? null;
          setCursorStack(prevStack);
          loadPage(prevCursor);
        }
      } else if (e.key === 'Enter') {
        e.preventDefault();
        pasteSelected(e.shiftKey);
      } else if (e.key === 'Escape') {
        e.preventDefault();
        invoke('hide_popup').catch(() => {});
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [items.length, nextCursor, pageIndex, cursorStack, loadPage, pasteSelected]);

  return (
    <div
      style={{
        height: '100vh',
        display: 'flex',
        flexDirection: 'column',
        padding: 14,
        gap: 10,
        overflow: 'hidden',
      }}
    >
      <header
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          padding: '4px 6px',
        }}
      >
        <h1 style={{ fontSize: '1.15rem' }}>Copse</h1>
        <span style={{ fontSize: '0.82rem', color: 'var(--text-muted)', fontWeight: 600 }}>
          {pageIndex + 1} / {totalPages}
        </span>
      </header>

      <div
        style={{
          flex: 1,
          overflowY: 'auto',
          display: 'flex',
          flexDirection: 'column',
          gap: 6,
        }}
      >
        {items.length === 0 ? (
          <div
            style={{
              padding: 24,
              textAlign: 'center',
              color: 'var(--text-muted)',
              fontSize: '0.9rem',
            }}
          >
            No clipboard items yet. Copy something to begin.
          </div>
        ) : (
          items.map((item, idx) => {
            const active = idx === selectedIndex;
            const text = item.text_content ?? '';
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => {
                  setSelectedIndex(idx);
                  invoke('paste_item', { id: item.id, plainText: false }).catch(() => {});
                }}
                style={{
                  textAlign: 'left',
                  cursor: 'pointer',
                  padding: '10px 12px',
                  borderRadius: 'var(--radius-inner)',
                  border: active
                    ? '1px solid var(--accent)'
                    : '1px solid var(--border-control)',
                  background: active ? 'var(--surface-well-focus)' : 'var(--surface-well)',
                  boxShadow: active ? 'var(--shadow-well-focus)' : 'none',
                  color: 'var(--text-primary)',
                  display: 'grid',
                  gap: 4,
                }}
              >
                <div
                  style={{
                    fontSize: '0.88rem',
                    lineHeight: 1.35,
                    display: '-webkit-box',
                    WebkitLineClamp: 3,
                    WebkitBoxOrient: 'vertical',
                    overflow: 'hidden',
                    wordBreak: 'break-word',
                  }}
                >
                  {text}
                </div>
                <div
                  style={{
                    display: 'flex',
                    justifyContent: 'space-between',
                    fontSize: '0.75rem',
                    color: 'var(--text-sub)',
                  }}
                >
                  <span>{item.source_app ?? 'Unknown'}</span>
                  <span>{text.length} chars</span>
                </div>
              </button>
            );
          })
        )}
      </div>

      <footer
        style={{
          display: 'flex',
          justifyContent: 'space-between',
          fontSize: '0.75rem',
          color: 'var(--text-sub)',
          padding: '2px 6px',
        }}
      >
        <span>Enter: Paste · Shift+Enter: Plain</span>
        <span>Esc: Close</span>
      </footer>
    </div>
  );
}
