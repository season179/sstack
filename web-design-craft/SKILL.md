---
name: web-design-craft
description: Use this skill first, before searching files, when asked to build, change, review, troubleshoot or give advice on a website or web app interface. Include even a one-line bug report about how a screen or control looks, reads or behaves. Use it for new sites, dashboards, forms, tables, clutter, visual hierarchy, button labels, error messages, responsive layout, loading states, keyboard and touch accessibility, and motion. Also use it to study UI screenshots or recordings for lighting, hover feedback, animation and timing. Skip backend-only fixes, routine browser use and non-UI writing.
---

# Web design craft

## Start with the task

Run **all 30 checks on every use**, even for one label. If the user specifies an exact response, keep checks and progress internal.

- Check that people can complete the intended action on the right items. Preserve scope qualifiers. For implementation, inspect existing screens, tokens and components. Preserve the project’s identity. Cover every affected state.
- Keep reviews and advice read-only. Use the supplied material directly for self-contained questions. Review the reported behavior. A proposed fix cannot prove the existing UI passes. For advice, assess the recommendation itself.
- Read [the motion guide](references/motion.md) before designing, implementing or reviewing lighting, texture, pointer effects or motion, including moving references.

## How to mark each check

Decide scope **before** looking for evidence. In a focused review, judge just the requested behavior and its effects. A click bug alone leaves scrollbars out of scope. A contrast question requires color evidence. Assess proposed wording as text. A live edit also affects layout.

Assess each ID individually, in order. Apply the first matching rule.

1. Neither included nor affected → `na` (Not applicable). Only these IDs may share a reason. Check it fits each ID before grouping them with single spaces.
2. Observed problem → `defect` (Fail). Name the symptom.
3. Evidence needed to judge an in-scope check is unavailable → `missing` (Fail). Name what is missing.
4. Verified across relevant states → `pass`. Cite the observation.

Use one JSON object for the task. List every ID from `01` through `30` explicitly once. Leave this checklist blank. Use short phrases. No ranges or defaults.

Example excerpt

```json
{
  "03 13 21": {"na": "Plain invoice list, no dialogs, live status or photos"},
  "04": {"pass": "Consistent invoice terminology"},
  "08": {"defect": "Checkbox opens invoice"},
  "25": {"missing": "Still image cannot show hover"}
}
```

## Mandatory checklist

### Part 1

- [ ] **01. Left borders.** Do not use colored left borders. Avoid decorative stripes along the top or sides.
- [ ] **02. Extra text.** Cut headings, captions and hints that repeat visible information. Give each field one label. Keep essential formats, consequences and errors beside it.
- [ ] **03. Dialogs.** Never nest modals. Keep secondary steps such as finding and adding guests inside the current dialog. Restore focus and preserve scroll position when a dialog or menu closes.
- [ ] **04. Plain language.** Name the thing people want. In a file manager, change “Sleep well tonight” to “Backups”. Use the same term throughout.
- [ ] **05. Second pass.** Review the result again. What can go without making the next decision harder? Remove leftover greetings, redundant labels and distracting metrics. Keep useful context and actions.
- [ ] **06. Badges.** Reserve badges for exceptions. Show routine arrival dates as text and mark a late shipment “Delayed”.
- [ ] **07. Layout stability.** Reserve space for images and results. Keep labels and targets in place as data, selection or focus changes and when an image fails.
- [ ] **08. Row navigation.** When a row opens a record, make the full row clickable and signal navigation before hover. Use a real link with visible keyboard focus. Keep checkboxes, menus and other controls outside the link and independent of navigation.
- [ ] **09. Real examples.** For new workflows, redesigns or unfamiliar interactions, study real apps doing the same task. Compare steps, decisions and outcomes. Mark routine fixes Not applicable.
- [ ] **10. Loading.** When a placeholder helps, use one skeleton matching the final layout. Go straight to the result. Show an empty state only after a successful empty response. Offer “Add contact” for an empty address book or “Clear filters” for no matches. On failure, explain what happened and how to retry. Offer only permitted actions.

### Part 2

