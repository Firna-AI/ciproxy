# A failed switch save leaves public scale sets

- **Severity:** Low. **Likelihood:** Rare. **Effort:** Small.
  **Confidence:** Medium. **Harder later:** No.
- **Kind:** Fix after merge.
- **Added:** 2026-12-02, from the branch
  `calummoore/support-public-repos-sepq`, its security review.
- **Location:** `crates/ciproxy-github/src/app/reconcile.rs:94-113`
  (`prepare_edit`, the restore after a failed edit),
  `crates/ciproxy-github/src/app/pools.rs:22` (`active_pools`), and
  `crates/ciproxy-github/src/app/retirement.rs:33` (`retire_bindings`).
- **Reason:** No code runs on the scale sets that stay, so the cleanup can
  wait.

- **Terms:**
  - **Public runner group:** the runner group of an organization that
    allows public repositories. Its name is the private group name with the
    suffix `-public`.
  - **Scale set:** one ciproxy label inside a runner group.
- **Background:** The repository settings save the switch "Also allow
  public repositories" only after GitHub accepts the private group, the
  public group, and every scale set. When GitHub refuses one of them,
  `set_repository_access` fails, the API handler
  (`crates/ciproxy-api/src/handlers/organizations.rs:94`) answers 503, and
  `prepare_edit` puts the saved settings back on GitHub. The test
  `an_admin_edit_saves_the_switch_only_after_github_accepts_it` in
  `crates/ciproxy-github/tests/integration/public_pool_tests.rs:215` covers
  the saved state of this path.
- **Problem:** The first attempt can update the public group (allow public
  repositories, the public repository list) and create some public scale
  sets before a later call fails. The restore runs with the switch off, so
  `active_pools` leaves out the public pool, and the public group keeps its
  new list. `retire_bindings` sees only saved bindings, so the new public
  scale sets stay on GitHub with no store row. The test above checks only
  the saved state, not the scale sets on GitHub.
- **Impact if no action:** These scale sets have no listener and no runner,
  so no code runs on them. A public job that names their label can wait
  until GitHub cancels it after 24 hours.
- **Root question:** How does a failed save leave GitHub as it was?
- **Options:**
  - **A.** In the restore, also empty the public group's repository list
    and remove each public scale set that the failed attempt created,
    found by name in the public group. Effort: Small.
  - **B.** Create the public group and its scale sets in a second step,
    only after the private group succeeds, and undo that step on failure.
    Effort: Medium.
- **Left out:** Deleting the public group, because a group with no scale
  set and no repository takes no job.
- **Wider fix:** None, because the restore is the one path that undoes an
  edit.
- **Previous examples:** None found.
- **Related:** `plans/follow-ups/public-runner-group-probe.md`: if GitHub
  refuses the second scale set name, this failure happens on each save.
- **Recommendation:** A. It fixes the restore with the least change.
- **Action:** fix after merge, apply A, because no code runs on the
  scale sets that stay.
