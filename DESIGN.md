---
name: echoip
description: The caller's IP issued as a boarding pass, with its plain-text endpoints posted on a departures board.
colors:
  ink: "#0b0d10"
  slate: "#1c2127"
  alert: "#ffd400"
  ground: "#e6e8eb"
  stock: "#ffffff"
  steel: "#5c6269"
  rule: "#d5d8dc"
  perf: "#b3b8bf"
  link-line: "#8a9098"
  board-text: "#eef0f2"
  board-dim: "#a3aab3"
  board-rule: "#2f363f"
  board-line: "#3d454f"
  bar-field: "#161a1f"
  placeholder: "#8d949d"
  ground-dark: "#0b0d10"
  stock-dark: "#222930"
  text-dark: "#eef0f2"
  steel-dark: "#a8afb8"
  rule-dark: "#343c46"
  perf-dark: "#505a66"
  link-line-dark: "#6b737d"
  board-dark: "#13171b"
  board-rule-dark: "#242a31"
  board-line-dark: "#333b45"
typography:
  display:
    fontFamily: "ui-monospace, SF Mono, SFMono-Regular, Menlo, Consolas, Liberation Mono, monospace"
    fontSize: "clamp(1.75rem, 10cqi, 4.5rem)"
    fontWeight: 700
    lineHeight: 1
    letterSpacing: "-0.03em"
    fontFeature: "tnum"
  display-v6:
    fontFamily: "ui-monospace, SF Mono, SFMono-Regular, Menlo, Consolas, Liberation Mono, monospace"
    fontSize: "clamp(1.25rem, 4.6cqi, 2.75rem)"
    fontWeight: 700
    lineHeight: 1.15
    letterSpacing: "-0.02em"
    fontFeature: "tnum"
  headline:
    fontFamily: "ui-monospace, SF Mono, SFMono-Regular, Menlo, Consolas, Liberation Mono, monospace"
    fontSize: "3rem"
    fontWeight: 700
    lineHeight: 1
    letterSpacing: "-0.02em"
  title:
    fontFamily: "ui-monospace, SF Mono, SFMono-Regular, Menlo, Consolas, Liberation Mono, monospace"
    fontSize: "1.25rem"
    fontWeight: 700
    lineHeight: 1.2
    letterSpacing: "0.08em"
  body:
    fontFamily: "system-ui, -apple-system, Segoe UI, Roboto, Helvetica Neue, Arial, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.5
  value:
    fontFamily: "ui-monospace, SF Mono, SFMono-Regular, Menlo, Consolas, Liberation Mono, monospace"
    fontSize: "clamp(0.9375rem, 4.2cqi, 1.0625rem)"
    fontWeight: 600
    fontFeature: "tnum"
  code:
    fontFamily: "ui-monospace, SF Mono, SFMono-Regular, Menlo, Consolas, Liberation Mono, monospace"
    fontSize: "0.8125rem"
    fontWeight: 400
    lineHeight: 1.6
    fontFeature: "tnum"
  label:
    fontFamily: "ui-monospace, SF Mono, SFMono-Regular, Menlo, Consolas, Liberation Mono, monospace"
    fontSize: "0.75rem"
    fontWeight: 600
    letterSpacing: "0.12em"
rounded:
  hairline: "2px"
  chip: "4px"
  control: "6px"
  panel: "12px"
spacing:
  xs: "0.25rem"
  sm: "0.5rem"
  md: "0.75rem"
  cell: "0.875rem"
  base: "1rem"
  lg: "1.25rem"
  xl: "1.5rem"
  gutter: "clamp(1rem, 3vw, 2rem)"
  pass-pad: "clamp(1rem, 2.4vw, 1.75rem)"
