// A what-if of 18 November: mokly-ai also allows its two public
// repositories, as Public repositories of security.md says. A switch of the
// organization allows them, off by default, and the public placement says
// where their trusted jobs run. With "Boat only", the default, no job of a
// public repository runs on an own machine. A pull request from a fork,
// octo-dev/mokly-examples, asks for the label ciproxy. Boat takes the job,
// and ciproxy ends it before its first step, because its code comes from a
// fork. The job fails on GitHub, is not a start, and shows as Refused: fork.
// The savings report leaves out the jobs of public repositories, because
// GitHub-hosted standard runners are free for them.

import type { JobDetail } from "./job-details.ts";
import { onBoat, repositoryName, type Job } from "./jobs.ts";
import type { Repository } from "./settings.ts";
import { labelNamed } from "./settings.ts";
import { boatSizeFor } from "./sizes.ts";

/** The public repositories of mokly-ai that the GitHub App can see. */
export const publicRepositories: readonly Repository[] = [
  { name: "mokly-examples", selected: true },
  { name: "mokly-plugins", selected: false },
];

/** Where the trusted jobs of public repositories run. */
export type PublicPlacement = "boat" | "machines";

/** The risk text beside the switch, as security.md gives it. */
export const publicRiskText =
  "Anyone on GitHub can open a pull request on a public repository. ciproxy refuses the jobs of pull requests from forks, so their code never runs on your runners.";

/** The fork that opened the pull request of the refused job. */
export const forkRepository = "octo-dev/mokly-examples";

/** The runs-on line that sends fork jobs to a GitHub-hosted runner. */
export const forkRunsOn =
  "runs-on: ${{ github.event.pull_request.head.repo.fork && 'ubuntu-latest' || 'ciproxy' }}";

const label = labelNamed("ciproxy");

/** The refused job as the job page shows it. */
export const refusedDetail: JobDetail = {
  name: "test",
  context: `${repositoryName("mokly-examples")} · CI · #88 Fix a typo in the README`,
  ref: "#88",
  where: onBoat,
  label: label.name,
  request: label,
  boatSize: boatSizeFor(label),
  why: `The code of this job comes from the fork ${forkRepository}, so ciproxy ended it before its first step.`,
  result: "refused",
  refused: true,
  timeline: [
    { time: "14:26:02", text: "Queued on GitHub" },
    { time: "14:26:02", text: "Runner started on Boat, the public placement" },
    { time: "14:26:20", text: "Taken by the Boat runner" },
    { time: "14:26:21", text: "Refused: the code comes from a fork" },
  ],
  waited: "18s",
  duration: "1s",
  cache: { source: "none" },
};

/** The refused job as a row of History. */
export const refusedJob: Job = {
  id: "public-refused",
  name: refusedDetail.name,
  workflow: "CI",
  repo: "mokly-examples",
  ref: refusedDetail.ref,
  state: "refused",
  where: onBoat,
  time: "1s",
  label: label.name,
  waited: "18s",
  finished: "14:26",
};

/** The jobs of public repositories that the savings report leaves out. */
export const publicJobsLeftOut = 1286;
