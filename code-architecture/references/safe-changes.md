# Safe changes across boundaries

Use the relevant section before a risky step, not as a mandatory checklist for every extraction.

## Establish what is promised

Distinguish documented/approved requirements, consumers' dependencies, current implementation behavior and tests. They can disagree. Characterization tests capture what happens today; they do not authorize a bug fix or prove today's result is correct. Resolve material ambiguity before changing the promise. When a fix is authorized, separate it from restructuring and establish its expected result and regression check explicitly.

Inspect affected exports and call paths. Include public imports, CLI/wire/schema formats, error types, ordering, resource ownership and relevant runtime limits. A private implementation can often change freely; a public entry point with no local callers can still have external consumers.

For deletion or renaming, look beyond text search: manifests/configuration, reflection, dynamic loading, plugins, framework conventions, generated code and published compatibility/deprecation policy. If consequential use remains uncertain, retain a narrow compatibility seam or defer deletion. Do not preserve clearly unnecessary private scaffolding forever out of generic caution.

## Build enough evidence, not a new test program

Run existing relevant checks before editing, then protect the specific affected promise where coverage is missing. Prefer observable contracts over internal call-count assertions. A real boundary check and an independent expected result can catch mistakes that a mock returning its configured value cannot.

- **Existing unrelated failure:** record it and establish whether the changed slice can still be verified. Do not quietly repair the whole repository or claim all checks pass.
- **Missing tool/service:** report the limitation. Make only changes whose risk the available evidence supports; defer consequential transformation rather than treating a fake as the unavailable system.
- **Tests contradict requirements:** investigate and, when authorized, fix behavior and its oracle explicitly. Do not merely snapshot the new output.
- **Tests tied to internals:** adjust them for legitimate structural changes without weakening the promised behavior. Do not delete failing protection just to obtain green output.

After a coherent batch, rerun normal test discovery and relevant build/type/lint checks. Exercise affected integrations and consumer-visible errors, serialization, ordering or performance where they matter. Record real results, not checks merely suggested for later; unavailable infrastructure is a gap, not evidence of equivalence.

For recurring mistakes across a stable boundary, guard the rule with the project's existing types, visibility rules or tests when the boundary justifies the maintenance cost. Check that the earlier mistake would fail and a valid new implementation would pass. Avoid tests that demand one folder name. An import rule can catch forbidden dependencies but cannot see every writer.

## Preserve security, state and effects

Moving validation or authorization can make it bypassable. Identify every untrusted entry point and enforcement boundary; test allowed and denied/cross-tenant paths and absence of unauthorized effects. A shared policy does not replace required checks at independent trust boundaries.

Changes to shared state or failure handling need the same care. Compare which callers can alter shared data, when errors occur and which operations stop, then verify against the intended behavior. For example, an invalid built-in configuration might need to stop startup, while an optional invoice integration might need to fail independently without stopping unrelated work. Preserve the existing contract unless a behavior change is authorized.

Moving operations across transactions or changing sequencing can alter partial outcomes, locks, races or resource lifetime. Retrying a timed-out operation may repeat an effect that already succeeded. Verify duplicate/concurrent requests, ambiguous success and recovery where relevant. State the guarantee actually available; do not claim exactly-once processing from a retry loop or token alone.

Do not run old and new implementations against live external effects merely to compare them. Use safe comparison inputs/outputs or an explicitly authorized operational experiment.

## Separate source edits from rollout permission

A source-level adapter is not a complete migration. For an authorized consequential migration, establish supported old/new combinations, data ownership, backfill/reconciliation, concurrent writers, cutover, monitoring, recovery and the condition for removing the old contract. Choose only the machinery the actual deployment requires.

Do not execute destructive schema/data changes, live backfills, dual writes or external actions under the label of cleanup. Seek the missing authorization or operational decision. A Git revert can restore source, not sent messages, charged money or lost data.

Prefer coherent reviewable slices with safe checkpoints. If blocked or repeated attempts stop producing evidence, leave a recoverable state and explain what is complete, what remains unsafe, and what decision or evidence is needed next.
