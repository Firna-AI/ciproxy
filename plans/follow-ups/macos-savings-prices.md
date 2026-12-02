# The savings report prices macOS and arm64 jobs at x64 rates

- **Severity:** Medium. **Effort:** Small. **Confidence:** Medium.
  **Harder later:** No.
- **Kind:** Post-merge task.
- **Added:** 2026-11-23, from `calummoore/support-mac-os-kq1u`, the end of
  the plan `plans/macos-own-machines.md`.
- **Location:** the savings calculation and its GitHub price list
  (`crates/ciproxy-control-plane/README.md` names the source; the
  configuration in `crates/ciproxy-api/pages-and-billing.md`).
- **Reason:** Decision 19 of the plan.

- **Background:** GitHub charges more per minute for macOS runners than for
  Linux x64 runners, and less for Linux arm64 runners. The savings report
  has one GitHub price list for Linux x64. On 2 December 2026 the branch
  `calummoore/arm-linux-support-ojmg` added Linux arm64 jobs on own
  machines, with the same price list.
- **Problem:** Savings from macOS jobs show too low. Savings from Linux
  arm64 jobs show too high.
- **Options:**
  - **A.** Add GitHub's macOS and Linux arm64 prices, and choose the list
    by the label's platform. Effort: Small.
  - **B.** Leave macOS and Linux arm64 jobs out of the report. Effort:
    Small.
- **Recommendation:** A.
- **Action:** fix after merge.
