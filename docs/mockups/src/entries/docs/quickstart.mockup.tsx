import { defineScreen } from "@mokly/mokly";

import { paths } from "../../components/paths.ts";
import { relatedArm64 } from "../../components/related-docs.ts";
import { siteAddress } from "../../fixtures/site.ts";
import { QuickstartScreen } from "../../screens/docs/quickstart.tsx";

export const quickstart = defineScreen({
  title: "Quickstart",
  description:
    "Five steps from sign-in to the first job on an own machine: install the GitHub App, run the install command of Setup, connect Boat with a monthly spend limit, change runs-on, and push. The notice before the steps names an arm64 Linux machine, such as a Raspberry Pi 5 with 16 GB, for Linux arm64 jobs, and the runs-on step says that a job for an arm64 machine names ciproxy-arm64.",
  rationale:
    "The code blocks are the same install command and workflow change that setup shows in the dashboard, so the docs and the product never disagree. A placeholder takes the place of the token, because a docs page cannot know the token of a workspace. The text follows the Quickstart of the site sentence by sentence. The answer E to item 124: the machine step says that a new machine first downloads the job image and takes jobs when it is ready. The push step promises no start at once, because the first job can wait for the image or start on Boat. No text promises a time.",
  relatedDocs: relatedArm64("agent", "labels", "jobRouting", "security"),
  address: siteAddress("docs/quickstart"),
  useCasePaths: [paths.flowLandingToSignIn],
  render: (_props, context) => <QuickstartScreen viewport={context.viewport} />,
});
