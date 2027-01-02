---
name: web-design-craft
description: Call first on its own before file reads or searches for web UI design, review or fixes, even a label or tiny bug, dashboards, responsive, accessibility, motion, screenshots or recordings. Skip non-UI.
---

# Web design craft

## Start with the task

Call this skill first, on its own before reading or searching files, whenever asked to build, change, redesign, review, troubleshoot or give advice on a website or web app interface. Include even a single UI label, error message or one-line interaction bug about how a screen or control looks, reads or behaves. Use it for new sites, dashboards, forms, tables, clutter, visual hierarchy, button labels, error messages, responsive layout, loading states, keyboard and touch accessibility, motion, and studying UI screenshots or recordings for lighting, hover feedback, animation and timing. Skip backend-only fixes, routine browser use and non-UI writing.

Run **all 32 checks on every use**, even for one label. If the user specifies an exact response, keep checks and progress internal.

- Check that people can complete the intended action on the right items. Preserve scope qualifiers. For implementation, inspect existing screens, tokens and components. Preserve the project’s identity. Cover every affected state.
- For redesigns and changes to existing content, inventory the affected labels, numbers, dates, statuses, navigation items, actions, charts and behavior (links, handlers, form fields, states, routes and test IDs) before editing. For screenshot inputs, record what is readable and mark unreadable text instead of guessing. Preserve source data and behavior while carrying out requested changes and in-scope defect fixes.
- When designing or redesigning, refine one layer at a time in order: space and layout, color and surfaces, icons, typography, then charts and details.
- Keep reviews and advice read-only. Use the supplied material directly for self-contained questions. Review the reported behavior. A proposed fix cannot prove the existing UI passes. For advice, assess the recommendation itself.
- Read [the motion guide](references/motion.md) before designing, implementing or reviewing lighting, texture, pointer effects or motion, including moving references.

## How to mark each check

Decide scope **before** looking for evidence. In a focused review, judge just the requested behavior and its effects. A click bug alone leaves scrollbars out of scope. A contrast question requires color evidence. Assess proposed wording as text. A live edit also affects layout.

Assess each ID individually, in order. Apply the first matching rule.

1. Neither included nor affected → `na` (Not applicable). Only these IDs may share a reason. Check it fits each ID before grouping them with single spaces.
2. Observed problem → `defect` (Fail). Name the symptom.
3. Evidence needed to judge an in-scope check is unavailable → `missing` (Fail). Name what is missing.
4. Verified across relevant states → `pass`. Cite the observation.

Use one JSON object for the task. List every ID from `01` through `32` explicitly once. Leave this checklist blank. Use short specific phrases rather than filler like `ok` or `done`. No ranges or defaults.

Runnable compact example of mixed review results (exits `1` with `overall` set to `"Fail"`):

```json
{
  "01 02 03 05 06 07 09 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 26 27 28 29 30 31 32": {"na": "Focused review of wording, row click and hover. Other checks out of scope"},
  "04": {"pass": "Consistent invoice terminology"},
  "08": {"defect": "Checkbox opens invoice"},
  "25": {"missing": "Still image cannot show hover"}
}
```

Stdout summary for this example:

```json
{"overall":"Fail","counts":{"Pass":1,"Fail":2,"Not applicable":29},"defects":["08"],"unverified":["25"]}
```

## Mandatory checklist

All 32 checks apply to ordinary screens. Only checks **06**, **24** and **26** define dashboard-only overrides, and those apply only to dashboards. Every other check, including gradients (**11**), headings (**14**) and nested corners (**28**), keeps the same rules on every screen.

