# Label save says retry when no organization is active

- **Severity:** Low. **Likelihood:** Rare. **Effort:** Small.
  **Confidence:** Medium. **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the review of the branch
  `calummoore/labels-from-jobs-m5-create-path-c9d4`, pull request #150,
  the check of finding 6.
- **Source:** Review.
- **Category:** UX wording.
- **Location:** `ts/app/src/view/settings-label-form.ts:167`.
- **Reason:** The branch kept the HTTP 503 of the label create and changed
  no TypeScript.

- **Terms:**
  - **Active organization:** a GitHub organization of the workspace whose
    App installation is not suspended or removed. Only such an
    organization can check a new label name with GitHub.
- **Background:** A label create first checks the name with GitHub in each
  active organization. With no active organization, the API returns HTTP
  503 `unavailable`, and no label is saved. The label dialog maps every
  `unavailable` to one text.
- **Problem:** The dialog then says "ciproxy could not reach GitHub or
  your machines. Try again." A retry cannot work until an organization is
  active again, and the Labels tab still offers Add label.
- **Impact if no action:** An Admin retries a save that cannot succeed,
  and does not learn that the App is suspended or removed.
- **Root question:** How does the dialog tell an Admin why a label cannot
  be saved while no organization is active?
- **Options:**
  - **A.** Give this case its own problem code, and show "Install or
    resume the ciproxy GitHub App in an organization first." Effort: Small.
  - **B.** Hide Add label while no organization is active, with the same
    sentence on the Labels tab. Effort: Medium.
- **Left out:** A text change only, because the dialog cannot tell this
  503 from a GitHub outage without a separate code.
- **Wider fix:** None. This is one screen flow.
- **Previous examples:** None found.
- **Recommendation:** A. It is small, and it names the step that fixes the
  problem.
- **Action:** ask the user, because A changes user-visible text and adds an
  API code that no requirement states.
