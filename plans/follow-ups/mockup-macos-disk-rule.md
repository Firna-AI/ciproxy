# Mockups give a Mac the Linux image budget

- **Severity:** Low. **Likelihood:** Common. **Effort:** Small. **Confidence:**
  High. **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the branch `calummoore/arm-linux-support-ojmg`,
  the Milestone 1 mockups.
- **Location:** `docs/mockups/src/fixtures/hardware.ts:24`
- **Reason:** The Linux arm64 mockups found it, but the macOS disk rule is
  outside that work.

- **Background:** `docs/protocol/job-routing-capacity.md` sets the
  default image budget at 140 GB on Linux and at 100 GB on a Mac. The
  mockups have one value, `imageBudgetGb = 140`, and use it for every
  machine. They also give a macOS job the disk rule of a Linux VM.
- **Problem:** The mockups show a Mac with 40 GB less job disk than the
  protocol gives it.
- **Impact if no action:** A reader of the mockups learns a wrong disk
  rule for Macs.
- **Root question:** How do the mockups follow the disk rule of each
  platform?
- **Options:**
  - **A.** Give each platform its image budget and job disk rule in the
    fixtures, from `docs/protocol/job-routing-capacity.md`. Effort: Small.
  - **B.** Change nothing, and note the gap in the macOS entries.
    Effort: Small.
- **Left out:** None.
- **Wider fix:** A, because a value per platform also serves Linux arm64.
- **Previous examples:** None found.
- **Recommendation:** A. The mockups are part of the spec.
- **Action:** fix after merge, apply A, because it is outside the arm64
  work.
