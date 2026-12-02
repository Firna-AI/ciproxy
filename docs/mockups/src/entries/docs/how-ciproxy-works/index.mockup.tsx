import { defineScreen } from "@mokly/mokly";

import { relatedMvp } from "../../../components/related-docs.ts";
import { siteAddress } from "../../../fixtures/site.ts";
import { HowCiproxyWorksScreen } from "../../../screens/docs/how-ciproxy-works.tsx";

export const howCiproxyWorks = defineScreen({
  title: "How ciproxy works",
  description:
    "The docs page explains how ciproxy runs jobs on your machines and on overflow providers. The picture shows GitHub, ciproxy, the runner, and your machine as steps 01 to 04 of A job on your machines. It also shows where a Linux job goes when the label order sends it to an overflow provider.",
  rationale:
    "Cal's decision of 23 November 2026: the site builds the picture with plain HTML, CSS grid, and tokens. The steps follow the job from left to right in a wide article and from top to bottom in a narrow article. The figure uses its own width because the sidebar and On this page take part of the window. Its step numbers match the list A job on your machines. The path to the provider follows the label order, which can put a provider first. The figure has a caption, and search indexes the text of the page. As Cal decided on the same day, the warm runners of a Mac serve ciproxy-macos. The answer C to item 78 applies to Linux jobs, which can run their steps in a Docker image with the container: key.",
  relatedDocs: relatedMvp(
    "architecture",
    "jobRouting",
    "overflow",
    "agent",
    "cache",
  ),
  address: siteAddress("docs/how-ciproxy-works"),
  render: (_props, context) => (
    <HowCiproxyWorksScreen viewport={context.viewport} />
  ),
});
