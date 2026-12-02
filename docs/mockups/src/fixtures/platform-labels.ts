// The default labels of the Linux arm64 and macOS platforms, which every
// workspace has beside the Linux x64 labels of settings.ts, and the labels
// that the add dialogs of those platforms add. Their jobs run on the arm64
// machines of arm64-machines.ts and the Macs of macs.ts in the what-ifs of
// those platforms, and never on Boat. The default labels of both platforms
// mirror the two smaller Linux x64 labels. Their sizes are proposals until
// the user decides them. ciproxy-arm64-medium takes 2 slots, so it fits no
// Raspberry Pi.

import type { Label } from "./settings.ts";
import { defaultMacosLabelSize } from "./sizes.ts";

/**
 * The default arm64 label ciproxy-arm64, which the warm runners of an arm64
 * machine serve. Its jobs run on office-pi-1 in the what-ifs of arm64 jobs.
 */
export const arm64Label: Label = {
  name: "ciproxy-arm64",
  platform: "linux-arm64",
  vcpu: 2,
  memoryGb: 8,
  freeDiskGb: 20,
  jobs: 412,
  whenNothingFits: "wait",
};

/**
 * The default arm64 label ciproxy-arm64-medium. A job of its size takes 2
 * slots, more than a Raspberry Pi has, so mokly-ai runs none.
 */
export const arm64MediumLabel: Label = {
  name: "ciproxy-arm64-medium",
  platform: "linux-arm64",
  vcpu: 4,
  memoryGb: 16,
  freeDiskGb: 20,
  jobs: 0,
  whenNothingFits: "wait",
};

/** The default arm64 labels, which every workspace has. */
export const arm64Labels: readonly Label[] = [arm64Label, arm64MediumLabel];

/** A new arm64 label for Docker image builds, which the add dialog adds. */
export const arm64DockerLabel: Label = {
  name: "ciproxy-arm64-docker",
  platform: "linux-arm64",
  vcpu: 2,
  memoryGb: 8,
  freeDiskGb: 40,
  jobs: 0,
  whenNothingFits: "wait",
};

/** The default macOS label ciproxy-macos. */
export const macosLabel: Label = {
  name: "ciproxy-macos",
  platform: "macos",
  ...defaultMacosLabelSize,
  jobs: 1_204,
  whenNothingFits: "wait",
};

/**
 * The default macOS labels, which every workspace has. Their jobs run on the
 * Macs of macs.ts in the what-ifs of macOS jobs.
 */
export const macosLabels: readonly Label[] = [
  macosLabel,
  {
    name: "ciproxy-macos-medium",
    platform: "macos",
    vcpu: 4,
    memoryGb: 16,
    freeDiskGb: 20,
    jobs: 318,
    whenNothingFits: "wait",
  },
];

/** A new macOS label for Xcode builds, which the add dialog adds. */
export const largerMacosLabel: Label = {
  name: "ciproxy-macos-xcode",
  platform: "macos",
  vcpu: 8,
  memoryGb: 32,
  freeDiskGb: 60,
  jobs: 0,
  whenNothingFits: "wait",
};
