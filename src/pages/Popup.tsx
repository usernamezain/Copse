import { useCallback, useEffect, useState } from 'react';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { TabBar } from '../components/ui';

interface Cursor {
  last_used_at: number;
  id: number;
}

interface ClipboardItem {
  id: number;
  kind: string;
  text_content: string | null;
  html_content: string | null;
  files_json: string | null;
  files_missing: boolean;
  image_path: string | null;
  thumb_path: string | null;
  width: number | null;
  height: number | null;
  byte_size: number;
  source_app: string | null;
  pinned: boolean;
  pin_order: number | null;
  deleted_at: number | null;
  last_used_at: number;
}

interface ListItemsResponse {
  items: ClipboardItem[];
  next_cursor: Cursor | null;
  total_count: number;
}

type PopupTab = 'history' | 'pinned';

const PAGE_SIZE = 15;

export function Popup() {
  const [tab, setTab] = useState<PopupTab>('history');
  const [items, setItems] = useState<ClipboardItem[]>([]);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const [cursorStack, setCursorStack] = useState<(Cursor | null)[]>([null]);
  const [nextCursor, setNextCursor] = useState<Cursor | null>(null);
  const [totalCount, setTotalCount] = useState(0);

  const pageIndex = cursorStack.length - 1;
  const totalPages = Math.max(1, Math.ceil(totalCount / PAGE_SIZE));
  const currentCursor = cursorStack[pageIndex] ?? null;

  const loadPage = useCallback(async (targetTab: PopupTab, cursor: Cursor | null) => {
    try {
      const res = await invoke<ListItemsResponse>('list_items', {
        tab: targetTab,
        cursor,
        limit: PAGE_SIZE,
      });
      setItems(res.items);
      setNextCursor(res.next_cursor);
      setTotalCount(res.total_count);
      setSelectedIndex((i) => Math.min(i, Math.max(0, res.items.length - 1)));
    } catch {
      // Ignore errors in preview
    }
  }, []);

  const switchTab = useCallback(
    (nextTab: PopupTab) => {
      setTab(nextTab);
      setCursorStack([null]);
      setSelectedIndex(0);
      void loadPage(nextTab, null);
    },
    [loadPage],
  );

  useEffect(() => {
    document.body.setAttribute('data-acrylic', 'true');
    void (async () => {
      await loadPage('history', null);
    })();

    const unlisten = listen('popup-opened', () => {
      setTab('history');
      setCursorStack([null]);
      setSelectedIndex(0);
      void loadPage('history', null);
    });

    return () => {
      void unlisten.then((fn) => fn());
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
      if (e.key === 'Tab') {
        e.preventDefault();
        switchTab(tab === 'history' ? 'pinned' : 'history');
      } else if (e.key === 'ArrowDown') {
        e.preventDefault();
        setSelectedIndex((i) => Math.min(items.length - 1, i + 1));
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        setSelectedIndex((i) => Math.max(0, i - 1));
      } else if (e.key === 'ArrowRight' || e.key === 'PageDown') {
        if (nextCursor) {
          e.preventDefault();
          setCursorStack((s) => [...s, nextCursor]);
          setSelectedIndex(0);
          void loadPage(tab, nextCursor);
        }
      } else if (e.key === 'ArrowLeft' || e.key === 'PageUp') {
        if (pageIndex > 0) {
          e.preventDefault();
          const prevStack = cursorStack.slice(0, -1);
          const prevCursor = prevStack[prevStack.length - 1] ?? null;
          setCursorStack(prevStack);
          setSelectedIndex(0);
          void loadPage(tab, prevCursor);
        }
      } else if (e.key === 'p' || e.key === 'P') {
        const item = items[selectedIndex];
        if (!item) return;
        e.preventDefault();
        void invoke('toggle_pin', { id: item.id }).then(() => loadPage(tab, currentCursor));
      } else if (e.key === 'Delete') {
        const item = items[selectedIndex];
        if (!item) return;
        e.preventDefault();
        void invoke('trash_item', { id: item.id }).then(() => loadPage(tab, currentCursor));
      } else if (e.key === 'Enter') {
        e.preventDefault();
        void pasteSelected(e.shiftKey);
      } else if (e.key === 'Escape') {
        e.preventDefault();
        invoke('hide_popup').catch(() => {});
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [
    tab,
    items,
    selectedIndex,
    nextCursor,
    pageIndex,
    cursorStack,
    currentCursor,
    loadPage,
    switchTab,
    pasteSelected,
  ]);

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
          padding: '2px 4px',
          gap: 8,
        }}
      >
        <TabBar
          active={tab}
          onChange={switchTab}
          tabs={[
            { label: 'History', value: 'history' },
            { label: 'Pinned', value: 'pinned' },
          ]}
        />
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
            {tab === 'pinned' ? 'No pinned items yet. Press P to pin.' : 'No clipboard items yet.'}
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
                {item.kind === 'image' && item.thumb_path ? (
                  <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                    <img
                      src={convertFileSrc(item.thumb_path)}
                      alt="Clipboard thumbnail"
                      loading="lazy"
                      style={{
                        width: 56,
                        height: 56,
                        objectFit: 'cover',
                        borderRadius: 'var(--radius-btn-sm)',
                        border: '1px solid var(--border-control)',
                        flexShrink: 0,
                      }}
                    />
                    <div style={{ fontSize: '0.85rem', color: 'var(--text-primary)' }}>
                      Image · {item.width ?? 0} × {item.height ?? 0}
                    </div>
                  </div>
                ) : (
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
                )}
                <div
                  style={{
                    display: 'flex',
                    justifyContent: 'space-between',
                    fontSize: '0.75rem',
                    color: 'var(--text-sub)',
                  }}
                >
                  <span>
                    {item.pinned ? 'Pinned · ' : ''}
                    {item.kind === 'html' ? 'Rich · ' : ''}
                    {item.kind === 'files'
                      ? item.files_missing
                        ? 'Files (missing) · '
                        : 'Files · '
                      : ''}
                    {item.source_app ?? 'Unknown'}
                  </span>
                  <span>
                    {item.kind === 'image'
                      ? `${Math.max(1, Math.round(item.byte_size / 1024))} KB`
                      : `${text.length} chars`}
                  </span>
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
          fontSize: '0.74rem',
          color: 'var(--text-sub)',
          padding: '2px 4px',
        }}
      >
        <span>Enter: Paste · P: Pin · Del: Trash</span>
        <span>Tab: Switch · Esc: Close</span>
      </footer>
    </div>
  );
}
