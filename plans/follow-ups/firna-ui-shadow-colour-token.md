# Firna controls hard-code their shadow colour

- **Severity:** Low. **Effort:** Medium. **Confidence:** High.
  **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the review of the branch
  `calummoore/labels-from-jobs-m1-mockups-cdlo`, pull request #152, the
  check of finding 5.
- **Location:** The `Switch`, `SegmentedControl`, dropdown popover, and
  modal frame of the npm package `@firna/ui` 4.0.0, for example
  `dist/switch/switchStyles.js`. ciproxy uses them in
  `docs/mockups/src/screens/settings/` and `ts/app/src/screens/`.
- **Reason:** The fix belongs to the `@firna/ui` repository, not to
  ciproxy.

- **Terms:**
  - **`@firna/ui`:** the shared React Native and web UI library of the
    Firna products, published on npm.
  - **Graphite:** the ciproxy product look. `@ciproxy/tokens` is the one
    source of its colours, fonts, and radii.
- **Background:** The ciproxy mockups and dashboard use the Firna switch,
  for example for "Create labels from jobs", the label placement, and the
  Boat settings. They pass the Graphite theme to Firna.
- **Problem:** Firna 4.0.0 draws the knob shadow of its switch with the
  literal colour `rgba(0, 0, 0, 0.2)`. Its segmented control, dropdown
  popovers, and modal frame also use fixed shadow colours. No theme token
  controls them. The knob radius comes from its diameter, which already
  gives the same circle as the Graphite `pill` radius.
- **Impact if no action:** A change of the Graphite shadow colour does not
  reach these controls.
- **Root question:** How do the shared controls take their shadow colour
  from the theme of each product?
- **Options:**
  - **A.** Add a shadow colour token to the Firna theme, use it in each
    control, and update ciproxy to that Firna release. Effort: Medium.
  - **B.** Keep the fixed shadows. Effort: Small.
- **Left out:** A local ciproxy switch, because the rule of the mockups
  says to use `@firna/ui` before building a control, and it fixes only
  one control. A CSS override, because it depends on private Firna markup.
- **Wider fix:** A.
- **Previous examples:** `plans/follow-ups/firna-ui-label-weight-token.md`,
  the fixed label weight of Firna controls.
- **Related:** `plans/follow-ups/firna-ui-label-weight-token.md`. One Firna
  release can carry both tokens.
- **Recommendation:** A.
- **Action:** fix after merge, apply A, because it needs a Firna release.
