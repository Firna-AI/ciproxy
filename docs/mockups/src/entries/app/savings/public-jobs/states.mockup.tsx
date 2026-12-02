import { defineScreen } from "@mokly/mokly";

import { related } from "../../../../components/related-docs.ts";
import { orgAddress } from "../../../../fixtures/org.ts";
import { SavingsScreen } from "../../../../screens/savings/savings.tsx";

export const publicJobs = defineScreen({
  slug: "public-jobs",
  title: "The report leaves out public repositories",
  description:
    "A what-if of the release: mokly-ai also allows its public repositories, whose 1,286 jobs ran on ciproxy in the range. The figures, the costs, and the starts cover the private repositories only, and a caption under the comparison says how many jobs it leaves out and why. The machine cost and the plan price stay whole.",
  rationale:
    "metering.md, Savings report: GitHub-hosted standard runners are free for public repositories, so their jobs would make the savings mislead. No fair share of the machine cost or the plan price exists, so both stay whole, and the claim stays conservative.",
  relatedDocs: related("metering", "security"),
  address: orgAddress("savings"),
  render: (_props, context) => (
    <SavingsScreen viewport={context.viewport} state="public-jobs" />
  ),
});