- [ ] **01. Borders, surface and depth.** Do not use colored left borders. Avoid decorative stripes along the top or sides, nested boxes and neon outlines. Group with spacing first. Keep related fields close and leave more space between groups. For depth, use nearby surface tones, a subtle same-hue hairline where needed and a short downward shadow for raised elements.
- [ ] **02. Extra text.** Lead with the task’s content or count, like “5 repairs today”, instead of a greeting. Cut headings, captions, hints, redundant labels and distracting metrics that repeat visible information or do not help the next decision. Give each field one label and remove hints that repeat it. Keep critical constraints, essential formats, consequences and errors beside the field. Keep useful context and actions.
- [ ] **03. Dialogs.** Never nest modals. Keep secondary steps such as finding and adding guests inside the current dialog. Restore focus and preserve scroll position when a dialog or menu closes.
- [ ] **04. Plain language.** Use customer words for labels, status and actions, like “Send home” for a vacuum. Name the thing people want, like “Backups” instead of “Sleep well tonight” in a file manager. Cut empty promises like “seamlessly” and “supercharge”, turning “Unlock effortless shift swaps” into “Swap shifts”. Use the same term throughout.
- [ ] **05. Success feedback.** Skip success toasts when the control already shows the change, like an obvious switch with an accessible state. Show feedback when the user needs undo or when an outcome is delayed, offscreen or not obvious.
- [ ] **06. Badges.** Reserve badges for exceptions. Show routine arrival dates as text and mark a late shipment “Delayed”. On dashboards, use labeled status pills by default for both routine and exceptional statuses, such as “Paid”, “Pending”, “Overdue” or “On track”, styled as quiet non-button labels with consistent wording. Keep counts neutral, using plain muted numbers in sidebars and neutral count chips on board columns rather than colored status badges.
- [ ] **07. Layout stability.** Reserve space for images and results. Keep labels and targets in place as data, selection or focus changes and when an image fails.
- [ ] **08. Row navigation.** When a row opens a record, make the full row clickable and signal navigation before hover. Use a real link with visible keyboard focus. Keep checkboxes, menus and other controls outside the link and independent of navigation.
- [ ] **09. Real examples.** For new workflows, redesigns or unfamiliar interactions, study real apps doing the same task. Compare steps, decisions and outcomes. Mark routine fixes Not applicable.
- [ ] **10. Loading and empty states.** When a placeholder helps, use one skeleton matching the final layout. Go straight to the result. Show an empty state only after a successful empty response. Offer permitted actions such as “Add contact” for an empty address book or “Clear filters” for no matches.
- [ ] **11. Glows, gradients and grids.** Keep everyday cards, buttons and text free of decorative glows and gradients, and omit decorative grid backgrounds. Preserve functional grids such as charts, calendars and canvases. Use effects only where they clarify depth, guide attention or express the brand.
- [ ] **12. Icons.** Choose one icon set that fits the product. Give each icon a consistent meaning. Never use emoji as icons or use the sparkles icon. A label like “Summarize” can stand on its own. Omit decorative arrows on buttons, while keeping functional chevrons and external link cues. Use familiar logos for integrations. Hide the visible name only if the logo is unmistakable. Always provide an accessible name.
- [ ] **13. Live indicators.** Show a live dot only during confirmed activity. Remove it when activity ends. Distinguish stale, failed and completed states.
- [ ] **14. Headings.** Skip eyebrow labels above headings and oversized bold labels that compete with the content.
- [ ] **15. Scrollbars.** Match scrollbars to each theme and test with always-visible scrollbars enabled. Reserve room so they neither cover values nor shift the layout. Keep the thumb visible and easy to grab.
- [ ] **16. Button labels.** Name the action. Replace “Submit” with “Send invitation”. Preserve which items are affected and what people get, including file format. “Print selected tickets” makes the scope clear.
- [ ] **17. Typography.** Choose type and icons together so their weight, size and style match. Question default fonts and icon sets. Use fewer font sizes on each screen. Establish reading order with alignment, spacing, weight and tone before adding another size. Give display type room on landing pages. Keep working screens compact and readable.
- [ ] **18. Punctuation.** Use simple sentences and familiar punctuation in titles, headings, labels and body copy. Avoid decorative symbols. Separate details such as a property’s beds, baths and area with spacing and alignment instead of decorative bullets or bars. Keep characters the language or data requires.
- [ ] **19. Numbers.** Never invent numbers. Keep verified figures that help people decide or compare. If a claim lacks evidence, show the product in action. In both design and reviews, draw charts only from real source values and pick the simplest chart that fits the question instead of squeezing decorative line charts into small cards. Use dot charts for activity over time, tick bars for a series with a peak or focus window, progress bars paired with numeric text for part of a whole or progress (valid whenever a real share is known, even without a time series), or another chart type when sufficient real data supports it. Omit charts that lack backing data, give every chart or progress bar an accessible label and note when a chart covers a different period than its headline figure.
- [ ] **20. Shared components.** Reuse the same component for the same behavior across screens, such as one switch pattern for settings that take effect immediately. Place controls beside what they change. Compare related screens side by side so type, row spacing, time formatting, action placement and labels match.
- [ ] **21. Photos.** When people need to see what they are choosing, show real photos of the subject. Make missing photos clear. Never pass off drawings as listing photos.
- [ ] **22. Motion.** Keep content readable right away instead of hiding sections behind blanket scroll fade-ins. Keep purposeful motion that clarifies change or guides attention. Honor `prefers-reduced-motion` and keep content usable if animation fails.
- [ ] **23. Dates and numbers.** Format comparable dates, numbers and currency for the user’s locale with consistent separators and decimal places. Right-align or decimal-align comparable numbers and totals with tabular digits where useful. Preserve required precision.
- [ ] **24. Color.** Build the palette from the brand and avoid default beige. Use color to convey meaning. Keep ordinary data quiet and emphasize exceptions such as “Water today”. Pair color with a label, icon or shape. Preserve WCAG AA contrast, visible controls and keyboard focus in every theme. On dashboards, use neutral surfaces with neutral primary and supporting text, and use the brand accent for the primary action with blue as the fallback. Apply the product’s own status colors first, filling only each missing status mapping individually from the Unslop soft-fill and darker-text palette (green for done, amber for waiting, red for problem, purple for on track) consistently for the same status word. Keep at least 4.5:1 text contrast and show visible status names alongside color in every theme.
- [ ] **25. Row feedback.** Highlight the whole interactive row on hover and keyboard focus. Keep selection distinct from both with a persistent marker or check.
- [ ] **26. Focal point and primary action.** Give each screen one clear focal point. Give the main action or focal area the strongest accent, such as the moon photo for an observatory event. Use one primary button per decision and keep alternatives quieter. On dashboards, let key numbers lead visually, give each stat card one main metric (split crowded multi-metric cards), keep comparisons and deltas secondary, and show one visible primary button per dashboard screen when actions exist while keeping other actions quieter.
- [ ] **27. Numbering.** Number only ordered steps. Skip decorative numbers on benefits, features or cards. Keep meaningful ranks, counts and identifiers.
- [ ] **28. Nested corners.** When a rounded element sits close to and evenly inset inside a rounded container, align their corners around one center with a smaller inner radius, such as 8 px inside a 16 px card with 8 px padding.
- [ ] **29. Page width.** Use the same responsive content width and gutters across related pages and tabs. Use available space before truncating values. When controls squeeze labels or help text, move the controls below the text or use a compact dropdown.
- [ ] **30. Alignment.** Align headings, labels, field edges and buttons to a common grid. Check both edges with long values.
- [ ] **31. Errors.** Show errors near the affected field or control. Name what failed, give a known safe cause without guessing and offer a useful permitted next action. For an expired card, offer “Change card” instead of a generic retry. Offer retry only when permitted and useful.
- [ ] **32. Shareable filters.** Keep applied filters in the URL when their values are safe to share. Exclude sensitive values. Verify that the controls and results match after refresh, back and forward navigation, and opening the copied URL.

