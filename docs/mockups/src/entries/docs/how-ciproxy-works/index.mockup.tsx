import { defineScreen } from "@mokly/mokly";

import { relatedArm64 } from "../../../components/related-docs.ts";
import { siteAddress } from "../../../fixtures/site.ts";
import { HowCiproxyWorksScreen } from "../../../screens/docs/how-ciproxy-works.tsx";

export const howCiproxyWorks = defineScreen({
  title: "How ciproxy works",
  description:
    "The docs page that explains ciproxy: the parts, a picture of the path of one job, a job on your machines, warm runners, slots and disk, overflow to Boat, the cache, and the job image. The picture shows GitHub, ciproxy, the runner, and your machine as the steps 01 to 04 of the list A job on your machines, and the other way of a job to your Boat account. Warm runners name the label of each platform: ciproxy on an x64 Linux machine, ciproxy-arm64 on an arm64 machine, and ciproxy-macos on a Mac. Overflow to Boat says that Boat runs the jobs of Linux x64 labels only, and the job image names the image of each platform.",
  rationale:
    "Cal's decision of 23 November 2026: the picture is boxes in a CSS grid with an arrow between neighbours, from the tokens, so that the site builds it with plain HTML and CSS and no new dependency. It follows the job, from left to right on a desktop and from top to bottom on a phone. Its numbers are the steps of A job on your machines, and each box says the event of its step: ciproxy keeps a warm runner ready or starts a runner, the runner runs the job, and the agent ends the VM. So the list explains the picture. The figure takes its layout from its own width, because the sidebar and On this page take part of a wide window. The other way to Boat says when a job takes it: when your machines cannot take the job in time and Boat can. That covers a label that allows only Boat, as the labels doc says, and it stays true for a macOS job, which never goes to Boat, as the job routing doc says. The parts give the Boat account the same rule, and link to Overflow to Boat for the rules. Overflow to Boat says that ciproxy starts a Boat runner only when Boat can take the job, that a macOS job waits for a free Mac, and that a job that Boat cannot take waits for your machines when its label allows them, or else stays queued in GitHub, as the job routing doc says. The picture shows no setting values and no job image, and the text keeps them. Its text is in reading order in a figure with a caption, and search leaves it out. As Cal decided on the same day, the warm runners of a Mac serve ciproxy-macos. The plan of the Linux arm64 platform proposes ciproxy-arm64 as the warm runner label of an arm64 machine. Its decision 3 = C keeps arm64 jobs off Boat, because Boat serves Linux x64 only, and its decision 1 = B gives arm64 jobs an image with the software of GitHub's arm64 runner image of the Ubuntu release of the x64 image, ubuntu-24.04-arm. The answer C to item 78: a Linux job can run its steps in any Docker image with the container: key. The software of ubuntu-latest and the sticky Docker disks are for Linux too, because a macOS job starts from an image with the software of macos-latest, and a macOS job VM has no Docker, as the agent images doc and the Docker disks doc say.",
  relatedDocs: relatedArm64(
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
