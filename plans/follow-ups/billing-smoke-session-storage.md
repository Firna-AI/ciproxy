# Two billing browser smokes fail on sessionStorage

- **Severity:** Low. **Effort:** Small. **Confidence:** High.
  **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the branch
  `calummoore/support-public-repos-sepq`. The failure is also on `main` at
  commit `3760f9b`.
- **Location:** `ts/app/scripts/browser-pages-capabilities.ts:30` (the
  `init` script of the saved checkout cases) and
  `ts/app/scripts/browser-pages-runtime.ts:65` (which applies it with
  `context.addInitScript`).
- **Reason:** The failure is older than the branch that found it and has no
  link to its work.

- **Terms:**
  - **Viewer:** the workspace role that sees jobs, machines, savings, and
    Plan and usage, and changes nothing.
  - **Fixture harness:** `ts/app/scripts/harness-server.ts`, which serves
    the app export with a fake API.
- **Background:** The page browser smoke,
  `ts/app/scripts/browser-pages-smoke.ts`, drives headless Chrome against
  the fixture harness at 1440, 720, and 390 pixels, 312 checks in all. Two
  Viewer cases put a saved Stripe address in `sessionStorage` before the
  page loads, then check that a Viewer gets no payment action.
- **Problem:** The cases `viewer-saved-checkout-usage` and
  `viewer-saved-checkout-plans` fail at all three widths, 6 of 312 checks.
  The recorded trace has the error `SecurityError: Failed to read the
  'sessionStorage' property from 'Window': Access is denied for this
  document.` The same steps by hand give no error. The cause is not
  proven. `addInitScript` runs the script in every document of the
  context, so the likely cause is a document with no storage access, such
  as the first blank page before the navigation to the harness.
- **How to repeat:** Run `npm --prefix ts run app:export`, then
  `node ts/app/scripts/harness-server.ts --port=4350`. In a second shell,
  set `CIPROXY_HARNESS_URL=http://127.0.0.1:4350` and
  `CIPROXY_PLAYWRIGHT_PATH` to the absolute path of
  `playwright-core/index.mjs` (for example under `ts/node_modules`), then
  run
  `node ts/app/scripts/browser-pages-smoke.ts --case=viewer-saved-checkout-usage`.
- **Impact if no action:** Each complete smoke run fails, so a real
  failure in these pages can hide among them.
- **Root question:** How do the two cases set the saved address before the
  page reads it?
- **Options:**
  - **A.** Guard the `init` script: write to `sessionStorage` only when
    `location.origin` is the harness origin, in a `try` block. Effort:
    Small.
  - **B.** Let the harness serve the saved address through a fixture
    control, and drop the `init` script. Effort: Medium.
- **Left out:** Removing the cases, because they check a role rule.
- **Wider fix:** A, applied to each `init` script that touches storage.
  `ts/app/scripts/browser-late-approval.ts` and
  `ts/app/scripts/browser-pages-screens.ts` also have `init` scripts, which
  nobody checked for the same problem.
- **Previous examples:** None found.
- **Related:** `plans/follow-ups/dashboard-tests-outside-gate.md`: the gate
  does not run these smokes, so the failure did not stop a merge.
- **Recommendation:** A. It is the smallest change that keeps the case.
- **Action:** fix after merge, apply A, because the failure is in the test
  setup only.