## Verify and finish

1. For implementation, exercise the affected task in the real interface. For redesigns and content changes, reconcile the finished screen against your pre-change inventory. Check the first screen on a laptop and phone. Can someone find the main content and next action? Try long values, related screens side by side, relevant states, themes and input methods.
2. Provide visible keyboard focus. Make actions understandable without hover. Give keyboard and touch users access to anything hover reveals. Keep text legible and selection visible.
3. For implemented motion changes, live motion studies and supplied recordings, follow [the motion guide](references/motion.md) to test movement and **watch video**.
4. Before finishing, take a second pass and ask what can go without making the next decision harder.
5. For implementation, fix confirmed defects in scope and repeat the affected checks. Collect missing evidence where possible. Update each result only after rechecking. For reviews, prioritize findings by impact and recommend concrete fixes.
6. Validate the final JSON with `scripts/validate_checklist -`, as described below. Revalidate changed results. If blocked, disclose the gap where permitted. Never claim a pass without validation.
7. For exact or answer-only requests, validate silently and return only the requested output. Otherwise lead with the answer, give the three counts briefly and distinguish defects from missing evidence. Group related findings. Report any removed items with reasons, flag suspect source data (such as mismatched dates, conflicting totals or duplicate items) without silently changing it, and flag unrelated defects without expanding scope. Show the full checklist only on request.

