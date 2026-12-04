import { useEffect, useRef } from 'react';
import timeline from '../../branding/timeline.json';
import { WORDMARK_PATHS } from './BrandLogo';

function bezier(arr: number[]) {
  return `cubic-bezier(${arr.join(',')})`;
}

export function BrandIntro({
  targetRef,
  onDone,
}: {
  targetRef: React.RefObject<HTMLDivElement | null>;
  onDone: () => void;
}) {
  const svgRef = useRef<SVGSVGElement>(null);

  useEffect(() => {
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const svg = svgRef.current;

    const finish = () => {
      onDone();
    };

    const onKeyOrClick = () => finish();
    window.addEventListener('keydown', onKeyOrClick, { once: true });

    if (reduced || !svg) {
      const t = setTimeout(finish, 260);
      return () => {
        clearTimeout(t);
        window.removeEventListener('keydown', onKeyOrClick);
      };
    }

    const anims: Animation[] = [];
    const targetRect = targetRef.current?.getBoundingClientRect();
    const viewCx = window.innerWidth / 2;
    const viewCy = window.innerHeight / 2;
    const endX = targetRect ? targetRect.left + targetRect.width / 2 - viewCx : 0;
    const endY = targetRect ? targetRect.top + targetRect.height / 2 - viewCy : 0;
    const endScale = targetRect ? targetRect.height / 128 : 0.3;

    // 1. BUILD: symbol elements
    timeline.symbolElements.forEach((el) => {
      const node = svg.getElementById(el.id);
      if (!node) return;
      const a = node.animate(
        [
          {
            opacity: 0,
            transform: `translate(${el.offset[0]}px, ${el.offset[1]}px) scale(${el.scaleFrom})`,
          },
          { opacity: 1, offset: 0.35 },
          { opacity: 1, transform: 'translate(0px, 0px) scale(1)' },
        ],
        {
          delay: el.staggerMs,
          duration: el.durationMs,
          easing: bezier(timeline.easing.easeOutBack),
          fill: 'both',
        },
      );
      anims.push(a);
    });

    // 2. GLIDE: whole lockup starts centered at 1.3x and glides to header target
    const glideAnim = svg.animate(
      [
        { transform: 'translate(0px, 0px) scale(1.3)' },
        { transform: `translate(${endX}px, ${endY}px) scale(${endScale})` },
      ],
      {
        delay: timeline.glide.startMs,
        duration: timeline.glide.endMs - timeline.glide.startMs,
        easing: bezier(timeline.easing.easeInOutQuart),
        fill: 'both',
      },
    );
    anims.push(glideAnim);

    // 3. TEXT: letters rise 40px left-to-right
    WORDMARK_PATHS.forEach((l, i) => {
      const node = svg.getElementById(l.id);
      if (!node) return;
      const a = node.animate(
        [
          { opacity: 0, transform: `translateY(${timeline.text.risePx}px)` },
          { opacity: 1, transform: 'translateY(0px)' },
        ],
        {
          delay: timeline.text.startMs + i * timeline.text.staggerMs,
          duration: timeline.text.durationMs,
          easing: bezier(timeline.easing.easeOutCubic),
          fill: 'both',
        },
      );
      anims.push(a);
    });

    // 4. LIFE: single diagonal sheen sweep over symbol
    const sheen = svg.getElementById('intro-sheen');
    if (sheen) {
      const a = sheen.animate(
        [
          { opacity: 0, transform: 'translateX(-140px) skewX(-20deg)' },
          { opacity: 0.45, offset: 0.3 },
          { opacity: 0, transform: 'translateX(160px) skewX(-20deg)' },
        ],
        {
          delay: timeline.life.startMs,
          duration: timeline.life.endMs - timeline.life.startMs,
          easing: bezier(timeline.easing.easeOutCubic),
          fill: 'both',
        },
      );
      anims.push(a);
    }

    const doneTimer = setTimeout(finish, timeline.introDurationMs + 60);

    return () => {
      clearTimeout(doneTimer);
      window.removeEventListener('keydown', onKeyOrClick);
      anims.forEach((a) => a.cancel());
    };
  }, [targetRef, onDone]);

  return (
    <div
      onClick={onDone}
      role="presentation"
      style={{
        position: 'fixed',
        inset: 0,
        zIndex: 100,
        display: 'grid',
        placeItems: 'center',
        pointerEvents: 'auto',
      }}
    >
      <svg
        ref={svgRef}
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 388 128"
        width="388"
        height="128"
        style={{ overflow: 'visible' }}
      >
        <defs>
          <clipPath id="intro-word-clip">
            <rect x="130" y="0" width="270" height="90" />
          </clipPath>
          <clipPath id="intro-sym-clip">
            <rect x="18" y="14" width="94" height="106" rx="18" />
          </clipPath>
        </defs>
        <g>
          <rect
            id="layer-back"
            x="18"
            y="14"
            width="68"
            height="82"
            rx="18"
            fill="var(--sage)"
            style={{ transformBox: 'fill-box', transformOrigin: 'center' }}
          />
          <rect
            id="layer-mid"
            x="30"
            y="26"
            width="68"
            height="82"
            rx="18"
            fill="var(--moss)"
            style={{ transformBox: 'fill-box', transformOrigin: 'center' }}
          />
          <rect
            id="layer-front"
            x="42"
            y="38"
            width="68"
            height="82"
            rx="18"
            fill="var(--accent)"
            style={{ transformBox: 'fill-box', transformOrigin: 'center' }}
          />
          <circle
            id="clasp-dot"
            cx="76"
            cy="64"
            r="11"
            fill="var(--cream)"
            style={{ transformBox: 'fill-box', transformOrigin: 'center' }}
          />
          <g clipPath="url(#intro-sym-clip)">
            <rect
              id="intro-sheen"
              x="0"
              y="0"
              width="44"
              height="140"
              fill="#ffffff"
              opacity="0"
            />
          </g>
        </g>
        <g clipPath="url(#intro-word-clip)">
          {WORDMARK_PATHS.map((l) => (
            <path key={l.id} id={l.id} d={l.d} fill="var(--text-heading)" opacity="0" />
          ))}
        </g>
      </svg>
    </div>
  );
}
