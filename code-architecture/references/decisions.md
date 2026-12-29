# Choose by problem, not pattern

Use only a row matching observed friction. These are design heuristics, not empirically proven prescriptions or a migration checklist. Accept the language's simplest adequate idiom: functions, modules, explicit data, objects and framework features are peers.

| Observed friction | Candidate and useful condition | Counter-indication / smaller alternative | Check the intended gain |
|---|---|---|---|
| Code looks unfashionable but the requested change is already clear and safe | **No structural change.** Complete the actual task. | Do not use restraint to ignore a known defect or genuinely costly change. | Verify requested behavior; state the concrete reason to revisit, if any. |
| Representation/vendor decisions leak into many callers | **Information hiding:** assign ownership of the volatile decision to a meaningful module. | A pass-through wrapper that hides no knowledge adds navigation. Direct use of a stable, clear API can be better. | Trace a realistic representation change and caller-visible errors/effects; do callers need less internal knowledge? |
| Unrelated changes repeatedly collide | **Cohesion and responsibility boundaries:** separate independently changing concerns. | Splitting a coherent invariant or operation into tiny classes disperses knowledge. | Trace change causes, dependencies and transaction ownership, not method counts. |
| Similar blocks or a shared helper with caller-specific flags | **One owner for genuinely shared knowledge; inline/split a wrong abstraction** for independently evolving rules. | Similar syntax does not imply one rule. Conversely, copying a shared invariant invites drift. Flags alone prove neither case. | Identify which requirements change together. Check each domain independently; retain independent expected-result tests. |
| Real policy alternatives require coordinated branching | **Strategy**, often a function argument or small table, separates variable policy from stable orchestration. | A short, stable switch may be clearer. Avoid speculative plugin systems. | Check selection, defaults, errors and each alternative's contract; try a credible policy change. |
| Foreign types or protocols spread through business logic | **Adapter** owns a real semantic translation at a boundary. | Mirroring every stable library call hides nothing; incompatible guarantees cannot be renamed into equivalence. | Exercise the real boundary: units, encoding, errors, cancellation, credentials and relevant retries. |
| Callers repeat a fragile subsystem sequence | **Facade / operation-level function** owns ordering and cleanup for a meaningful task. | A catch-all service or hidden partial failure makes reasoning worse. Keep caller control where it is needed. | Test public workflow, failure at each meaningful step and cleanup; expose partial outcomes honestly. |
| Flags permit impossible workflow combinations | **Explicit state model:** enum/tagged data and a transition function/table; State objects if complexity warrants them. | Two clear states do not require a workflow platform. State modeling alone does not solve races or persistence. | Check legal/forbidden transitions, repeated/out-of-order events, recovery and concurrent updates as applicable. |
| A rule is inseparable from network, clock, disk or globals | **Narrow dependency seam / explicit inputs**, exposing only needed capabilities and separating decisions from effects. | Reuse stable dependencies directly. Prefer an existing seam over new wrappers and mocks. | Deterministic rule checks plus real boundary/wiring checks; a fake must not erase failure semantics. |
| Subclasses need unsupported methods or hidden call-order rules | **Composition/delegation** when implementation reuse is not behavioral substitution. | Contract-respecting inheritance can remain; composition also adds lifetime and ordering obligations. | Check preconditions, results, errors, invariants and permitted histories—not signatures alone. |
| Replacement requires a risky big-bang cutover | **Incremental replacement behind a seam** when old/new can safely coexist. | A small direct replacement may be cheaper. Dual-running effects may send or charge twice; temporary seams have carrying cost. | Compare safe outputs, migrate a bounded slice, monitor and verify recovery; remove temporary machinery when no longer useful. |
| Mixed-version API/schema consumers cannot upgrade atomically | **Expand → migrate → contract** with explicit compatibility and data ownership. | Two representations without reconciliation are not a migration plan. Do not add machinery for a verified atomic change. | Check old/new combinations, backfills, concurrent writers and deprecation evidence before removing the old contract. |
| Services are proposed to cure tangled code, or services require lockstep releases | **In-process modularization, selective extraction or consolidation**, according to actual needs. | Distribution does not repair poor boundaries. Required isolation/deployment/scaling may nevertheless justify it; do not rewrite a healthy system for fashion. | Verify dependency/data ownership first, then deployment independence, partial failure, latency and operational cost if extracting. |
| Failures/retries change money, access or persisted state | **Explicit effect/failure contracts**, appropriate transactions and idempotency. | A token alone is not idempotency; a database transaction does not encompass arbitrary external effects. | Check denial, duplicates, concurrent requests, timeout around commit and recovery; verify effects as well as return values. |

## Make the design visible in project structure

Start with a concrete change. Suppose a new invoice vendor requires edits in both `services/invoice-service.ts` and `utils/vendor-helpers.ts`. A reader cannot tell which file translates vendor formats or where a third vendor belongs.

If suppliers have independent formats and failure handling, make the Adapter pattern visible in the tree itself.

```text
invoices/
  import-invoice.ts
  adapters/
    acme.ts
    globex.ts
```

A maintainer adds a sibling under `adapters/` and connects it in `import-invoice.ts`. Check that the import flow consumes a common invoice shape and that only the adapters interpret vendor fields and errors. A folder called `adapters/` fails this check if vendor branches still live in the caller.

Good names alone do not prove the boundary holds. Suppose `adapters/acme.ts` translates supplier fields cleanly, yet a nightly import writes them directly into the invoice record. Changing that supplier's units now requires edits in two places. Trace writes to the affected field, including jobs and imports, before claiming a single owner. Different valid callers can share one rule, so check whether another writer uses that rule or bypasses it.

Adapt the shape to the project. A flat package could use `acme-invoice-adapter.ts` and `globex-invoice-adapter.ts`. Short mappings that change together can share `invoice-adapters.ts`. An ordinary parser can stay `parse-invoice.ts`. Use the simplest name that tells the truth about the code.

Preserve public and framework-required paths. If they constrain placement, use descriptive internal paths where possible and report what remains hidden. In review-only work, show proposed paths separately and leave the tree untouched.

## Resolve and verify a material choice

Use relevant change history, incidents or measurements to test whether the apparent friction is real. Prefer sound repository idioms, but do not treat existing architecture as proof of good design. Give the recommendation, main alternative and tradeoff. Preserve contracts and prioritize recurring costs and concrete risks over cosmetic consistency.

Check the effect on the caller. Did callers lose unnecessary knowledge, an invariant gain a clear owner, or a needless layer disappear? Complexity moved into flags, configuration, globals or excessive navigation is not necessarily reduced. For important changes, challenge the claim with an independent review or realistic follow-up edit; do not ship speculative follow-up features. Metrics are clues, not design-value scores.
