import { useCallback, useEffect, useRef, useState } from 'react';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useVirtualizer } from '@tanstack/react-virtual';
import { BrandIntro } from '../components/BrandIntro';
import { BrandLogo } from '../components/BrandLogo';
import { maskSecretPreview } from '../utils/privacy';
import { extractColorSwatch, extractUrlDomain } from '../utils/preview';
import {
  Button,
  CopyButton,
  GlassCard,
  ListRow,
  Select,
  Slider,
  TabBar,
  TextArea,
  TextInput,
  Toggle,
} from '../components/ui';

type MainTab = 'history' | 'pinned' | 'trash' | 'settings' | 'storage';

interface ClipboardItem {
  id: number;
  kind: string;
  text_content: string | null;
  thumb_path: string | null;
  width: number | null;
  height: number | null;
  byte_size: number;
  source_app: string | null;
  pinned: boolean;
  files_missing: boolean;
}

interface ListItemsResponse {
  items: ClipboardItem[];
  next_cursor: { last_used_at: number; id: number } | null;
  total_count: number;
}

interface SettingDef {
  key: string;
  type: 'boolean' | 'number' | 'string' | 'select' | 'hotkey' | 'textarea';
  default: unknown;
  min?: number;
  max?: number;
  options?: { label: string; value: string }[];
  label: string;
  category: string;
  description: string;
}

interface StorageStats {
  db_bytes: number;
  images_bytes: number;
  total_items: number;
  trashed_items: number;
  pinned_items: number;
  limit_enabled: boolean;
  max_items: number;
  max_size_mb: number;
  warn_at_percent: number;
  usage_percent: number;
  limit_hit: boolean;
}

interface UpdateCheckResult {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  release_url: string;
  download_url: string | null;
  release_notes: string | null;
}