- [ ] **11. Glows and gradients.** Keep everyday cards, buttons and text free of decorative glows and gradients. Use effects only where they clarify depth, guide attention or express the brand.
- [ ] **12. Icons.** Use one consistent set of icons with clear meanings. Never use emoji as icons.
- [ ] **13. Live indicators.** Show a live dot only during confirmed activity. Remove it when activity ends. Distinguish stale, failed and completed states.
- [ ] **14. Headings.** Skip eyebrow labels above headings and oversized bold labels that compete with the content.
- [ ] **15. Scrollbars.** Match scrollbars to each theme and test with always-visible scrollbars enabled. Reserve room so they neither cover values nor shift the layout. Keep the thumb visible and easy to grab.
- [ ] **16. Button labels.** Name the action. Replace “Submit” with “Send invitation”. Preserve which items are affected and what people get, including file format. “Print selected tickets” makes the scope clear.
- [ ] **17. Type sizes.** Use fewer font sizes on each screen. Establish reading order with alignment, spacing, weight and tone before adding another size. Give display type room on landing pages. Keep working screens compact and readable.
- [ ] **18. Punctuation.** Use simple sentences and familiar punctuation in headings, labels and body copy. Avoid decorative symbols. Keep characters the language or data requires.
- [ ] **19. Numbers.** Never invent numbers. Keep verified figures that help people decide or compare. If a claim lacks evidence, show the product in action.
- [ ] **20. Shared components.** Reuse the same component for the same behavior across screens. For example, use one switch pattern for settings that take effect immediately. Place controls beside what they change.

### Part 3

- [ ] **21. Photos.** When people need to see what they are choosing, show real photos of the subject. Make missing photos clear. Never pass off drawings as listing photos.
- [ ] **22. Sparkles.** Never use the sparkles icon. A label like “Summarize” can stand on its own.
- [ ] **23. Dates and numbers.** Format comparable dates, numbers and currency amounts consistently for the user’s locale. Use consistent separators and decimal places for like values. Preserve required precision.
- [ ] **24. Color.** Use color to convey meaning. Keep ordinary data quiet and emphasize exceptions such as “Water today”. Pair color with a label, icon or shape. Preserve WCAG AA contrast, visible controls and keyboard focus in every theme.
- [ ] **25. Row feedback.** Highlight the whole interactive row on hover and keyboard focus. Keep selection distinct from both with a persistent marker or check.
- [ ] **26. Primary action.** Give the main action or focal area the strongest accent. Use one primary button per decision and keep alternatives quieter.
- [ ] **27. Filler.** Remove empty promises like “seamlessly” and “supercharge”. Shorten “Unlock effortless shift swaps” to “Swap shifts”.
- [ ] **28. Borders.** Group with spacing first. Avoid nested boxes and neon outlines. For depth, use nearby surface tones, a subtle same-hue hairline where needed and a short downward shadow for raised elements.
- [ ] **29. Page width.** Use the same responsive content width and gutters across related pages and tabs. Use available space before truncating values.
- [ ] **30. Alignment.** Align headings, labels, field edges and buttons to a common grid. Check both edges with long values.

## Verify and finish

1. For implementation, exercise the affected task in the real interface. Check the first screen on a laptop and phone. Can someone find the main content and next action? Try long values, related screens, relevant states, themes and input methods.
2. Provide visible keyboard focus. Make actions understandable without hover. Give keyboard and touch users access to anything hover reveals. Keep text legible and selection visible.
3. Honor `prefers-reduced-motion` in CSS and script. Remove travel, stagger, parallax and idle loops. Skip pointer tracking on touch and with reduced motion. Keep state changes clear and content usable if animation fails.
4. For implemented motion changes and live motion studies, record and **watch video** of the interaction. Watch supplied recordings directly. A screenshot cannot establish timing.
5. For implementation, fix confirmed defects in scope and repeat the affected checks. Collect missing evidence where possible. Update each result only after rechecking. For reviews, prioritize findings by impact and recommend concrete fixes.
6. Pipe the final JSON to `python3 scripts/validate_checklist.py -` (Python 3.9+, relative to this skill). For saved results replace `-` with the path. Run the validator directly.
7. Use the returned counts and verdict. Exit 0 means Pass. Exit 1 means Fail or all checks inapplicable. On exit 2, correct the input and retry. Revalidate changed results. If blocked, disclose the gap where permitted. Never claim a pass without validation.
8. For exact or answer-only requests, validate silently and return only the requested output. Otherwise lead with the answer, give the three counts briefly and distinguish defects from missing evidence. Group related findings. Flag unrelated defects without expanding scope. Show the full checklist only on request.
