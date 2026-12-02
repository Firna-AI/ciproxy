# Wait text differs between mockups and dashboard

- **Severity:** Low. **Likelihood:** Rare. **Effort:** Small. **Confidence:**
  Medium. **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the branch `calummoore/arm-linux-support-ojmg`,
  the Milestone 1 mockups.
- **Location:** `docs/mockups/src/screens/settings/label-list.tsx:62`
- **Reason:** The Linux arm64 mockups found it, but the Linux x64 wording is
  outside that work.

- **Background:** The labels list says where the jobs of a label run. When
  no place fits a Linux x64 label, the mockup says "Waits: nothing fits".
  The dashboard picks the words in `waitReason` of
  `ts/app/src/view/settings-labels.ts`. When Boat is not connected, it
  says "no machine fits".
- **Problem:** For a Linux x64 label in a workspace with no Boat account,
  the mockup and the dashboard give different words.
- **Impact if no action:** The spec and the product disagree on one line.
- **Root question:** Which words does the labels list give when no Boat
  account exists?
- **Options:**
  - **A.** The mockup follows the dashboard: "no machine fits" when Boat
    is not connected. Effort: Small.
  - **B.** The dashboard follows the mockup: "nothing fits". Effort: Small.
- **Left out:** None.
- **Wider fix:** None, because this is one line of wording.
- **Previous examples:** None found.
- **Recommendation:** A. Without Boat, only the machines were checked.
- **Action:** fix after merge, apply A, because it is outside the arm64
  work.
