# Default macOS labels warn in workspaces without a Mac

- **Severity:** Low. **Effort:** Medium. **Confidence:** High.
  **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the mockup work of the branch
  `calummoore/labels-from-jobs-m1-mockups-cdlo`, pull request #152.
- **Source:** Implementation.
- **Category:** UX wording.
- **Location:** `ts/app/src/view/settings-labels.ts:61`, `macPlacement`.
- **Reason:** The mockup branch may not change `ts/app`, and the open
  user decision on the macOS labels of the main mockup story covers the
  same screens.

- **Background:** Every workspace starts with five default labels. Two of
  them, `ciproxy-macos` and `ciproxy-macos-medium`, are macOS labels that
  run only on the customer's own Macs. The Labels tab shows where the jobs
  of each label run.
- **Problem:** In a workspace with no Mac, `macPlacement` returns "Waits:
  no Mac fits" with a warning dot for both default macOS labels. Most
  workspaces have no Mac, so most label lists show two warnings that the
  customer did not cause.
- **Impact if no action:** Customers see warnings on labels they never
  use, and real warnings stand out less.
- **Root question:** How does the Labels tab describe a macOS label in a
  workspace that has no Mac?
- **Options:**
  - **A.** Show a calm text, such as "Runs on your Macs. You have no Mac
    yet.", with no warning dot, when the workspace has no Mac at all. Keep
    the warning when Macs exist but none fits. Effort: Medium.
  - **B.** Keep the warning. Effort: Small.
- **Left out:** Hiding macOS labels in a workspace without a Mac, because
  the prefix rule `ciproxy-macos` uses `ciproxy-macos` as its template.
- **Wider fix:** None. This is one screen text.
- **Previous examples:** None found.
- **Related:** the open decision on the macOS labels of the main mockup
  story, in `plans/labels-from-queued-jobs.md`. Its option C is this
  change.
- **Recommendation:** A.
- **Action:** ask the user, because A changes user-visible text that the
  mockups and the dashboard show today.
