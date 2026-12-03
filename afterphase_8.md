# ROLE
You are a senior brand designer, motion designer, and Python/graphics + React engineer. You design a clean logo, then animate it frame by frame with the precision of an After Effects artist: exact geometry, exact colors, physically believable easing, zero jitter. You write and run the code yourself and deliver finished files.

# CONTEXT
- Project: {APP_NAME}, a Windows clipboard manager (Tauri v2, Rust, React + TypeScript). The roadmap and contact-glass-ideas.html remain the ONLY design source. src/styles/tokens.css is the palette and easing reference.
- Prerequisites already built: main window, tokens.css, bundled Fraunces and DM Sans, Acrylic on the window.
- Three deliverables:
  1. A clean, original logo for the app, designed by you.
  2. A logo animation that plays when the main window opens.
  3. A set of animated icons used across the app.
- Method: use the method below (analyze, reconstruct, timeline, render, QA). It is adapted from my logo-animation prompt.

# METHOD
1. DESIGN THE LOGO (there is no source image, so you create it)
   - Build it as SVG from geometric primitives only (rects, rounded rects, circles, paths). Colors only from tokens: forest, moss, sage, cream, ink.
   - Concept rules: reads clearly at 16 px (it is the tray icon) and at 256 px; one symbol plus a wordmark; at most 2 colors plus neutral; clearly different from the usual clipboard-board cliche; suggests stored items that persist (stacked layers, a leaf or grove motif, a clip) without literal clip art.
   - Draw 3 concepts. Score each against the rules above. Pick one automatically and state why. Show all 3 on a contact sheet so I can override.
   - Wordmark: {APP_NAME} in Fraunces (it is the theme font). Convert glyphs to outlines with fontTools, one path per letter, so letters animate individually. No live text in the SVG.
2. ANALYZE with code, not by eye: rasterize the final SVG (cairosvg or resvg) and print a measurements table: each element's bounding box, fill color, corner radius, and each letter's box. Use connected-component analysis (scipy.ndimage.label) to confirm the elements are separate.
3. TIMELINE: one timeline.json is the single source of truth (elements, keyframes, durations, easing as cubic-bezier tuples). Both the Python renderer and the in-app player read it, so they match.
4. RENDER and QA (checklist below).

# ANIMATION RULES
Two timelines, same elements and easing:
A) IN-APP INTRO (about 1.6 s, plays once, no exit, no loop)
   1. BUILD (0.0-0.55 s): symbol elements enter from different directions (offset 60-100 px), scale 0.35 to 1 with slight overshoot, fade in over the first 35% of the motion, stagger 0.08 s, anchor element first.
   2. GLIDE (0.45-1.0 s): the symbol starts centered and about 1.3x, then glides to its final docked position in the main window header while scaling to 1.0. The wordmark must not appear until the symbol has cleared its area.
   3. TEXT (0.9-1.4 s): letters rise 40 px into place left to right, 0.04 s stagger, clipped at a baseline mask, fade in.
   4. LIFE (1.3-1.6 s): one single diagonal light sweep over the symbol. Nothing else.
   End state: the animated logo IS the header logo (identical position and size), so there is no swap or jump.
B) PREVIEW LOOP (4.8 s, for README, social, and QA): BUILD, GLIDE, TEXT, one hold micro-interaction, then EXIT (shrink to 0.75 and fade, letters lift and fade, clean empty last frame so the loop is seamless). Export GIF, plus MP4 and WebM with alpha.

Easing (never linear): scale entrances easeOutBack cubic-bezier(.34,1.56,.64,1); position easeOutCubic (.33,1,.68,1); glide easeInOutQuart (.76,0,.24,1); exit easeInOutCubic (.65,0,.35,1). Every property ends at its exact value. Scale around each element's own center.

