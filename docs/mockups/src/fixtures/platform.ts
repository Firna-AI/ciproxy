// The platform of an own machine and of a label: Linux on an x64 computer,
// Linux on an arm64 computer, such as a Raspberry Pi 5, or macOS on an Apple
// Silicon Mac. A label keeps its platform, as it keeps its name, and its jobs
// run only on machines of that platform. Boat starts x64 VMs only, so it runs
// the jobs of Linux x64 labels only: the jobs of a Linux arm64 or a macOS
// label wait for a free machine of their platform. A cloud Mac bills 24 hours
// at least, so macOS jobs could not use a per-minute backend either. Apple
// allows at most 2 macOS VMs at a time on one Mac, so a Mac runs at most 2 job
// VMs at a time, whatever its slots.

/** The platforms, in the order of the platform choice and the label list. */
export const platforms = ["linux-x64", "linux-arm64", "macos"] as const;

export type Platform = (typeof platforms)[number];

/** The platform as the product names it. */
export const platformName: Readonly<Record<Platform, string>> = {
  "linux-x64": "Linux x64",
  "linux-arm64": "Linux arm64",
  macos: "macOS",
};

/** The platforms whose jobs Boat runs. */
const boatPlatforms: Readonly<Record<Platform, boolean>> = {
  "linux-x64": true,
  "linux-arm64": false,
  macos: false,
};

/** Boat runs the jobs of the labels of this platform. */
export function boatServes(platform: Platform): boolean {
  return boatPlatforms[platform];
}

/** The machines of a platform in a sentence: "a Mac", "arm64 machines". */
export type MachineWords = { a: string; one: string; many: string };

export const machineWords: Readonly<Record<Platform, MachineWords>> = {
  "linux-x64": { a: "a machine", one: "machine", many: "machines" },
  "linux-arm64": {
    a: "an arm64 machine",
    one: "arm64 machine",
    many: "arm64 machines",
  },
  macos: { a: "a Mac", one: "Mac", many: "Macs" },
};

/** The most macOS VMs that Apple allows at a time on one Mac. */
export const macosVmLimit = 2;

/**
 * The oldest macOS that a Mac runs: the macOS of the job image, because a
 * macOS VM cannot run a newer macOS than its host.
 */
export const minimumMacos = "macOS 26.7.3";
