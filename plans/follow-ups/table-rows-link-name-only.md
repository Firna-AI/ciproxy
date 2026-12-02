# Machine and job rows link only the name

- **Severity:** Low. **Effort:** Medium. **Confidence:** Medium.
  **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the mockup work of the branch
  `calummoore/labels-from-jobs-m1-mockups-cdlo`, pull request #152.
- **Source:** Implementation.
- **Category:** Mockup.
- **Location:** `docs/mockups/src/screens/machines/machine-table.tsx` and
  `docs/mockups/src/screens/jobs/job-tables.tsx`.
- **Reason:** These tables are outside the labels feature.

- **Background:** The `product-ui` skill says that a list row that leads
  to one place is one link as a whole. The new prefix rule rows of the
  Labels tab follow this rule.
- **Problem:** The machine table and the job tables link only the name in
  each row, not the whole row.
- **Impact if no action:** The rows are harder to open on touch screens,
  and the tables differ from the rule rows.
- **Root question:** Which row pattern do the machine and job tables use?
- **Options:**
  - **A.** Make each row one link in the mockups and the dashboard, with
    the shared row link that the open decision on the label rows proposes.
    Effort: Medium.
  - **B.** Keep the name links. Effort: Small.
- **Left out:** A row link in each table on its own, because one shared
  row link keeps them the same.
- **Wider fix:** A.
- **Previous examples:** The label rows with a trailing Edit button, an
  open decision in `plans/labels-from-queued-jobs.md`.
- **Related:** that open decision. A depends on its answer.
- **Recommendation:** A.
- **Action:** ask the user, because A changes existing screens.