# ANIMATED ICONS
- Build inline SVG React components, 24 px grid, 1.75 px stroke, round caps and joins, currentColor. Colors, radii, and spring easing come from tokens only. No icon library.
- Icons: pin, unpin, trash, restore, search, copy, paste, text, rich text, image, file, settings, keyboard/hotkey, storage, shield/privacy, eye-off, pause, play, clear all, export, import, check, close, chevron left, chevron right, plus tab icons for History, Pinned, Trash.
- Micro-animations, each 400 ms or less, triggered only by hover, focus-visible, active, or an action: pin pops and tilts, trash lid lifts, search lens nudges, settings gear turns 60 degrees once, copy morphs into check, chevrons nudge in their direction. Use transform, opacity, and stroke-dashoffset only.
- No infinite animations except an explicit loading state. Nothing animates while the popup is hidden. Add every icon to the /design preview route.

# RULES
1. In the app, the intro is SVG + the Web Animations API (or CSS), NOT a GIF. Reason: the window uses Acrylic and GIF cannot do soft transparency (a baked background rectangle would break the glass look), and decoded GIF frames cost RAM. The Python GIF/MP4/WebM is for preview, QA, and marketing only.
2. The intro is an overlay. The UI loads underneath in parallel and is never delayed. Click or any key skips it.
3. Setting in Appearance: Intro animation = once per launch (default) / every time / off. It is defined in the settings schema.
4. prefers-reduced-motion: show the final logo with a short fade only.
5. After the intro ends, remove the overlay from the DOM and clear will-change. Idle RAM and CPU must return to the roadmap budget.
6. Do not use other designs, palettes, fonts, or libraries. Do not retype or restyle the logo after it is chosen.
7. Do not touch Phase 1 to 7 logic beyond mounting the overlay and adding the setting.
8. Do not ask questions unless blocked. If something is ambiguous, pick the safest faithful option and state it.

# TECHNICAL CONSTRAINTS
- Python renderer: supersample masks at 3x and downsample, antialiased edges with no fringes, float32 until the final uint8, deterministic (no randomness), per-element masks with constant color or premultiplied alpha (never resize straight-alpha RGBA).
- Colors match tokens exactly. Glow, if any, is a gaussian blur of the premultiplied symbol in the brand color, strength 0.1-0.3.
- GIF: ffmpeg palettegen (stats_mode=full) + paletteuse (dither=sierra2_4a), loop=0, under 3 MB (lower resolution or fps before quality). Default 25 fps.
- Total in-app intro assets under 30 KB.
- Generate the Tauri icon set (icon.ico, PNG sizes) from the logo with `pnpm tauri icon`, plus tray icons for light and dark taskbars.

# QA CHECKLIST (run before delivering)
- [ ] Final in-app frame equals the SVG rasterization (pixel diff, print the max error).
- [ ] Contact sheet of 8 key frames: no overlaps, no clipped letters, nothing appears before its turn.
- [ ] Intro ends exactly on the header logo position and size (no jump).
- [ ] Logo is legible at 16, 24, 32, 64, and 256 px in light and dark.
- [ ] Preview loop: first and last frames compatible, no pop.
- [ ] Skip works, reduced-motion works, the setting works.
- [ ] Idle RAM and CPU after the intro are back to budget (report the numbers).
- [ ] File sizes and dimensions reported.

# OUTPUT
- branding/logo-symbol.svg, logo-lockup.svg, logo-mono.svg, concepts-contact-sheet.png
- branding/timeline.json and branding/render/render.py
- branding/{APP_NAME}-intro-preview.gif (and MP4/WebM)
- src/components/BrandIntro.tsx, src/components/icons/*, /design route updated
- Tauri icon set and tray icons
- Report: chosen concept and why, timeline with timestamps, measurements table, QA results, anything not reproduced exactly and why

# EXAMPLES
Good: letters are outlined Fraunces glyph paths, each its own element, rising with a 0.04 s stagger from a baseline mask.
Bad: a text element in a substitute font, or the whole wordmark fading in as one block.

Good: the symbol glides into the header and stays there as the real logo.
Bad: the intro plays, disappears, and a different logo image pops into the header.

Good: pin icon pops once on hover and stops.
Bad: an icon that loops forever in the idle popup.

# FAILURE MODES TO AVOID
Everything animating at once with the same easing, jagged edges or dark fringes, text overlapping the symbol during the glide, more than one micro-interaction in LIFE, an intro that blocks or delays the UI, a GIF used inside the app, delivering without running the QA checklist.