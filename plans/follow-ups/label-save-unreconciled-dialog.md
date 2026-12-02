# A saved label looks failed in the dialog

- **Severity:** Medium. **Likelihood:** Rare. **Effort:** Small.
  **Confidence:** Medium. **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the review of the branch
  `calummoore/labels-from-jobs-m5-create-path-c9d4`, pull request #150,
  the finding checks of findings 2 and 3.
- **Source:** Review.
- **Category:** Product bug.
- **Location:** `ts/app/src/state/settings-store.ts:90` and `:96`, and
  `crates/ciproxy-api/src/error.rs:161`.
- **Reason:** The dashboard had the same flow before that branch, and the
  branch changes no TypeScript.

- **Terms:**
  - **Label:** a value in `runs-on` that sends a job to ciproxy and sets
    the size of its VM. The customer adds labels in Settings, under Labels.
  - **Scale set:** the GitHub object that gets the jobs of one label in one
    organization.
  - **Unreconciled:** the result of the shared label create when the store
    saved the label, but the scale set setup on GitHub then failed.
- **Background:**
  - A label create checks the name with GitHub, saves the label, and then
    sets up its scale sets.
  - When the last step fails, the API returns HTTP 503, and the label stays
    saved.
  - The settings store reads the label list again only after a success.
- **Problem:** After that 503, the dialog says that the save failed, and
  the list does not show the saved label. A second save with the same name
  then gets 409 `conflict`, because the first save kept the label.
- **Impact if no action:** The customer sees a failure for a label that
  exists, and a retry fails with a confusing conflict.
- **Root question:** How does the dashboard show the true state after a
  label save whose scale set setup failed?
- **Options:**
  - **A.** Reload the label list after every create result, also after an
    error. The saved label then appears. Effort: Small.
  - **B.** Give the saved-but-not-set-up case its own error code. The
    dialog closes, the list reloads, and a notice says that ciproxy keeps
    trying to set up the label. This needs a retry that sets up saved
    labels with no scale set. Effort: Medium.
  - **C.** Make the API return success with a "setting up" state for the
    label, and show that state in the list. Effort: Medium.
- **Left out:** Deleting the label after a failed setup, because a later
  retry can still finish it, and the webhook path needs the saved row.
- **Wider fix:** None. This is one screen flow.
- **Previous examples:** None found.
- **Related:** `plans/labels-from-queued-jobs.md`, Milestone 6, adds a
  retry for saved labels with no scale set. Option B depends on it.
- **Recommendation:** B. It tells the customer the truth, and the retry of
  Milestone 6 makes the promise real.
- **Action:** ask the user, because B changes user-visible behaviour that
  no requirement states.
