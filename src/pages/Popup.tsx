import { useCallback, useEffect, useRef, useState } from 'react';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { TabBar } from '../components/ui';
import { maskSecretPreview } from '../utils/privacy';
import { extractColorSwatch, extractUrlDomain } from '../utils/preview';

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

interface StorageStats {
  total_items: number;
  trashed_items: number;
  limit_enabled: boolean;
  max_items: number;
  usage_percent: number;
  limit_hit: boolean;
}

type PopupTab = 'history' | 'pinned';
type KindFilter = '' | 'text' | 'html' | 'image' | 'files';

const DEFAULT_PAGE_SIZE = 15;

function highlightText(text: string, query: string) {
  const q = query.trim();
  if (!q) return text;
  const lower = text.toLowerCase();
  const qLower = q.toLowerCase();
  const idx = lower.indexOf(qLower);
  if (idx === -1) return text;
  const before = text.slice(0, idx);
  const match = text.slice(idx, idx + q.length);
  const after = text.slice(idx + q.length);
  return (
    <>
      {before}
      <mark
        style={{
          background: 'var(--sage)',
          color: 'var(--ink)',
          borderRadius: 4,
          padding: '0 2px',
        }}
      >
        {match}
      </mark>
      {after}
    </>
  );
}

export function Popup() {
  const [tab, setTab] = useState<PopupTab>('history');
  const [query, setQuery] = useState('');
  const [kindFilter, setKindFilter] = useState<KindFilter>('');
  const [items, setItems] = useState<ClipboardItem[]>([]);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const [cursorStack, setCursorStack] = useState<(Cursor | null)[]>([null]);
  const [nextCursor, setNextCursor] = useState<Cursor | null>(null);
  const [totalCount, setTotalCount] = useState(0);
  const [pageSize, setPageSize] = useState(DEFAULT_PAGE_SIZE);
  const [maskSecrets, setMaskSecrets] = useState(false);
  const [maskCustom, setMaskCustom] = useState('');
  const [paused, setPaused] = useState(false);
  const [storageAlert, setStorageAlert] = useState<StorageStats | null>(null);
  const searchInputRef = useRef<HTMLInputElement>(null);

  const pageIndex = cursorStack.length - 1;
  const totalPages = Math.max(1, Math.ceil(totalCount / pageSize));
  const currentCursor = cursorStack[pageIndex] ?? null;

  const loadPage = useCallback(
    async (
      targetTab: PopupTab,
      searchQuery: string,
      kind: KindFilter,
      cursor: Cursor | null,
      limit: number,
    ) => {
      try {
        const useSearch = searchQuery.trim().length > 0 || kind !== '';
        const res = useSearch
          ? await invoke<ListItemsResponse>('search', {
              query: searchQuery,
              filters: {
                kind: kind || null,
                pinned: targetTab === 'pinned' ? true : null,
                include_trash: false,
              },
              cursor,
              limit,
            })
          : await invoke<ListItemsResponse>('list_items', {
              tab: targetTab,
              cursor,
              limit,
            });
        setItems(res.items);
        setNextCursor(res.next_cursor);
        setTotalCount(res.total_count);
        setSelectedIndex((i) => Math.min(i, Math.max(0, res.items.length - 1)));
      } catch {
        // Ignore errors in preview
      }
    },
    [],
  );

  const switchTab = useCallback(
    (nextTab: PopupTab) => {
      setTab(nextTab);
      setCursorStack([null]);
      setSelectedIndex(0);
      void loadPage(nextTab, query, kindFilter, null, pageSize);
    },
    [loadPage, query, kindFilter, pageSize],
  );

  useEffect(() => {
    const applySettings = (s: Record<string, unknown>) => {
      const theme = s['appearance.theme'] === 'dark' ? 'dark' : 'light';
      const acrylic = s['appearance.acrylic'] !== false;
      const perPage = Number(s['popup.itemsPerPage'] ?? 15);
      document.documentElement.setAttribute('data-theme', theme);
      document.body.setAttribute('data-acrylic', acrylic ? 'true' : 'false');
      if (Number.isFinite(perPage) && perPage >= 5 && perPage <= 50) {
        setPageSize(perPage);
      }
      setMaskSecrets(s['privacy.maskSecrets'] === true);
      setMaskCustom(String(s['privacy.maskCustomPatterns'] ?? ''));
      setPaused(s['capture.paused'] === true);
    };

    const refreshStats = () => {
      void invoke<StorageStats>('get_storage_stats')
        .then((st) => setStorageAlert(st.limit_hit ? st : null))
        .catch(() => {});
    };

    void invoke<Record<string, unknown>>('get_settings')
      .then(applySettings)
      .catch(() => {
        document.body.setAttribute('data-acrylic', 'true');
      });
    refreshStats();

    const unlistenOpen = listen('popup-opened', () => {
      document.body.removeAttribute('data-hidden');
      setTab('history');
      setQuery('');
      setKindFilter('');
      setCursorStack([null]);
      setSelectedIndex(0);
      refreshStats();
      searchInputRef.current?.focus();
    });

    const onVisChange = () => {
      if (document.hidden) {
        document.body.setAttribute('data-hidden', 'true');
      } else {
        document.body.removeAttribute('data-hidden');
      }
    };
    document.addEventListener('visibilitychange', onVisChange);

    const unlistenSettings = listen<Record<string, unknown>>('settings-changed', (ev) => {
      applySettings(ev.payload);
    });

    return () => {
      document.removeEventListener('visibilitychange', onVisChange);
      void unlistenOpen.then((fn) => fn());
      void unlistenSettings.then((fn) => fn());
    };
  }, []);

  // Debounced search (100ms) & initial load
  useEffect(() => {
    const timer = setTimeout(() => {
      void loadPage(tab, query, kindFilter, null, pageSize);
    }, 100);
    return () => clearTimeout(timer);
  }, [tab, query, kindFilter, pageSize, loadPage]);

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
      } else if (e.key === 'PageDown') {
        if (nextCursor) {
          e.preventDefault();
          setCursorStack((s) => [...s, nextCursor]);
          setSelectedIndex(0);
          void loadPage(tab, query, kindFilter, nextCursor, pageSize);
        }
      } else if (e.key === 'PageUp') {
        if (pageIndex > 0) {
          e.preventDefault();
          const prevStack = cursorStack.slice(0, -1);
          const prevCursor = prevStack[prevStack.length - 1] ?? null;
          setCursorStack(prevStack);
          setSelectedIndex(0);
          void loadPage(tab, query, kindFilter, prevCursor, pageSize);
        }
      } else if (
        (e.key === 'p' || e.key === 'P') &&
        document.activeElement !== searchInputRef.current
      ) {
        const item = items[selectedIndex];
        if (!item) return;
        e.preventDefault();
        void invoke('toggle_pin', { id: item.id }).then(() =>
          loadPage(tab, query, kindFilter, currentCursor, pageSize),
        );
      } else if (
        e.key === 'Delete' &&
        document.activeElement !== searchInputRef.current
      ) {
        const item = items[selectedIndex];
        if (!item) return;
        e.preventDefault();
        void invoke('trash_item', { id: item.id }).then(() =>
          loadPage(tab, query, kindFilter, currentCursor, pageSize),
        );
      } else if (e.ctrlKey && e.key >= '1' && e.key <= '9') {
        const idx = Number(e.key) - 1;
        const target = items[idx];
        if (target) {
          e.preventDefault();
          void invoke('paste_item', { id: target.id, plainText: e.shiftKey });
        }
      } else if (e.key === 'Enter') {
        e.preventDefault();
        void pasteSelected(e.shiftKey);
      } else if (e.key === 'Escape') {
        e.preventDefault();
        if (query) {
          setQuery('');
          setCursorStack([null]);
        } else {
          invoke('hide_popup').catch(() => {});
        }
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [
    tab,
    query,
    kindFilter,
    items,
    selectedIndex,
    nextCursor,
    pageIndex,
    cursorStack,
    currentCursor,
    pageSize,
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
        gap: 8,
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
        <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          {paused && (
            <span style={{ fontSize: '0.75rem', color: 'var(--accent)', fontWeight: 600 }}>
              Paused
            </span>
          )}
          <span style={{ fontSize: '0.82rem', color: 'var(--text-muted)', fontWeight: 600 }}>
            {pageIndex + 1} / {totalPages}
          </span>
          <button
            type="button"
            className="copse-chip"
            onClick={() => void invoke('open_main_window')}
            style={{ padding: '4px 10px', fontSize: '0.76rem' }}
          >
            Main
          </button>
        </div>
      </header>

      <input
        ref={searchInputRef}
        type="search"
        className="copse-input"
        placeholder="Search clipboard history..."
        aria-label="Search clipboard history"
        value={query}
        onChange={(e) => {
          setQuery(e.target.value);
          setCursorStack([null]);
        }}
        style={{ padding: '8px 12px', fontSize: '0.88rem' }}
      />

      <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
        {(
          [
            ['', 'All'],
            ['text', 'Text'],
            ['html', 'Rich'],
            ['image', 'Image'],
            ['files', 'Files'],
          ] as [KindFilter, string][]
        ).map(([val, label]) => (
          <button
            key={label}
            type="button"
            className="copse-chip"
            aria-pressed={kindFilter === val}
            onClick={() => {
              setKindFilter(val);
              setCursorStack([null]);
            }}
            style={{ padding: '4px 10px', fontSize: '0.76rem' }}
          >
            {label}
          </button>
        ))}
      </div>

      {storageAlert && (
        <div
          role="alert"
          style={{
            padding: '8px 10px',
            borderRadius: 'var(--radius-input)',
            background: 'var(--surface-well-focus)',
            border: '1px solid var(--accent)',
            display: 'grid',
            gap: 6,
            fontSize: '0.76rem',
          }}
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', fontWeight: 600 }}>
            <span>
              Storage at {storageAlert.usage_percent}% ({storageAlert.total_items}/
              {storageAlert.max_items})
            </span>
            <span>{storageAlert.trashed_items} in Trash</span>
          </div>
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
            {(
              [
                ['trash', 'Empty Trash'],
                ['oldest_half', 'Trim Oldest 50%'],
                ['purge_unpinned', 'Purge Unpinned'],
              ] as const
            ).map(([scope, label]) => (
              <button
                key={scope}
                type="button"
                className="copse-chip"
                onClick={() => {
                  void invoke('quick_clear', { scope }).then(async () => {
                    await loadPage(tab, query, kindFilter, null, pageSize);
                    const st = await invoke<StorageStats>('get_storage_stats');
                    setStorageAlert(st.limit_hit ? st : null);
                  });
                }}
                style={{ padding: '2px 8px', fontSize: '0.72rem' }}
              >
                {label}
              </button>
            ))}
          </div>
        </div>
      )}

      <div
        role="listbox"
        aria-label="Clipboard items"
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
            {query
              ? 'No matching items found.'
              : tab === 'pinned'
                ? 'No pinned items yet. Press P to pin.'
                : 'No clipboard items yet.'}
          </div>
        ) : (
          items.map((item, idx) => {
            const active = idx === selectedIndex;
            const text = item.text_content ?? '';
            const colorSwatch =
              item.kind === 'text' || item.kind === 'html' ? extractColorSwatch(text) : null;
            const urlDomain =
              item.kind === 'text' || item.kind === 'html' ? extractUrlDomain(text) : null;
            return (
              <button
                key={item.id}
                type="button"
                role="option"
                aria-selected={active}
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
                    <div style={{ minWidth: 0 }}>
                      <div style={{ fontSize: '0.85rem', color: 'var(--text-primary)' }}>
                        Image · {item.width ?? 0} × {item.height ?? 0}
                      </div>
                      {text && (
                        <div
                          style={{
                            fontSize: '0.74rem',
                            color: 'var(--text-muted)',
                            whiteSpace: 'nowrap',
                            overflow: 'hidden',
                            textOverflow: 'ellipsis',
                            maxWidth: 300,
                          }}
                        >
                          OCR: {highlightText(maskSecretPreview(text, maskSecrets, maskCustom), query)}
                        </div>
                      )}
                    </div>
                  </div>
                ) : (
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'flex-start',
                      gap: 8,
                    }}
                  >
                    {colorSwatch && (
                      <span
                        aria-hidden="true"
                        title={colorSwatch}
                        style={{
                          width: 14,
                          height: 14,
                          borderRadius: 4,
                          background: colorSwatch,
                          border: '1px solid var(--border-control)',
                          flexShrink: 0,
                          marginTop: 2,
                        }}
                      />
                    )}
                    <div
                      style={{
                        fontSize: '0.88rem',
                        lineHeight: 1.35,
                        display: '-webkit-box',
                        WebkitLineClamp: 3,
                        WebkitBoxOrient: 'vertical',
                        overflow: 'hidden',
                        wordBreak: 'break-word',
                        flex: 1,
                        minWidth: 0,
                      }}
                    >
                      {urlDomain && (
                        <span
                          style={{
                            display: 'inline-block',
                            padding: '1px 6px',
                            marginRight: 6,
                            borderRadius: 999,
                            fontSize: '0.7rem',
                            background: 'var(--surface-pill)',
                            border: '1px solid var(--border-control)',
                            color: 'var(--text-sub)',
                            verticalAlign: 'middle',
                          }}
                        >
                          {urlDomain}
                        </span>
                      )}
                      {highlightText(maskSecretPreview(text, maskSecrets, maskCustom), query)}
                    </div>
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
                    {idx < 9 ? `Ctrl+${idx + 1} · ` : ''}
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

      {items[selectedIndex] &&
        (items[selectedIndex].kind === 'text' || items[selectedIndex].kind === 'html') && (
          <div
            style={{
              display: 'flex',
              gap: 4,
              flexWrap: 'wrap',
              padding: '2px 2px 0',
            }}
          >
            {(
              [
                ['trim', 'Trim'],
                ['uppercase', 'UPPER'],
                ['lowercase', 'lower'],
                ['titlecase', 'Title'],
                ['json_prettify', 'JSON'],
              ] as const
            ).map(([mode, label]) => (
              <button
                key={mode}
                type="button"
                className="copse-chip"
                onClick={() => {
                  const target = items[selectedIndex];
                  if (target) {
                    void invoke('transform_and_paste', {
                      id: target.id,
                      mode,
                      pasteNow: true,
                    });
                  }
                }}
                style={{ padding: '2px 8px', fontSize: '0.7rem' }}
              >
                {label}
              </button>
            ))}
          </div>
        )}

      <footer
        style={{
          display: 'flex',
          justifyContent: 'space-between',
          fontSize: '0.74rem',
          color: 'var(--text-sub)',
          padding: '2px 4px',
        }}
      >
        <span>Enter / Ctrl+1..9: Paste · PgUp/Dn: Page</span>
        <span>Tab: Switch · Esc: Clear/Close</span>
      </footer>
    </div>
  );
}
