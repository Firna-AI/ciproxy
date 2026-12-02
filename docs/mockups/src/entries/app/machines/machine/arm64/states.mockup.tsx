import { defineScreen } from "@mokly/mokly";

import { relatedArm64 } from "../../../../../components/related-docs.ts";
import { orgAddress } from "../../../../../fixtures/org.ts";
import { MachineDetailScreen } from "../../../../../screens/machines/machine-detail.tsx";

const rationale =
  "The plan of the Linux arm64 platform keeps the slot rule: a slot is 2 threads and 8 GB after the host keeps a quarter of each, so a Raspberry Pi 5 with 16 GB has 1 slot, and one with 8 GB has none. An arm64 machine runs the jobs of Linux arm64 labels only, each in a fresh VM over KVM, and Boat runs none of them, as decision 3 = C says. It names its hardware threads, as an x64 machine does. Its machine cache and Docker disks work as on an x64 machine. Its disk follows the x64 image until the image build measures the arm64 image.";

export const raspberryPi = defineScreen({
  slug: "raspberry-pi",
  title: "A Raspberry Pi 5",
  description:
    "A what-if of 18 November: office-pi-1, a Raspberry Pi 5 with 4 threads, 16 GB, and a 512 GB NVMe SSD, joined as the fourth machine, beside the three AX42 machines. The subtitle names its platform, Linux arm64, and its processor, Arm Cortex-A76. After the host reserve, its threads and memory leave room for 1 slot of 2 vCPU and 8 GB. The slot runs a job of ciproxy-arm64, so its one warm runner is not ready. Health shows KVM as Virtualization. The Cache panel shows its machine cache and Docker disks. Four machines pass the three of Team, so the banner offers the extra-machine add-on.",
  rationale,
  relatedDocs: relatedArm64("agent", "jobRouting", "cache", "metering"),
  address: orgAddress("machines/office-pi-1"),
  render: (_props, context) => (
    <MachineDetailScreen viewport={context.viewport} state="arm64" />
  ),
});

export const noRoom = defineScreen({
  slug: "no-room",
  title: "A Raspberry Pi with 8 GB",
  description:
    "A second what-if: office-pi-2, a Raspberry Pi 5 with 8 GB, joined as the fourth machine in place of office-pi-1. KVM works, but the host reserve keeps a quarter of its 8 GB, and the other 6 GB are less than the 8 GB of a slot. So it connects with no slots. The notice names the cause, its memory, and the fix: an arm64 machine with 16 GB of memory or more. The Slots panel says that the jobs of Linux arm64 labels wait until an arm64 machine has a free slot, because Boat runs none of them. It never ran a job, so its cache shows No restores yet.",
  rationale,
  relatedDocs: relatedArm64("agent", "agentInstall", "jobRouting"),
  address: orgAddress("machines/office-pi-2"),
  render: (_props, context) => (
    <MachineDetailScreen viewport={context.viewport} state="arm64-no-room" />
  ),
});
