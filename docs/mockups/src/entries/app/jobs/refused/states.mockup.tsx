import { defineScreen } from "@mokly/mokly";

import { related } from "../../../../components/related-docs.ts";
import { orgAddress } from "../../../../fixtures/org.ts";
import { JobDetailScreen } from "../../../../screens/jobs/job-detail.tsx";
import { JobsHistoryScreen } from "../../../../screens/jobs/jobs-history.tsx";

const rationale =
  "security.md, The fork rule: ciproxy refuses each job of a public repository whose code comes from a fork, with every event. job-routing.md, Refused jobs: GitHub cannot give a job to another runner after a runner takes it, so the job fails before its first step, and its log and page give the runs-on line. metering.md: a refused job is not a start.";

export const job = defineScreen({
  slug: "job",
  title: "A job that ciproxy refused",
  description:
    "A what-if of 18 November: mokly-ai allows its public repositories with Boat only. A pull request from the fork octo-dev/mokly-examples asks for the label ciproxy. Boat took the job, and ciproxy ended it before its first step. The header says Refused: fork, the job counts as no start and shows no cache, and the last panel gives the runs-on line that sends fork jobs to a GitHub-hosted runner.",
  rationale,
  relatedDocs: related("security", "jobRouting", "metering"),
  address: orgAddress("jobs/48213990"),
  render: (_props, context) => (
    <JobDetailScreen viewport={context.viewport} state="refused" />
  ),
});

export const history = defineScreen({
  slug: "history",
  title: "History with a refused job",
  description:
    "The same what-if in History: the refused job leads the list with a red dot and Refused: fork. Its name opens its page.",
  rationale,
  relatedDocs: related("security", "jobRouting"),
  address: orgAddress("jobs/history"),
  render: (_props, context) => (
    <JobsHistoryScreen viewport={context.viewport} state="refused" />
  ),
});
