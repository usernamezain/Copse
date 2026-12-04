import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { BrandIntro } from '../components/BrandIntro';
import { BrandLogo } from '../components/BrandLogo';
import * as Icons from '../components/icons';
import {
  Button,
  Chip,
  CopyButton,
  Dock,
  GlassCard,
  ListRow,
  LivePill,
  Segmented,
  Select,
  Slider,
  StepBadge,
  TabBar,
  TextArea,
  TextInput,
  Toggle,
} from '../components/ui';

export function DesignPreview() {
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [acrylic, setAcrylic] = useState(true);
  const [chips, setChips] = useState<string[]>(['text', 'image']);
  const [seg, setSeg] = useState('15');
  const [tab, setTab] = useState('history');
  const [sliderVal, setSliderVal] = useState(15);
  const [selectVal, setSelectVal] = useState('substring');
  const [inputVal, setInputVal] = useState('');
  const [areaVal, setAreaVal] = useState('');
  const [replayIntro, setReplayIntro] = useState(false);
  const logoRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
  }, [theme]);

  useEffect(() => {
    document.body.setAttribute('data-acrylic', acrylic ? 'true' : 'false');
    invoke('set_acrylic', { enabled: acrylic }).catch(() => {
      // Ignore outside Tauri runtime
    });
  }, [acrylic]);

  const toggleChip = (id: string) => {
    setChips((prev) => (prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]));
  };

  return (
    <main style={{ maxWidth: 960, margin: '0 auto', padding: '36px 24px 100px' }}>
      <header
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          flexWrap: 'wrap',
          gap: 16,
          marginBottom: 28,
        }}
      >
        <div>
          <div ref={logoRef} style={{ opacity: replayIntro ? 0 : 1 }}>
            <BrandLogo height={42} />
          </div>
          <p style={{ color: 'var(--text-muted)', marginTop: 4 }}>
            Dev-only preview of tokens, core components, icons, and brand intro.
          </p>
        </div>
        <div style={{ display: 'flex', alignItems: 'center', gap: 16, flexWrap: 'wrap' }}>
          <Button variant="secondary" onClick={() => setReplayIntro(true)}>
            Replay Intro
          </Button>
          <Toggle label="Windows Acrylic" checked={acrylic} onChange={setAcrylic} />
          <Segmented
            ariaLabel="Theme"
            value={theme}
            onChange={(v) => setTheme(v as 'light' | 'dark')}
            options={[
              { label: 'Light', value: 'light' },
              { label: 'Dark', value: 'dark' },
            ]}
          />
        </div>
      </header>

      <div style={{ display: 'grid', gap: 22 }}>
        <GlassCard>
          <h2 style={{ display: 'flex', alignItems: 'center', gap: 12, marginBottom: 14 }}>
            <StepBadge step={1} />
            Core Components
          </h2>
          <div style={{ display: 'grid', gap: 20 }}>
            <div style={{ display: 'flex', flexWrap: 'wrap', gap: 10 }}>
              {['text', 'html', 'image', 'files'].map((kind) => (
                <Chip
                  key={kind}
                  label={kind.toUpperCase()}
                  pressed={chips.includes(kind)}
                  onToggle={() => toggleChip(kind)}
                />
              ))}
            </div>

            <Segmented
              ariaLabel="Items per page"
              value={seg}
              onChange={setSeg}
              options={[
                { label: '10', value: '10' },
                { label: '15', value: '15' },
                { label: '25', value: '25' },
                { label: '50', value: '50' },
              ]}
            />

            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 16 }}>
              <TextInput
                id="preview-input"
                label="Search shortcut"
                placeholder="Ctrl+Shift+V"
                value={inputVal}
                onChange={(e) => setInputVal(e.target.value)}
              />
              <Select
                id="preview-select"
                label="Match mode (Derived)"
                value={selectVal}
                onChange={setSelectVal}
                options={[
                  { label: 'Substring (FTS5)', value: 'substring' },
                  { label: 'Prefix', value: 'prefix' },
                ]}
              />
            </div>

            <TextArea
              id="preview-area"
              label="Ignored apps"
              placeholder="keepassxc.exe"
              value={areaVal}
              onChange={(e) => setAreaVal(e.target.value)}
            />

            <div style={{ display: 'flex', alignItems: 'center', gap: 12, flexWrap: 'wrap' }}>
              <Button variant="primary">Primary Sheen</Button>
              <Button variant="secondary">Secondary</Button>
              <CopyButton text="Copse clipboard sample" label="Copy sample" />
              <LivePill label="Listener active" />
            </div>
          </div>
        </GlassCard>

        <GlassCard>
          <h2 style={{ display: 'flex', alignItems: 'center', gap: 12, marginBottom: 14 }}>
            <StepBadge step={2} />
            Derived Controls (Awaiting Approval)
          </h2>
          <div style={{ display: 'grid', gap: 18 }}>
            <TabBar
              active={tab}
              onChange={setTab}
              tabs={[
                { label: 'History', value: 'history' },
                { label: 'Pinned', value: 'pinned' },
                { label: 'Trash', value: 'trash' },
              ]}
            />
            <Slider
              id="preview-slider"
              label="Items per page"
              min={5}
              max={50}
              value={sliderVal}
              onChange={setSliderVal}
            />
            <ListRow>
              <span>Sample clipboard item row (18px inner radius)</span>
              <CopyButton text="Sample row" label="Copy" />
            </ListRow>
          </div>
        </GlassCard>

        <GlassCard>
          <h2 style={{ display: 'flex', alignItems: 'center', gap: 12, marginBottom: 14 }}>
            <StepBadge step={3} />
            Animated Icons (24px grid, 1.75px stroke)
          </h2>
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: 10 }}>
            {Object.entries(Icons).map(([name, IconComp]) => (
              <button
                key={name}
                type="button"
                className="copse-chip"
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: 8,
                  padding: '8px 12px',
                }}
              >
                <IconComp size={18} />
                <span style={{ fontSize: '0.78rem' }}>{name.replace('Icon', '')}</span>
              </button>
            ))}
          </div>
        </GlassCard>
      </div>

      {replayIntro && <BrandIntro targetRef={logoRef} onDone={() => setReplayIntro(false)} />}

      <div style={{ position: 'fixed', left: '50%', bottom: 20, transform: 'translateX(-50%)' }}>
        <Dock>
          <button type="button">History</button>
          <button type="button">Pinned</button>
          <button type="button">Settings</button>
          <button type="button" className="is-cta">
            Open Popup
          </button>
        </Dock>
      </div>
    </main>
  );
}