### Run the validator

The validator needs a POSIX shell, Rust 1.88 or later and Cargo. The first run builds it with locked dependencies in your user cache (`$XDG_CACHE_HOME/web-design-craft` or `$HOME/.cache/web-design-craft`, falling back to a private `$TMPDIR/web-design-craft-<uid>` directory) and may need network access. Later runs reuse the cached build.

Resolve `scripts/validate_checklist` from the directory containing this `SKILL.md`, never from the project directory. Run that absolute path directly and pass the full JSON through stdin (`-`, the default when stdin is piped) or a UTF-8 JSON file path. Replace the sample results below with your own observations. Run with `--help` for full CLI usage, including the supported 32-row array format.

Runnable compact example of a passing check (exits `0` with `overall` set to `"Pass"`):

```sh
"/absolute/path/to/web-design-craft/scripts/validate_checklist" - <<'JSON'
{"01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31":{"na":"Isolated filter restoration test"},"32":{"pass":"Copied URL restored the price range and matching listings"}}
JSON
```

Prints one JSON line to stdout:

```json
{"overall":"Pass","counts":{"Pass":1,"Fail":0,"Not applicable":31},"defects":[],"unverified":[]}
```

- In Antigravity, use this quoted heredoc with no other commands in the call.
- If a read-only shell blocks the temporary file a heredoc needs, use `printf '%s\n' '<json>' | "/absolute/path/to/web-design-craft/scripts/validate_checklist" -`. Write any apostrophe in the JSON as `\u0027`.
- Where file access is allowed, a saved file’s path can replace `-`.

A verdict requires the single-line JSON summary on stdout (`overall`, `counts`, `defects`, `unverified`). Use its counts and `overall` value. Build output from a first-time compile goes to stderr so stdout carries only the summary.

- **Exit 0 with a JSON summary on stdout.** Pass (`overall` is `"Pass"`, and stderr is empty once cached).
- **Exit 1 with a JSON summary on stdout.** Fail (`overall` is `"Fail"`, listing `defects` and `unverified` IDs), or every check is Not applicable (`overall` is `"Not applicable"`). Stderr is empty once cached.
- **Exit 2 with empty stdout and `error:` on stderr.** Invalid checklist, invalid JSON or UTF-8, usage error, unreadable file, cache or stream error, missing Rust 1.88 or Cargo, or build failure. Read stderr, fix the reported cause, then retry.
- **Any other exit or missing JSON summary on stdout.** Treat as a tool or environment failure, never as a verdict. Fix the reported cause and retry.
