import { defineScreen } from "@mokly/mokly";

import { relatedArm64 } from "../../../../components/related-docs.ts";
import { orgAddress } from "../../../../fixtures/org.ts";
import { AddMachineScreen } from "../../../../screens/machines/add-machine.tsx";
import { MachinesScreen } from "../../../../screens/machines/machines-list.tsx";

const rationale =
  "The plan of the Linux arm64 platform adds arm64 machines: any arm64 Linux machine with KVM, with the Raspberry Pi 5 as the first tested model. The same install command connects it, and it runs the jobs of Linux arm64 labels only, each in a fresh VM. It keeps the slot rule, so a Raspberry Pi 5 with 4 threads and 16 GB has 1 slot. An arm64 machine counts as one own machine at the price of any own machine, as a Mac does. It names its hardware threads, as an x64 machine does, and the platform names Linux x64 and Linux arm64 tell the two Linux platforms apart, as the design calls of 2 December 2026 say. The disk minimum of an arm64 machine is a placeholder, the minimum of an x64 machine, until the image build measures the arm64 image.";

export const list = defineScreen({
  slug: "list",
  title: "Machines with a Raspberry Pi",
  description:
    "A what-if of 18 November: mokly-ai added office-pi-1, a Raspberry Pi 5 with 16 GB, as its fourth machine, beside its three AX42 machines. The caption under each name gives the platform, Linux x64 or Linux arm64, with the threads and the memory. office-pi-1 shows its 1 slot, which runs a job of ciproxy-arm64, and its machine cache, as an x64 machine does. Slots in use count its slot with the others. Four machines pass the three of Team, so the banner offers the extra-machine add-on. office-pi-1 opens its machine page.",
  rationale,
  relatedDocs: relatedArm64("agent", "jobRouting", "metering"),
  address: orgAddress("machines"),
  render: (_props, context) => (
    <MachinesScreen viewport={context.viewport} state="arm64" />
  ),
});

export const add = defineScreen({
  slug: "add",
  title: "A Raspberry Pi connected",
  description:
    "office-pi-1 connected with the same install command as an x64 machine. The line under its name gives its threads, memory, KVM, and 1 slot, and the next line says that it runs the jobs of Linux arm64 labels. The note under the command says that a Linux machine runs x64 or arm64 Linux, names 64-bit Raspberry Pi OS with the other distributions, and gives the minimum of every Linux machine. Open Machines shows the list with the Pi.",
  rationale,
  relatedDocs: relatedArm64("agent", "agentInstall", "metering"),
  address: orgAddress("machines/new"),
  render: (_props, context) => (
    <AddMachineScreen viewport={context.viewport} state="arm64-connected" />
  ),
});