components:
  topbar:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.board-text}"
    padding: "0.75rem clamp(1rem, 3vw, 2rem)"
  lookup-input:
    backgroundColor: "{colors.bar-field}"
    textColor: "{colors.board-text}"
    rounded: "{rounded.control}"
    height: "2.5rem"
    padding: "0 0.75rem"
  button-lookup:
    backgroundColor: "{colors.ground}"
    textColor: "{colors.ink}"
    typography: "{typography.label}"
    rounded: "{rounded.control}"
    height: "2.5rem"
    padding: "0 1rem"
  button-lookup-hover:
    backgroundColor: "{colors.stock}"
  button-lookup-active:
    backgroundColor: "{colors.alert}"
  button-reset:
    textColor: "{colors.board-text}"
    typography: "{typography.label}"
    rounded: "{rounded.control}"
    height: "2.5rem"
    padding: "0 1rem"
  status-chip:
    textColor: "{colors.ink}"
    typography: "{typography.label}"
    rounded: "{rounded.chip}"
    padding: "0.3rem 0.5rem"
  status-chip-lookup:
    backgroundColor: "{colors.alert}"
    textColor: "{colors.ink}"
  pass:
    backgroundColor: "{colors.stock}"
    textColor: "{colors.ink}"
    rounded: "{rounded.panel}"
    padding: "{spacing.pass-pad}"
  pass-cell:
    padding: "0.875rem clamp(1rem, 2.4vw, 1.75rem) 1rem"
  board:
    backgroundColor: "{colors.slate}"
    textColor: "{colors.board-text}"
    rounded: "{rounded.panel}"
    padding: "0.25rem clamp(1rem, 2.5vw, 1.5rem) 1.25rem"
  code-block:
    backgroundColor: "{colors.slate}"
    textColor: "{colors.board-text}"
    typography: "{typography.code}"
    rounded: "{rounded.panel}"
    padding: "1rem 1.25rem 1.25rem"
  code-example:
    textColor: "{colors.ink}"
    rounded: "{rounded.panel}"
  change-mark:
    backgroundColor: "{colors.alert}"
    textColor: "{colors.ink}"
    rounded: "{rounded.hairline}"
    padding: "0 0.15em"
---

# Design System: echoip

## Overview

**Creative North Star: "The Boarding Pass and the Gate Board"**

The lookup answer is a travel document. The visitor's IP is printed on a white pass like a flight number, the location fields are its labeled segments, and a perforated stub carries the destination country. Beside it, a slate departures board posts every plain-text endpoint with its live response. The page reads as two objects on a counter, a document you hold and a board you read, under an ink top bar that acts as the terminal shell.

The world is cool, neutral and printed. Ink, slate and steel greys carry everything; a single alert yellow is held back for change: a looked-up address, the `?ip=` segment of a command, a selection. Type splits by job: system monospace for every label, value and heading, system sans only for prose. No web fonts are loaded; the system stacks are a product constraint, not a placeholder.

Density is moderate and data-forward. The pass and board sit in a two-column sheet on wide screens and stack (pass, map, board) on phones. Below the fold, the JSON record and FAQ continue the same ink-and-slate materials at a quieter volume.

**Key Characteristics:**
- White pass stock on a cool grey ground; slate board for machine output.
- Monospace, uppercase, tracked labels; tabular monospace values.
- One alert yellow, reserved for change.
- Perforated dashed stub edge with punched notches as the signature form.
- Hairline-ruled cells instead of boxed fields.
- One authored motion: board responses flap into place once on load.

## Colors

A cool ink-to-paper neutral ramp with one signal yellow; light and dark themes swap through `prefers-color-scheme` on the same token names.

### Primary
- **Gate Alert Yellow** (`alert`): the only chromatic color. Marks change and nothing else: the looked-up status chip, the `?ip=` mark in every board command and caption, text selection, the lookup button's pressed state, the input caret, and focus rings on dark surfaces (top bar, board, and everything in dark mode). Text on it is always ink. In dark mode the `?ip=` marks drop the fill and become alert-yellow text, so a column of nine marks does not outshout the address.

