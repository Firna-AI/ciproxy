# The Boat runner image check failed once

- **Severity:** Low. **Effort:** Small. **Confidence:** Low.
  **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the branch
  `calummoore/support-public-repos-sepq`.
- **Location:** `image/check-boat-runner.py`, which tests
  `image/boat-runner-entry.sh`, `image/runner-entry.sh`,
  `image/boat-runner-stderr.py`, and `image/boat-runner-errors.sh`.
- **Reason:** The failure output was not kept, so the failed test is
  unknown, and the change that saw it only changed one probe name in
  `image/runner-entry.sh` (`ciproxy-handoff-protocol-2` to `-3`).

- **Terms:**
  - **Boat sandbox:** a rented VM that runs one GitHub runner when the own
    machines are busy.
- **Background:** `sudo python3 image/check-boat-runner.py` runs 5 tests of
  the scripts that start the GitHub runner in a Boat sandbox. Two tests run
  a subprocess with `timeout=30` (lines 238 and 262), and
  `test_stderr_retains_a_redacted_prefix_and_drains_the_burst` (line 156)
  checks the drain of a burst of stderr output.
- **Problem:** One run reported `FAILED (failures=1)`. The next 4 runs
  passed. The suspected source is the stderr drain test, because the drain
  depends on the timing of a child process, as
  `plans/follow-ups/boat-runner-stderr-drain.md` describes. Nobody proved
  it.
- **Impact if no action:** The check can fail at random and hide a real
  failure.
- **Root question:** Which test of the check fails at random, and why?
- **Options:**
  - **A.** Run the check 50 times with its output saved, find the failed
    test, and fix its cause. Effort: Small.
  - **B.** Drop this item when 50 runs pass. Effort: Small.
- **Left out:** A retry in the check, because it hides the cause.
- **Wider fix:** None, because the cause is not known yet.
- **Previous examples:** None found.
- **Related:**
  - `plans/follow-ups/boat-runner-stderr-drain.md`: the likely cause.
  - `plans/follow-ups/boat-fallback-journal-assertion.md`: another problem
    in the same check file.
  - `plans/follow-ups/image-checks-in-gate.md`: the gate does not run this
    check, so a failure shows only in a manual run.
- **Recommendation:** A. It finds the cause. When all 50 runs pass, apply
  B.
- **Action:** fix after merge, apply A, because the failure needs its
  output before a fix.
