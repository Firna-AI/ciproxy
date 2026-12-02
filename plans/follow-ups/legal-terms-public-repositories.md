# Legal terms say private repositories only

- **Severity:** Medium. **Effort:** Small. **Confidence:** High.
  **Harder later:** No.
- **Kind:** Needs decision.
- **Added:** 2026-12-02, from the branch
  `calummoore/support-public-repos-sepq`.
- **Location:** `ts/site/src/data/legal-terms.ts:26` (section "The
  service"), `ts/site/src/data/legal-terms.ts:40` (section "Accounts,
  workspaces, and organizations"), and the section "Changes to these
  terms" at about line 137 of the same file.
- **Reason:** The text is legal copy, and only the user approves it.

- **Terms:**
  - **Fork job:** a job of a public repository whose code comes from a
    fork: the head repository of its run is not the repository itself.
  - **Trusted job:** a job of a public repository that is not a fork job.
  - **Public placement:** where trusted public jobs run: "Boat only" or
    "Your machines and Boat".
- **Background:** An organization can now allow its public repositories
  with the switch "Also allow public repositories", off by default.
  ciproxy then runs their trusted jobs and refuses each fork job before
  its first step. `docs/protocol/security.md`, section "Public
  repositories", gives the rule.
- **Problem:** Line 26 says "ciproxy serves GitHub organizations and
  private repositories only" and "Public repositories do not get ciproxy
  runners". That now contradicts the product. Line 40 says "An Admin can
  allow all private repositories or selected repositories". It is
  incomplete, because with the switch on, all repositories include the
  public ones.
- **Impact if no action:** The terms promise less than the product does,
  and they do not state the fork rule that protects the customer.
- **Root question:** What do the terms say about public repositories?
- **Options:**
  - **A.** An agent rewrites lines 26 and 40 from the security doc: the
    switch, the fork refusal, and that the customer is responsible for a
    trusted workflow that checks out code from a fork. The change follows
    "Changes to these terms": a new version with a new effective date. The
    user reviews the text. Effort: Small.
  - **B.** Keep the text until the legal review of
    `plans/follow-ups/legal-pages-approval.md`, and change it there.
    Effort: Small.
- **Left out:** Removing the sentences, because the terms then say nothing
  about which repositories the service runs.
- **Wider fix:** None, because the legal review holds all legal text.
- **Previous examples:** None found.
- **Related:** `plans/follow-ups/legal-pages-approval.md`: the user
  completes and approves the same terms there.
- **Recommendation:** A. The terms then match the product before the legal
  review.
- **Action:** ask the user, because only the user approves legal text.
