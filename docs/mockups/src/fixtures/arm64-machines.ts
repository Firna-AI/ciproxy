// The what-ifs of Linux arm64 jobs on 18 November: mokly-ai builds the arm64
// images of mokly-cloud on a Raspberry Pi 5 in its office, a fourth machine
// beside the three AX42 machines: office-pi-1 with 16 GB, or in a second
// what-if office-pi-2 with 8 GB. An arm64 machine runs the jobs of Linux
// arm64 labels only, each in a fresh VM, and those jobs never run on Boat. It
// uses the slot rule of every machine: after the host reserve, the 4 threads
// and 16 GB of office-pi-1 leave room for 1 slot, and the 8 GB of office-pi-2
// leave room for none. It has a machine cache and Docker disks, as an x64
// machine has. Team includes three machines, and each arm64 machine counts
// as one machine, as an x64 machine does.

import { unbroken } from "./format.ts";
import { jobDiskBytes, machineSlots, type Hardware } from "./hardware.ts";
import {
  defaultWarmRunners,
  latestAgentVersion,
  machineScenes,
  type Machine,
  type SlotState,
} from "./machines.ts";
import { arm64Label } from "./platform-labels.ts";
import { gigabyte, vmDiskBytes } from "./vm-disk.ts";

/**
 * A Raspberry Pi 5 with 16 GB and an NVMe SSD on its M.2 HAT+. Its processor
 * has 4 Cortex-A76 cores, each with one thread. The monthly cost is the price
 * of the Pi and its SSD over three years, with its power.
 */
export const pi5: Hardware = {
  platform: "linux-arm64",
  cpu: "Arm Cortex-A76",
  threads: 4,
  memoryGb: 16,
  disk: unbroken("512 GB NVMe"),
  diskGb: 512,
  monthlyCost: 6,
};

/** A Raspberry Pi 5 with 8 GB, whose memory leaves no room for a slot. */
export const pi5EightGb: Hardware = {
  ...pi5,
  memoryGb: 8,
  disk: unbroken("256 GB NVMe"),
  diskGb: 256,
  monthlyCost: 4,
};

/**
 * The job disk that the job VMs leave to the machine cache, in whole GB. Each
 * job VM holds the VM disk of a job of ciproxy-arm64.
 */
function cacheSpaceGb(hardware: Hardware, jobVms: number): number {
  const vmDisks = jobVms * vmDiskBytes(arm64Label);
  return Math.round((jobDiskBytes(hardware) - vmDisks) / gigabyte);
}

/**
 * office-pi-1 on the busy afternoon: a job of ciproxy-arm64 runs in its one
 * slot, so its one warm runner waits for the slot.
 */
export const officePi: Machine = {
  name: "office-pi-1",
  hardware: pi5,
  status: "healthy",
  slots: Array<SlotState>(machineSlots(pi5)).fill("busy"),
  virtualization: true,
  warmTarget: 1,
  cache: { status: "measured", usedGb: 9, sizeGb: cacheSpaceGb(pi5, 1) },
  freeDiskGb: 402,
  dockerDisks: { status: "measured", repositories: 1, sizeGb: 14 },
  lastSeen: "3s ago",
  agentVersion: latestAgentVersion,
};

/**
 * office-pi-2, a Raspberry Pi 5 with 8 GB that joined on 18 November. KVM
 * works, but its memory leaves no room for one slot, so it connects with no
 * slots. It never ran a job, so its cache served no restore yet.
 */
export const officePiNoRoom: Machine = {
  name: "office-pi-2",
  hardware: pi5EightGb,
  status: "no-slots",
  slots: [],
  virtualization: true,
  warmTarget: defaultWarmRunners,
  cache: {
    status: "measured",
    usedGb: 0,
    sizeGb: cacheSpaceGb(pi5EightGb, 0),
    noRestores: true,
  },
  freeDiskGb: 184,
  dockerDisks: { status: "measured", repositories: 0, sizeGb: 0 },
  lastSeen: "3s ago",
  agentVersion: latestAgentVersion,
};

/** The machines of the busy afternoon, with office-pi-1 as the fourth. */
export const arm64Scene: readonly Machine[] = [
  ...machineScenes.steady,
  officePi,
];