### Neutral
- **Ink** (`ink`): top bar ground, light-mode text and focus ring, and the text color on every yellow surface. It is also the dark-mode page ground.
- **Slate** (`slate`): the departures board and JSON code blocks; the machine side of the page. Deepens to `board-dark` in dark mode.
- **Panel Ground** (`ground`): the page background behind the pass and map; also punches the stub notches. The lookup button reuses it on the always-dark top bar.
- **Pass Stock** (`stock`): the pass and map panels. Becomes `stock-dark` in dark mode, lifted above the ink ground.
- **Steel** (`steel`): secondary text: labels on the pass, notes, FAQ answers, footer.
- **Hairline Rule** (`rule`): cell dividers, panel title rules, map placeholder fill.
- **Perforation Grey** (`perf`): the dashed stub edge, the dashed example block, FAQ and footer top rules.
- **Underline Grey** (`link-line`): resting link underline color; links go full current color on hover.
- **Board Text / Board Dim** (`board-text`, `board-dim`): primary and secondary text on slate and ink surfaces. Unchanged across themes.
- **Board Rule / Board Line** (`board-rule`, `board-line`): row dividers and the stronger header rule on the board; `board-line` also borders top-bar controls.
- **Bar Field** (`bar-field`): the lookup input well inside the top bar.

### Named Rules
**The Changed Gate Rule.** Alert yellow means "this differs from the default answer". It never decorates, never fills a panel, and never carries text other than ink. The one exception is the dark-mode `?ip=` mark, which is yellow text with no fill.

**The Two Materials Rule.** Human-facing answers sit on pass stock; machine-facing output (commands, responses, JSON) sits on slate. A new surface picks one by audience, not by taste.

## Typography

**Display Font:** system monospace (`ui-monospace`, SF Mono, Menlo, Consolas)
**Body Font:** system sans (`system-ui`, -apple-system, Segoe UI, Roboto)
**Label/Mono Font:** the same system monospace

**Character:** Monospace does the talking, as on a printed ticket or a departure board; sans steps in only for sentences. No font files are shipped.

### Hierarchy
- **Display** (mono 700, `clamp(1.75rem, 10cqi, 4.5rem)`, line-height 1, tabular): the IP address only, sized to the pass's container. IPv6 drops to the `display-v6` step so the longer address fits.
- **Headline** (mono 700, 3rem, line-height 1): the country ISO code in the stub, the pass's destination.
- **Title** (mono 700, 1.25rem, 0.08em tracking, uppercase): panel, board and section headings.
- **Body** (sans 400, 1rem, line-height 1.5): prose, FAQ questions (600) and answers, capped at 65ch.
- **Value** (mono 600, `clamp(0.9375rem, 4.2cqi, 1.0625rem)`, tabular): every field value on the pass and stub.
- **Code** (mono 400, 0.8125rem, line-height 1.6): board paths, captions and JSON.
- **Label** (mono 600, 0.75rem, 0.12em tracking, uppercase): field names, status chips, board column heads, nav links, figcaptions (captions keep case and use 0.04em).

### Named Rules
**The Mono-For-Data Rule.** Anything a machine could return (addresses, codes, coordinates, numbers, paths) is set in tabular monospace. Sans is for sentences only.

## Layout

A single centered sheet (max 80rem, side gutter `clamp(1rem, 3vw, 2rem)`) under a full-bleed ink top bar that wraps on narrow screens. At 64rem and wider the sheet is a two-column grid, `minmax(0, 1fr)` and `minmax(24rem, 28rem)`: pass then map on the left, the board stretching the full height of both on the right; JSON and FAQ span below. Narrower, everything stacks: pass, map, board, JSON, FAQ.

Components respond to their own width through container queries. The pass turns its stub from a side column into a bottom strip below 40rem of pass width, and the board collapses its table into stacked rows below 24rem. The pass cells use an auto-fill grid (`minmax(min(12rem, 45%), 1fr)`) with dense packing so missing fields leave no holes. JSON and FAQ use auto-fit grids (24rem and 18rem minimums).

Spacing runs on a quarter-rem rhythm (0.25 to 1.5rem) with fluid clamps for panel padding and section gaps (`clamp(1rem, 2vw, 1.5rem)` between panels).

## Elevation & Depth

Hybrid and shallow. The three primary panels (pass, map, board) share one soft two-layer shadow that lifts them off the ground; everything else is flat and separated by hairline rules. Dark mode keeps the same shadow geometry with stronger black, and lifts the pass stock tonally above the ink ground.

### Shadow Vocabulary
- **Panel lift** (`box-shadow: 0 1px 2px rgba(11, 13, 16, 0.06), 0 12px 28px -16px rgba(11, 13, 16, 0.28)`; dark: `0 1px 2px rgba(0, 0, 0, 0.5), 0 12px 28px -16px rgba(0, 0, 0, 0.8)`): pass, map panel and board only.

