# Probe one label in two runner groups

- **Severity:** High. **Effort:** Small. **Confidence:** Medium.
  **Harder later:** No.
- **Kind:** Post-merge task.
- **Added:** 2026-12-02, from the branch
  `calummoore/support-public-repos-sepq`, an open item of its plan.
- **Location:** `crates/ciproxy-github/src/app/pools.rs:33` (`group_name`),
  `crates/ciproxy-github/src/app/reconcile.rs` (the sync of each pool),
  `crates/ciproxy-github/src/scale_sets/sdk.rs:105` (the lookup of a scale
  set by name inside one group), and `crates/ciproxy-github/scale-sets.md`.
- **Reason:** The probe needs a disposable GitHub organization and a GitHub
  App, which the branch session did not have.

- **Terms:**
  - **Runner group:** a GitHub list of the repositories that may use a set
    of self-hosted runners.
  - **Scale set:** one ciproxy label inside a runner group, registered
    through the GitHub scale set API.
  - **Public pool:** the scale sets of the public runner group of an
    organization.
- **Background:** While the switch "Also allow public repositories" is on,
  each organization has a private runner group,
  `ciproxy-<app id>-<organization id>`, which never allows public
  repositories, and a public runner group with the same name and the
  suffix `-public`. ciproxy creates a scale set with the same label name in
  each group. Fake GitHub servers in the tests accept this. No live GitHub
  run has checked it.
- **Task:**
  1. With a disposable organization and App, turn the switch on for the
     organization.
  2. Check that GitHub creates the scale set `ciproxy` in both groups, with
     no name error.
  3. Queue a job of a private repository and one of a public repository.
     Check that each reaches only the scale set of its own group.
  4. If GitHub refuses the second scale set, the save of the switch returns
     503 and the private group keeps its old repositories. Then the public
     scale sets need their own names. Bring that change to the user as a
     decision.
- **Impact if no action:** If GitHub refuses two scale sets with one name,
  no organization can turn the switch on.
- **Needs:** A disposable GitHub organization, a GitHub App installed on
  it, and a deployed control plane with this change.
- **Done when:** Steps 2 and 3 pass, or a decision on new public scale-set
  names exists.
- **Related:**
  - `plans/follow-ups/public-repositories-live-check.md`: uses the same
    organization and can run in the same session.
  - `plans/follow-ups/public-pool-failed-save-cleanup.md`: the failed save
    of step 4 leaves the public scale sets that this item describes.
  - `plans/follow-ups/shared-saved-runner-group.md`: shares the saved
    runner-group lookup in `reconcile.rs`.
