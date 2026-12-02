import { defineScreen } from "@mokly/mokly";

import { relatedArm64 } from "../../../../components/related-docs.ts";
import { orgAddress } from "../../../../fixtures/org.ts";
import { LabelsScreen } from "../../../../screens/settings/labels.tsx";

const address = orgAddress("settings/labels");

const rationale =
  "Decision 3 = C of the Linux arm64 plan: a label uses a backend only when the backend serves the platform of the label, and Boat serves Linux x64 only. So a Linux arm64 label has no Boat switch and no choice of When nothing fits: its jobs wait for a free arm64 machine, as the jobs of a macOS label wait for a Mac. The plan keeps the slot rule, so a Raspberry Pi 5 with 16 GB has 1 slot. The default arm64 labels mirror the two smaller Linux x64 labels, and ciproxy-arm64-medium takes 2 slots, so it fits no Raspberry Pi. The platform names Linux x64 and Linux arm64 tell the two Linux platforms apart, as the design call of 2 December 2026 says. The sizes of the arm64 labels and the size of the arm64 image are placeholders until the protocol docs and the image build set them.";

const relatedDocs = relatedArm64("labels", "jobRouting", "overflow");

export const labels = defineScreen({
  slug: "labels",
  title: "Labels with Linux arm64 labels",
  description:
    "A what-if of 18 November: mokly-ai added a Raspberry Pi 5, office-pi-1, as its fourth machine, and runs jobs on the default Linux arm64 labels ciproxy-arm64 and ciproxy-arm64-medium. Each label names its platform under its name: Linux x64 or Linux arm64. The list shows the Linux x64 labels first, then the Linux arm64 labels. The jobs of ciproxy-arm64 run on the arm64 machines only. A job of ciproxy-arm64-medium takes 2 slots and the Pi has 1, so its jobs wait, and the list names the reason: no arm64 machine fits. The intro says that Boat runs the jobs of Linux x64 labels. Four machines pass the three of Team, so the banner offers the extra-machine add-on. Add label opens the add dialog with Linux arm64 picked, and Edit of ciproxy-arm64-medium opens its dialog.",
  rationale,
  relatedDocs,
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="arm64" />
  ),
});

export const addLabel = defineScreen({
  slug: "add-label",
  title: "Add a Linux arm64 label",
  description:
    "The add dialog of ciproxy-arm64-docker, 2 vCPU, 8 GB, and 40 GB of free disk for Docker image builds, with Linux arm64 picked from the three platforms: Linux x64, Linux arm64, and macOS. The hint says that the platform cannot change later. The VM disk uses the arm64 image. The fit line counts the arm64 machines only: the disk of office-pi-1 holds two such VMs, but its 1 slot runs 1 job at a time. The dialog has no Boat switch and no choice of When nothing fits: the jobs wait for a free arm64 machine.",
  rationale,
  relatedDocs,
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="add-arm64" />
  ),
});

export const editLabel = defineScreen({
  slug: "edit-label",
  title: "Edit a Linux arm64 label that fits no machine",
  description:
    "The dialog of ciproxy-arm64-medium, 4 vCPU and 16 GB. The platform shows with a lock beside the name, and its hint says to add a new label to change it. A job of this size takes 2 slots, more than the 1 slot of office-pi-1, so the notice says that no arm64 machine fits it, and that its jobs wait until an arm64 machine that fits connects. The arm64-only line replaces the Boat switch, as in the add dialog.",
  rationale,
  relatedDocs,
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="edit-arm64" />
  ),
});
