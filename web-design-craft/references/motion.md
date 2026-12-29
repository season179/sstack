# Lighting, motion and reference studies

Identify the cue people need, such as where a menu opened or which value changed. Try the interface without effects. Keep only what clarifies depth, directs attention or expresses the brand.

When studying a reference, separate observations from estimates and inspect styles or code for exact timing. Adapt the principle to the project’s visual identity.

## Match movement to the task

- **Product stories.** Let a preview assemble as its feature enters view. Keep the headline and action usable immediately and scrolling under the visitor’s control. For playful illustrations, vary pauses, ease toward the pointer with a weaker response at a distance, and settle on exit.
- **Workflows.** Keep repeated actions fast. Slide a shared indicator between tabs or expand a summary into its editor in place. Preserve the anchor, focus and scroll position through opening and closing. For a large menu, a soft blur or dimming can bring it forward. Keep the underlying page in place and return focus on close.
- **Changing data.** Link the same item across views. Focusing a row can highlight its chart point and selecting the point can identify the row. Emphasize only changed values. Tie live cues to confirmed activity and remove them when it ends. Give stale, failed and completed states distinct, readable feedback.
- **Reading.** Keep text and sections visible and still as the reader scrolls, without blanket scroll fade-ins. Indicate the current section in the contents list.

## Keep lighting and selection distinct

1. **At rest.** On a branded focal surface, try a soft gradient or fine, low-contrast grain behind the content. Tune each theme separately. A warm shadow under a light panel and a faint edge highlight on a dark panel can suggest the same elevation. Keep ambient pulses rare.
2. **On approach.** If pointer lighting helps, share one soft light across the group. Brighten edges and fills nearest the pointer. Fade intensity with distance. As the pointer crosses a gap, both facing edges can catch the light together. Fade on exit. Keep the effect subtle so static content never looks clickable.
3. **On hover or focus.** Give the actual target a stronger cue. Brighten a value in a strip of statistics or tint a menu icon to match its category heading. Keep labels and targets still. Preserve selection with a persistent marker or check as the user explores.

Skip pointer tracking on touch and with reduced motion. Keep actions clear without lighting. In a busy work queue, a row highlight may be enough.

## Tune timing

- Acknowledge input immediately. Try 150–300 ms for ordinary state changes. Ease entrances to a stop. Keep longer sequences for moments people choose to watch. Reverse or redirect interrupted motion from its current position.
- Move an indicator or fade a layer. Reserve space, keep text legible and pause decorative work offscreen. Make ongoing automatic motion pausable when needed.
- If a stagger explains a group, include every visible item. For example, use `animation-delay: min(calc(var(--index, 0) * 30ms), 150ms)` with a zero-based index. Later items join the last beat. Avoid replaying entrances on every filter, refresh or scroll.
- Honor `prefers-reduced-motion` in CSS and script. With reduced motion, remove travel, stagger, parallax and idle loops. Keep state changes immediate and understandable.

## Record and watch the relevant states

For implemented motion changes and live motion studies, record and **watch video** of the interaction. Watch supplied recordings directly. A still image cannot establish motion, duration or easing. Cover each state below that applies.

- **Entrances.** Start recording on a blank page before navigation. Capture the first frame, the settled state and a few seconds of idle behavior. For staggered lists, include a tall viewport (around 1400 px high or more) to catch later rows appearing out of sequence.
- **Scrolling.** Record fast scrolling down, a jump to a mid-page anchor and scrolling back up, especially for content that appears on scroll. Confirm that content is already visible instead of flashing blank, fading in late or replaying, and recheck with `prefers-reduced-motion`.
- **Interactions.** Exercise the real action, then reverse or interrupt it. Watch for jumps, lag, lost focus, replay and distracting movement. Test reduced motion, keyboard and touch where relevant. Confirm that content stays usable if animation fails.
- **Lighting.** In each theme, record a slow pass across edges and gaps, a fast reversal and an exit. Watch for seams, lingering highlights or lost contrast. Confirm that hover, focus and selection stay distinct.

For implemented changes, fix issues in scope, then record and watch the affected interaction again. Report any behavior you could not verify.
