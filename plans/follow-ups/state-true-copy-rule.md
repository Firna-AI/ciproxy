# No copy rule for text in every state

- **Severity:** Low. **Effort:** Small. **Confidence:** Medium.
  **Harder later:** No.
- **Kind:** Fix after merge.
- **Added:** 2026-12-02, from the review of the branch
  `calummoore/labels-from-jobs-m1-mockups-cdlo`, pull request #152, the
  wider fix of finding 6.
- **Source:** Review.
- **Category:** Process.
- **Location:** The `## Copy` section of the `product-ui` skill in the
  `futex-ai/skills` repository.
- **Reason:** The rule belongs to the shared skills repository, not to
  ciproxy.

- **Background:** The Labels tab of the mockups showed "ciproxy adds a
  missing label when a job asks for it" also when the switch "Create
  labels from jobs" was off. Commit `3428fd37` fixed a similar case, a
  claim offer shown when its conditions did not hold.
- **Problem:** The copy rules of the `product-ui` skill do not say that a
  sentence must be true in each state that shows it.
- **Impact if no action:** Each new screen state can repeat the defect, and
  only a review finds it.
- **Root question:** How do writers keep each sentence true in every state
  that shows it?
- **Options:**
  - **A.** Add a copy rule to the `product-ui` skill: each sentence is true
    in each state that shows it, and a sentence about a setting names the
    setting or sits beside it. Effort: Small.
- **Left out:** A lint, because no tool can judge if a sentence is true.
  Only one real option exists.
- **Wider fix:** A.
- **Previous examples:** Commit `3428fd37`.
- **Recommendation:** A.
- **Action:** fix after merge, apply A, because it is a change in another
  repository.