function formatBytes(bytes: number) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function MainWindow() {
  const [tab, setTab] = useState<MainTab>('history');
  const [items, setItems] = useState<ClipboardItem[]>([]);
  const [query, setQuery] = useState('');
  const [schema, setSchema] = useState<SettingDef[]>([]);
  const [settings, setSettings] = useState<Record<string, unknown>>({});
  const [settingError, setSettingError] = useState<string | null>(null);
  const [stats, setStats] = useState<StorageStats | null>(null);
  const [backupMsg, setBackupMsg] = useState<string | null>(null);
  const [confirmEmpty, setConfirmEmpty] = useState(false);
  const [confirmClearAll, setConfirmClearAll] = useState(false);
  const [showIntro, setShowIntro] = useState(false);
  const [transformStatus, setTransformStatus] = useState<{
    id: number;
    text: string;
    isError?: boolean;
  } | null>(null);
  const [updateChecking, setUpdateChecking] = useState(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResult | null>(null);
  const [updateError, setUpdateError] = useState<string | null>(null);

  const logoTargetRef = useRef<HTMLDivElement>(null);
  const parentRef = useRef<HTMLDivElement>(null);

  const applyAppearance = useCallback((s: Record<string, unknown>) => {
    const theme = s['appearance.theme'] === 'dark' ? 'dark' : 'light';
    const acrylic = s['appearance.acrylic'] !== false;
    document.documentElement.setAttribute('data-theme', theme);
    document.body.setAttribute('data-acrylic', acrylic ? 'true' : 'false');
  }, []);

  const loadList = useCallback(async (activeTab: MainTab, q: string) => {
    if (activeTab === 'settings' || activeTab === 'storage') return;
    try {
      const res =
        q.trim().length > 0
          ? await invoke<ListItemsResponse>('search', {
              query: q,
              filters: {
                pinned: activeTab === 'pinned' ? true : null,
                include_trash: activeTab === 'trash',
              },
              cursor: null,
              limit: 50,
            })
          : await invoke<ListItemsResponse>('list_items', {
              tab: activeTab,
              cursor: null,
              limit: 50,
            });
      setItems(res.items);
    } catch {
      // Ignore outside Tauri
    }
  }, []);

  const loadStats = useCallback(async () => {
    try {
      const s = await invoke<StorageStats>('get_storage_stats');
      setStats(s);
    } catch {
      // Ignore
    }
  }, []);

  useEffect(() => {
    void (async () => {
      try {
        const [sc, vals] = await Promise.all([
          invoke<SettingDef[]>('get_settings_schema'),
          invoke<Record<string, unknown>>('get_settings'),
        ]);
        setSchema(sc);
        setSettings(vals);
        applyAppearance(vals);
        const mode = vals['appearance.introAnimation'] ?? 'once';
        if (mode === 'every' || (mode === 'once' && !sessionStorage.getItem('copse_intro_played'))) {
          sessionStorage.setItem('copse_intro_played', '1');
          setShowIntro(true);
        }
      } catch {
        // Ignore
      }
    })();

    const unlisten = listen<Record<string, unknown>>('settings-changed', (ev) => {
      setSettings(ev.payload);
      applyAppearance(ev.payload);
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, [applyAppearance]);

  useEffect(() => {
    const timer = setTimeout(() => {
      if (tab === 'storage') {
        void loadStats();
      } else {
        void loadList(tab, query);
      }
    }, 80);
    return () => clearTimeout(timer);
  }, [tab, query, loadList, loadStats]);

  // eslint-disable-next-line react-hooks/incompatible-library
  const rowVirtualizer = useVirtualizer({
    count: items.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 82,
    overscan: 6,
  });

  const updateSetting = async (key: string, value: unknown) => {
    setSettingError(null);
    try {
      const next = await invoke<Record<string, unknown>>('set_setting', { key, value });
      setSettings(next);
      applyAppearance(next);
    } catch (err) {
      setSettingError(String(err));
    }
  };

  const resetSetting = async (key: string) => {
    setSettingError(null);
    try {
      const next = await invoke<Record<string, unknown>>('reset_setting', { key });
      setSettings(next);
      applyAppearance(next);
    } catch (err) {
      setSettingError(String(err));
    }
  };

  const categories = Array.from(new Set(schema.map((s) => s.category)));

  return (
    <main
      style={{
        height: '100vh',
        display: 'flex',
        flexDirection: 'column',
        maxWidth: 960,
        margin: '0 auto',
        padding: '20px 24px',
        gap: 16,
      }}
    >
      <header
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          flexWrap: 'wrap',
          gap: 12,
        }}
      >
        <div ref={logoTargetRef} style={{ opacity: showIntro ? 0 : 1 }}>
          <BrandLogo height={38} />
        </div>
        <TabBar
          active={tab}
          onChange={(next) => {
            setConfirmEmpty(false);
            setTab(next);
          }}
          tabs={[
            { label: 'History', value: 'history' },
            { label: 'Pinned', value: 'pinned' },
            { label: 'Trash', value: 'trash' },
            { label: 'Settings', value: 'settings' },
            { label: 'Storage', value: 'storage' },
          ]}
        />
      </header>

      {(tab === 'history' || tab === 'pinned' || tab === 'trash') && (
        <>
          <div style={{ display: 'flex', gap: 10, alignItems: 'center' }}>
            <div style={{ flex: 1 }}>
              <TextInput
                id="main-search"
                placeholder={`Search ${tab}...`}
                value={query}
                onChange={(e) => setQuery(e.target.value)}
              />
            </div>
            {tab === 'trash' && items.length > 0 && (
              <Button
                variant="secondary"
                onClick={() => {
                  if (!confirmEmpty) {
                    setConfirmEmpty(true);
                    return;
                  }
                  void invoke('empty_trash').then(() => {
                    setConfirmEmpty(false);
                    void loadList('trash', query);
                  });
                }}
              >
                {confirmEmpty ? 'Confirm Empty Trash' : 'Empty Trash'}
              </Button>
            )}
          </div>

          <div
            ref={parentRef}
            style={{
              flex: 1,
              overflowY: 'auto',
              paddingRight: 4,
            }}
          >
            <div
              style={{
                height: `${rowVirtualizer.getTotalSize()}px`,
                width: '100%',
                position: 'relative',
              }}
            >
              {rowVirtualizer.getVirtualItems().map((vRow) => {
                const item = items[vRow.index];
                if (!item) return null;
                const showSmartPreviews = settings['appearance.showSmartPreviews'] !== false;
                const showTransforms = settings['appearance.showTransforms'] !== false;
                const colorSwatch =
                  showSmartPreviews && (item.kind === 'text' || item.kind === 'html')
                    ? extractColorSwatch(item.text_content)
                    : null;
                const urlDomain =
                  showSmartPreviews && (item.kind === 'text' || item.kind === 'html')
                    ? extractUrlDomain(item.text_content)
                    : null;
                return (
                  <div
                    key={item.id}
                    style={{
                      position: 'absolute',
                      top: 0,
                      left: 0,
                      width: '100%',
                      transform: `translateY(${vRow.start}px)`,
                      paddingBottom: 8,
                    }}
                  >
                    <ListRow>
                      <div style={{ display: 'flex', alignItems: 'center', gap: 12, minWidth: 0 }}>
                        {item.kind === 'image' && item.thumb_path && (
                          <img
                            src={convertFileSrc(item.thumb_path)}
                            alt="Thumbnail"
                            loading="lazy"
                            style={{
                              width: 44,
                              height: 44,
                              objectFit: 'cover',
                              borderRadius: 'var(--radius-btn-sm)',
                              flexShrink: 0,
                            }}
                          />
                        )}
                        {colorSwatch && (
                          <span
                            aria-hidden="true"
                            title={colorSwatch}
                            style={{
                              width: 16,
                              height: 16,
                              borderRadius: 4,
                              background: colorSwatch,
                              border: '1px solid var(--border-control)',
                              flexShrink: 0,
                            }}
                          />
                        )}
                        <div style={{ minWidth: 0 }}>
                          <div
                            style={{
                              fontSize: '0.9rem',
                              whiteSpace: 'nowrap',
                              overflow: 'hidden',
                              textOverflow: 'ellipsis',
                              maxWidth: 480,
                            }}
                          >
                            {urlDomain && (
                              <span
                                style={{
                                  display: 'inline-block',
                                  padding: '1px 7px',
                                  marginRight: 6,
                                  borderRadius: 999,
                                  fontSize: '0.72rem',
                                  background: 'var(--surface-pill)',
                                  border: '1px solid var(--border-control)',
                                  color: 'var(--text-sub)',
                                }}
                              >
                                {urlDomain}
                              </span>
                            )}
                            {item.kind === 'image'
                              ? `Image (${item.width ?? 0} × ${item.height ?? 0})`
                              : maskSecretPreview(
                                  item.text_content ?? '',
                                  settings['privacy.maskSecrets'] === true,
                                  String(settings['privacy.maskCustomPatterns'] ?? ''),
                                )}
                          </div>
                          <div style={{ fontSize: '0.76rem', color: 'var(--text-sub)' }}>
                            {item.kind.toUpperCase()} · {item.source_app ?? 'Unknown'} ·{' '}
                            {formatBytes(item.byte_size)}
                            {item.files_missing ? ' · Missing file' : ''}
                          </div>
                        </div>
                      </div>

                      <div style={{ display: 'flex', gap: 8, flexShrink: 0, alignItems: 'center' }}>
                        {transformStatus?.id === item.id && (
                          <span
                            style={{
                              fontSize: '0.75rem',
                              color: transformStatus.isError
                                ? 'var(--accent)'
                                : 'var(--text-sub)',
                              maxWidth: 160,
                              whiteSpace: 'nowrap',
                              overflow: 'hidden',
                              textOverflow: 'ellipsis',
                            }}
                            title={transformStatus.text}
                          >
                            {transformStatus.text}
                          </span>
                        )}
                        {showTransforms && item.text_content && (
                          <select
                            aria-label="Transform and copy"
                            defaultValue=""
                            className="copse-select"
                            style={{ width: 'auto', padding: '6px 10px', fontSize: '0.78rem' }}
                            onChange={(e) => {
                              const selectEl = e.currentTarget;
                              const mode = selectEl.value;
                              const label =
                                selectEl.options[selectEl.selectedIndex]?.text ?? mode;
                              selectEl.value = '';
                              selectEl.blur();
                              if (!mode) return;
                              void invoke<string>('transform_and_paste', {
                                id: item.id,
                                mode,
                                pasteNow: false,
                              })
                                .then(() => {
                                  setTransformStatus({ id: item.id, text: `Copied (${label})` });
                                  window.setTimeout(() => {
                                    setTransformStatus((cur) =>
                                      cur?.id === item.id ? null : cur,
                                    );
                                  }, 2200);
                                })
                                .catch((err) => {
                                  setTransformStatus({
                                    id: item.id,
                                    text: String(err),
                                    isError: true,
                                  });
                                  window.setTimeout(() => {
                                    setTransformStatus((cur) =>
                                      cur?.id === item.id ? null : cur,
                                    );
                                  }, 3500);
                                });
                            }}
                          >
                            <option value="" disabled>
                              Transform…
                            </option>
                            <option value="trim">Trim</option>
                            <option value="uppercase">UPPERCASE</option>
                            <option value="lowercase">lowercase</option>
                            <option value="titlecase">Title Case</option>
                            <option value="json_prettify">JSON Prettify</option>
                          </select>
                        )}
                        {item.text_content && <CopyButton text={item.text_content} label="Copy" />}
                        {tab !== 'trash' ? (
                          <>
                            <Button
                              variant="secondary"
                              onClick={() =>
                                void invoke('toggle_pin', { id: item.id }).then(() =>
                                  loadList(tab, query),
                                )
                              }
                            >
                              {item.pinned ? 'Unpin' : 'Pin'}
                            </Button>
                            <Button
                              variant="secondary"
                              onClick={() =>
                                void invoke('trash_item', { id: item.id }).then(() =>
                                  loadList(tab, query),
                                )
                              }
                            >
                              Trash
                            </Button>
                          </>
                        ) : (
                          <>
                            <Button
                              variant="secondary"
                              onClick={() =>
                                void invoke('restore_item', { id: item.id }).then(() =>
                                  loadList(tab, query),
                                )
                              }
                            >
                              Restore
                            </Button>
                            <Button
                              variant="secondary"
                              onClick={() =>
                                void invoke('delete_permanently', { id: item.id }).then(() =>
                                  loadList(tab, query),
                                )
                              }
                            >
                              Delete
                            </Button>
                          </>
                        )}
                      </div>
                    </ListRow>
                  </div>
                );
              })}
            </div>
          </div>
        </>
      )}

      {tab === 'settings' && (
        <div style={{ flex: 1, overflowY: 'auto', display: 'grid', gap: 18, paddingBottom: 24 }}>
          {settingError && (
            <div
              style={{
                padding: '10px 14px',
                borderRadius: 'var(--radius-input)',
                background: 'var(--surface-well-focus)',
                border: '1px solid var(--accent)',
                fontSize: '0.88rem',
              }}
            >
              {settingError}
            </div>
          )}
          <GlassCard>
            <div
              style={{
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'space-between',
                gap: 12,
                flexWrap: 'wrap',
              }}
            >
              <div>
                <h2 style={{ fontSize: '1.1rem', marginBottom: 4 }}>Updates</h2>
                <div style={{ fontSize: '0.82rem', color: 'var(--text-muted)' }}>
                  {updateError
                    ? updateError
                    : updateInfo
                      ? updateInfo.update_available
                        ? `Update available: v${updateInfo.latest_version} (current: v${updateInfo.current_version})`
                        : `You are on the latest version (v${updateInfo.current_version}).`
                      : 'Check GitHub Releases for newer Copse installers.'}
                </div>
              </div>
              <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                {updateInfo?.update_available && (
                  <Button
                    variant="primary"
                    onClick={() => {
                      const url = updateInfo.download_url ?? updateInfo.release_url;
                      void invoke('open_external_url', { url }).catch((err) =>
                        setUpdateError(String(err)),
                      );
                    }}
                  >
                    Download v{updateInfo.latest_version}
                  </Button>
                )}
                <Button
                  variant="secondary"
                  onClick={() => {
                    if (updateChecking) return;
                    setUpdateChecking(true);
                    setUpdateError(null);
                    void invoke<UpdateCheckResult>('check_for_updates')
                      .then((res) => setUpdateInfo(res))
                      .catch((err) => setUpdateError(String(err)))
                      .finally(() => setUpdateChecking(false));
                  }}
                >
                  {updateChecking ? 'Checking…' : 'Check for Updates'}
                </Button>
              </div>
            </div>
          </GlassCard>
          {categories.map((cat) => (
            <GlassCard key={cat}>
              <h2 style={{ fontSize: '1.2rem', marginBottom: 14 }}>{cat}</h2>
              <div style={{ display: 'grid', gap: 14 }}>
                {schema
                  .filter((d) => d.category === cat)
                  .map((def) => {
                    const val = settings[def.key] ?? def.default;
                    return (
                      <div
                        key={def.key}
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          justifyContent: 'space-between',
                          gap: 16,
                          paddingBottom: 10,
                          borderBottom: '1px dashed var(--divider)',
                        }}
                      >
                        <div style={{ flex: 1 }}>
                          {def.type === 'boolean' && (
                            <Toggle
                              label={def.label}
                              checked={Boolean(val)}
                              onChange={(next) => void updateSetting(def.key, next)}
                            />
                          )}
                          {def.type === 'number' && (
                            <Slider
                              id={def.key}
                              label={def.label}
                              min={def.min ?? 1}
                              max={def.max ?? 100}
                              value={Number(val)}
                              onChange={(next) => void updateSetting(def.key, next)}
                            />
                          )}
                          {def.type === 'select' && (
                            <Select
                              id={def.key}
                              label={def.label}
                              value={String(val)}
                              options={def.options ?? []}
                              onChange={(next) => void updateSetting(def.key, next)}
                            />
                          )}
                          {(def.type === 'string' || def.type === 'hotkey') && (
                            <TextInput
                              id={def.key}
                              label={def.label}
                              value={String(val)}
                              onChange={(e) => void updateSetting(def.key, e.target.value)}
                            />
                          )}
                          {def.type === 'textarea' && (
                            <TextArea
                              id={def.key}
                              label={def.label}
                              value={String(val)}
                              onChange={(e) => void updateSetting(def.key, e.target.value)}
                            />
                          )}
                          <p style={{ fontSize: '0.78rem', color: 'var(--text-sub)', marginTop: 4 }}>
                            {def.description}
                          </p>
                        </div>
                        <Button variant="secondary" onClick={() => void resetSetting(def.key)}>
                          Reset
                        </Button>
                      </div>
                    );
                  })}
              </div>
            </GlassCard>
          ))}
        </div>
      )}

      {tab === 'storage' && (
        <GlassCard>
          <h2 style={{ fontSize: '1.25rem', marginBottom: 14 }}>Storage &amp; Backups</h2>
          {stats ? (
            <div style={{ display: 'grid', gap: 10, marginBottom: 18 }}>
              <ListRow>
                <span>Database size</span>
                <strong>{formatBytes(stats.db_bytes)}</strong>
              </ListRow>
              <ListRow>
                <span>Images on disk</span>
                <strong>{formatBytes(stats.images_bytes)}</strong>
              </ListRow>
              <ListRow>
                <span>Active items / Pinned / Trashed</span>
                <strong>
                  {stats.total_items} / {stats.pinned_items} / {stats.trashed_items}
                </strong>
              </ListRow>
              {stats.limit_enabled && (
                <ListRow>
                  <span>
                    Storage limit ({stats.total_items}/{stats.max_items} items · max{' '}
                    {stats.max_size_mb} MB)
                  </span>
                  <strong>
                    {stats.usage_percent}% {stats.limit_hit ? '· Limit Hit' : ''}
                  </strong>
                </ListRow>
              )}
            </div>
          ) : (
            <p style={{ color: 'var(--text-muted)', marginBottom: 14 }}>Loading stats...</p>
          )}
          <div style={{ display: 'flex', alignItems: 'center', gap: 12, flexWrap: 'wrap' }}>
            <Button
              variant="secondary"
              onClick={() =>
                void invoke('quick_clear', { scope: 'trash' }).then(() => loadStats())
              }
            >
              Empty Trash
            </Button>
            <Button
              variant="secondary"
              onClick={() =>
                void invoke('quick_clear', { scope: 'oldest_half' }).then(() => loadStats())
              }
            >
              Trim Oldest 50%
            </Button>
            <Button
              variant="secondary"
              onClick={() =>
                void invoke('quick_clear', { scope: 'purge_unpinned' }).then(() => loadStats())
              }
            >
              Purge Unpinned
            </Button>
            <Button
              variant="primary"
              onClick={() =>
                void invoke<string>('export_backup').then((dir) =>
                  setBackupMsg(`Backup saved to ${dir}`),
                )
              }
            >
              Export Backup
            </Button>
            <Button
              variant="secondary"
              onClick={() => {
                if (!confirmClearAll) {
                  setConfirmClearAll(true);
                  return;
                }
                void invoke('clear_all_history').then(() => {
                  setConfirmClearAll(false);
                  void loadStats();
                });
              }}
            >
              {confirmClearAll ? 'Confirm Clear All History' : 'Clear All History'}
            </Button>
            {backupMsg && (
              <span style={{ fontSize: '0.84rem', color: 'var(--text-muted)' }}>{backupMsg}</span>
            )}
          </div>
        </GlassCard>
      )}
      {showIntro && (
        <BrandIntro targetRef={logoTargetRef} onDone={() => setShowIntro(false)} />
      )}
    </main>
  );
}
