# Long inline code overflows the mobile docs mockup

- **Severity:** Low. **Likelihood:** Common. **Effort:** Small. **Confidence:**
  High. **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the branch `calummoore/arm-linux-support-ojmg`,
  the Milestone 1 mockup smoke test.
- **Location:** `docs/mockups/src/screens/docs/add-machine-platforms.tsx`
- **Reason:** The Linux arm64 mockups found it, but it comes from the macOS
  section, which that work did not change.

- **Background:** The docs mockup "Add a machine" shows the host name of
  the macOS image store as inline code. The name starts
  `785233830ca9` and ends `r2.cloudflarestorage.com`. Inline code in the
  mockups does not wrap.
- **Problem:** At a width of 390 px, the page is wider than the screen,
  so the reader must scroll sideways.
- **Impact if no action:** The mobile docs mockup shows a layout defect,
  and the site can copy it.
- **Root question:** How does long inline code fit a narrow docs page?
- **Options:**
  - **A.** Let inline code break anywhere on the docs pages of the
    mockups, with `overflow-wrap: anywhere`. Effort: Small.
  - **B.** Show the host name in a code block that scrolls on its own.
    Effort: Small.
- **Left out:** A shorter name, because the store gives the name.
- **Wider fix:** A, because it covers every long inline code.
- **Previous examples:** None found.
- **Related:** `plans/follow-ups/docs-inline-code-hyphen-break.md` covers
  the same mockup rule, `.inline-code` in `docs/mockups/src/styles/base.css`,
  which keeps inline code on one line. One change can settle both.
- **Recommendation:** A. One style fixes every page.
- **Action:** fix after merge, apply A, because it is outside the arm64
  work.