### Named Rules
**The Counter-Top Rule.** Only the top-level panels are lifted. Inside a panel, structure comes from hairline rules, never from nested shadows or nested cards.

## Shapes

Gently rounded panels (12px), smaller controls (6px), tight chips (4px), and 2px for marks and focus rings. Inside panels, fields are divided by 1px hairlines along the cell edges, not boxed. The signature form is the perforation: a 2px dashed edge between pass body and stub, with two 20px circular notches punched out in the ground color at either end. The notches move to the left and right ends when the stub drops below the pass. Dashed 1px edges also mark illustrative, non-live content (the example response block).

## Components

### Buttons
Compact, uppercase and mono, living only in the ink top bar.
- **Shape:** control radius (6px), 2.5rem tall.
- **Primary (Look up):** ink text on panel-ground fill, label type at 0.8125rem with 0.1em tracking; padding 0 1rem.
- **Hover / Active / Focus:** hover brightens to pass stock; pressed flashes alert yellow; focus is a 2px alert-yellow ring offset 2px. Color transitions take 0.15s on the `--ease` curve.
- **Secondary (Reset):** outline only, board-line border, board-text label; the border goes board-text on hover. Appears only on an explicit lookup.

### Chips
- **Style:** status chip in label type, 1px current-color border, 4px radius, line-height 1.
- **State:** "Your address" is outlined in text color; "Looked-up address" fills alert yellow with ink text.

### Cards / Containers
- **Pass:** pass stock, 12px radius, panel lift, clipped. Body plus perforated stub; the body ends in a hairline cell grid that bleeds to the panel edges.
- **Map panel:** pass stock, 12px radius, panel lift; title bar with hairline under it, OSM iframe, attribution note above a hairline. The map is color-inverted in dark mode.
- **Board:** slate, board-text, 12px radius, panel lift; mono table with dim column heads over a board-line rule and board-rule row dividers.
- **Code block:** slate, 12px radius, no shadow; dim caption over a board-rule hairline, scrolling `pre` capped at 24rem.
- **Code example:** transparent with 1px dashed perforation border and dashed caption rule; marks a sample, not live data.

### Inputs / Fields
- **Style:** mono 0.9375rem, bar-field well, 1px board-line border, 6px radius, 2.5rem tall, alert-yellow caret.
- **Focus:** border clears and a 2px alert-yellow ring sits 1px out.

### Navigation
- **Style:** top-bar links in label type, board-dim at rest, board-text on hover, no underline. On phones the host name hides, the lookup form takes a full row, and nav shifts right.

### Departures Board (signature)
Each row pairs a selectable `curl` path (whole command selected on click) with its live response in mono 600. Response cells flap in once on load (0.55s `--ease`, rotateX from -80deg, 50ms stagger, capped at 0.35s), only under `prefers-reduced-motion: no-preference`. On an explicit lookup every path carries an alert-yellow `?ip=` mark: filled in light mode, yellow text only in dark mode.

### FAQ Disclosure
Native `details` with a perforation-grey top rule, 600-weight question, and a CSS-drawn chevron that rotates over 0.2s. Hover underlines the question in link-line.

## Do's and Don'ts

### Do:
- **Do** set every label in mono 600 at 0.75rem, uppercase, 0.12em tracking, and every value in tabular mono.
- **Do** reserve alert yellow for change: looked-up state, `?ip=` marks, selection, pressed and dark-surface focus.
- **Do** put human answers on pass stock and machine output on slate.
- **Do** divide fields with 1px hairlines and let the cell grid bleed to the panel edge.
- **Do** switch themes through the same token names under `prefers-color-scheme`; on yellow, always use ink text.
- **Do** gate every animation behind `prefers-reduced-motion: no-preference`; the board flap is the only entrance motion.

### Don't:
- **Don't** load web fonts or external assets; system stacks only.
- **Don't** use yellow as a decorative accent, panel fill, or for text.
- **Don't** nest cards or shadows inside a panel; only the pass, map and board are lifted.
- **Don't** add a second chromatic color; status beyond change is carried by weight, border and position.
- **Don't** use a blue primary button or a white hero card holding a key/value table; the pass and board replace them.
