import React, { useRef, useState } from 'react';
import './components.css';

export function GlassCard({
  children,
  className = '',
}: {
  children: React.ReactNode;
  className?: string;
}) {
  const ref = useRef<HTMLDivElement>(null);

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    const el = ref.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    el.style.setProperty('--mx', `${e.clientX - r.left}px`);
    el.style.setProperty('--my', `${e.clientY - r.top}px`);
  };

  return (
    <div ref={ref} className={`copse-glass ${className}`} onPointerMove={handlePointerMove}>
      {children}
    </div>
  );
}

export function StepBadge({ step }: { step: number | string }) {
  return <span className="copse-step">{step}</span>;
}

export function Chip({
  label,
  pressed,
  onToggle,
}: {
  label: string;
  pressed: boolean;
  onToggle: () => void;
}) {
  return (
    <button type="button" className="copse-chip" aria-pressed={pressed} onClick={onToggle}>
      {label}
    </button>
  );
}

export function Segmented<T extends string>({
  options,
  value,
  onChange,
  ariaLabel,
}: {
  options: { label: string; value: T }[];
  value: T;
  onChange: (val: T) => void;
  ariaLabel: string;
}) {
  const activeIndex = Math.max(
    0,
    options.findIndex((o) => o.value === value),
  );

  return (
    <div
      className="copse-seg"
      role="radiogroup"
      aria-label={ariaLabel}
      style={{ gridTemplateColumns: `repeat(${options.length}, 1fr)` }}
    >
      <span
        className="copse-seg-thumb"
        style={{
          width: `calc((100% - 10px) / ${options.length})`,
          transform: `translateX(${activeIndex * 100}%)`,
        }}
      />
      {options.map((opt) => (
        <button
          key={opt.value}
          type="button"
          role="radio"
          aria-checked={opt.value === value}
          onClick={() => onChange(opt.value)}
        >
          {opt.label}
        </button>
      ))}
    </div>
  );
}

export function Button({
  variant = 'primary',
  children,
  onClick,
  type = 'button',
}: {
  variant?: 'primary' | 'secondary';
  children: React.ReactNode;
  onClick?: () => void;
  type?: 'button' | 'submit' | 'reset';
}) {
  return (
    <button
      type={type}
      className={`copse-btn ${variant === 'primary' ? 'copse-btn-primary' : 'copse-btn-secondary'}`}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

export function TextInput({
  id,
  label,
  ...props
}: React.InputHTMLAttributes<HTMLInputElement> & { id: string; label?: string }) {
  return (
    <div className="copse-field">
      {label && (
        <label className="copse-label" htmlFor={id}>
          {label}
        </label>
      )}
      <input id={id} className="copse-input" {...props} />
    </div>
  );
}

export function TextArea({
  id,
  label,
  ...props
}: React.TextareaHTMLAttributes<HTMLTextAreaElement> & { id: string; label?: string }) {
  return (
    <div className="copse-field">
      {label && (
        <label className="copse-label" htmlFor={id}>
          {label}
        </label>
      )}
      <textarea id={id} className="copse-textarea" {...props} />
    </div>
  );
}

export function CopyButton({
  text,
  label = 'Copy',
  doneLabel = 'Copied',
}: {
  text: string;
  label?: string;
  doneLabel?: string;
}) {
  const [done, setDone] = useState(false);

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      // Fallback ignored in preview
    }
    setDone(true);
    setTimeout(() => setDone(false), 2000);
  };

  return (
    <button type="button" className={`copse-copy ${done ? 'is-done' : ''}`} onClick={handleCopy}>
      {done ? doneLabel : label}
    </button>
  );
}

export function LivePill({ label }: { label: string }) {
  return (
    <span className="copse-live">
      <span className="copse-live-dot" />
      <span>{label}</span>
    </span>
  );
}

export function Dock({ children }: { children: React.ReactNode }) {
  return <nav className="copse-dock">{children}</nav>;
}

/* --- Derived Controls --- */

export function Toggle({
  label,
  checked,
  onChange,
}: {
  label: string;
  checked: boolean;
  onChange: (next: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      className="copse-toggle"
      onClick={() => onChange(!checked)}
    >
      <span className="copse-toggle-track">
        <span className="copse-toggle-thumb" />
      </span>
      <span>{label}</span>
    </button>
  );
}

export function Select({
  id,
  label,
  options,
  value,
  onChange,
}: {
  id: string;
  label?: string;
  options: { label: string; value: string }[];
  value: string;
  onChange: (val: string) => void;
}) {
  return (
    <div className="copse-field">
      {label && (
        <label className="copse-label" htmlFor={id}>
          {label}
        </label>
      )}
      <select
        id={id}
        className="copse-select"
        value={value}
        onChange={(e) => onChange(e.target.value)}
      >
        {options.map((o) => (
          <option key={o.value} value={o.value}>
            {o.label}
          </option>
        ))}
      </select>
    </div>
  );
}

export function Slider({
  id,
  label,
  min,
  max,
  value,
  onChange,
}: {
  id: string;
  label?: string;
  min: number;
  max: number;
  value: number;
  onChange: (val: number) => void;
}) {
  return (
    <div className="copse-field">
      {label && (
        <label className="copse-label" htmlFor={id}>
          {label} ({value})
        </label>
      )}
      <input
        id={id}
        type="range"
        className="copse-slider"
        min={min}
        max={max}
        value={value}
        onChange={(e) => onChange(Number(e.target.value))}
      />
    </div>
  );
}

export function ListRow({ children }: { children: React.ReactNode }) {
  return <div className="copse-row">{children}</div>;
}

export function TabBar<T extends string>({
  tabs,
  active,
  onChange,
}: {
  tabs: { label: string; value: T }[];
  active: T;
  onChange: (val: T) => void;
}) {
  return (
    <div className="copse-tabs" role="tablist">
      {tabs.map((t) => (
        <button
          key={t.value}
          type="button"
          role="tab"
          aria-selected={t.value === active}
          className="copse-tab"
          onClick={() => onChange(t.value)}
        >
          {t.label}
        </button>
      ))}
    </div>
  );
}
