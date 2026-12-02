import { defineScreen } from "@mokly/mokly";

import { relatedArm64 } from "../../components/related-docs.ts";
import { siteAddress } from "../../fixtures/site.ts";
import { AddMachineGuideScreen } from "../../screens/docs/add-machine-guide.tsx";

export const addMachineGuide = defineScreen({
  title: "Add a machine",
  description:
    "The guide that connects a Linux machine, x64 or arm64, or a Mac: what each needs, the sections Add an arm64 machine and Add a Mac, the install command and its token, the first job image, the machines that run fewer jobs, also a Raspberry Pi with 8 GB and a Mac with an older macOS, what follows the connection, and a repeat install. A Linux machine runs x64 or arm64 Linux, and 64-bit Raspberry Pi OS joins the supported distributions. The arm64 section names the Raspberry Pi 5 with 16 GB, its 1 slot, and the label ciproxy-arm64 that it runs, and it advises an SSD in place of a microSD card. A Mac needs about 176 GB of free disk for the macOS image and the jobs.",
  rationale:
    "The answer E to item 124: the step that shows the connected machine says that a new machine first downloads the job image and takes jobs when it is ready. No text promises a time, because a slow link makes the download long. The steps use the names of the dashboard: Setup, Machines, and Add machine. The command shows a placeholder for the token, because a docs page cannot know the token of a workspace. The agent install doc says that the same command connects a Mac, and the job routing doc says that a Mac runs at most 2 job VMs at a time. The plan of the Linux arm64 platform adds arm64 machines with the Linux distributions of x64 machines, where 64-bit Raspberry Pi OS takes the Debian path. Its design calls advise an SSD and keep 32-bit systems out, because 32-bit Linux has no KVM host. The arm64 disk minimum is a placeholder, the minimum of an x64 machine, until the image build measures the arm64 image.",
  relatedDocs: relatedArm64("agentInstall", "agent", "jobRouting", "metering"),
  address: siteAddress("docs/guides/add-a-machine"),
  render: (_props, context) => (
    <AddMachineGuideScreen viewport={context.viewport} />
  ),
});
