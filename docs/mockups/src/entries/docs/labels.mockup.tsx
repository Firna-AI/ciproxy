import { defineScreen } from "@mokly/mokly";

import { relatedArm64 } from "../../components/related-docs.ts";
import { siteAddress } from "../../fixtures/site.ts";
import { LabelsReferenceScreen } from "../../screens/docs/labels-reference.tsx";

export const labelsReference = defineScreen({
  title: "Labels and VM sizes",
  description:
    "The reference page of labels: the default Linux x64, Linux arm64, and macOS labels with their platforms, sizes, and slots, the sections Linux arm64 labels and macOS labels, the free disk of a label and the VM disk of a job, how slots work, custom labels with the setting When nothing fits, and where a job runs. The arm64 section says that a Raspberry Pi 5 with 16 GB has 1 slot, that a Pi runs ciproxy-arm64, and that a job of ciproxy-arm64-medium takes 2 slots. Boat runs the jobs of Linux x64 labels only, so the Boat sentences name that platform.",
  rationale:
    "The labels and sizes are the ones that Settings shows for mokly-ai, so a reader finds the same values in the dashboard. As the answer to item 77 says, the disk of a label is the free disk of each job, as GitHub states the disk of its runners. The labels doc says that a label keeps its platform, and that a macOS label runs on the Macs only. Decision 3 = C of the Linux arm64 plan: a label uses Boat only when Boat serves its platform, and Boat serves Linux x64 only. The sizes of the arm64 and macOS labels are proposals until the user decides them.",
  relatedDocs: relatedArm64("labels", "jobRouting", "overflow"),
  address: siteAddress("docs/reference/labels"),
  render: (_props, context) => (
    <LabelsReferenceScreen viewport={context.viewport} />
  ),
});
