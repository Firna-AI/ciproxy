// The hardware of the own machines of mokly-ai, and the rule of design call
// 34 as the plan defines it. A slot is 2 vCPU and 8 GB. The host reserve
// keeps a quarter of the threads and the memory. The disk first keeps the
// image budget for the VM images, as the answer to item 73 says, and the
// host reserve keeps a quarter of the rest. A size fits a machine when the
// machine has enough free slots and enough free disk for it: each running
// job holds its VM disk, the image with the free disk of its size, as the
// answer to item 77 says, and the machine cache uses the rest. An arm64
// machine and a Mac use the same rule, and a Mac runs at most 2 job VMs at a
// time, because Apple allows at most 2 macOS VMs at a time on one Mac.

import { dotJoin, unbroken } from "./format.ts";
import { macosVmLimit, type Platform } from "./platform.ts";
import type { Size } from "./sizes.ts";
import { gigabyte, jobsInDisk } from "./vm-disk.ts";

/** One slot of a machine: the vCPU and memory of the smallest job VM. */
export const slotSize = { vcpu: 2, memoryGb: 8 } as const;

/** Jobs get three quarters of a machine; the host reserve keeps the rest. */
const jobShare = 3 / 4;

/** The disk for two VM images and one download, apart from the job disk. */
export const imageBudgetGb = 140;

/**
 * What a Linux machine needs at least, on x64 and on arm64. The disk holds
 * the image budget and the VM disk of one job of the default label. On
 * arm64, it is a placeholder until the image build measures the arm64 image.
 */
export const linuxMinimum = { cores: 4, memoryGb: 16, diskGb: 250 } as const;

/** What the agent reports about a machine, and the cost that mokly-ai set. */
export type Hardware = {
  /** Linux on x64 or arm64, or macOS on Apple Silicon. */
  platform: Platform;
  cpu: string;
  threads: number;
  memoryGb: number;
  /** The disks, as the machine page names them. */
  disk: string;
  /** The space of the disks, in GB. */
  diskGb: number;
  /** The monthly cost that the savings report uses. */
  monthlyCost: number;
};

/** The slots of a machine, by the rule of Slots in job-routing.md. */
export function machineSlots(hardware: Hardware): number {
  return Math.min(
    Math.floor((hardware.threads * jobShare) / slotSize.vcpu),
    Math.floor((hardware.memoryGb * jobShare) / slotSize.memoryGb),
  );
}

/** The disk that running jobs can hold, after the images and host reserve. */
export function jobDiskBytes(hardware: Hardware): number {
  const afterImages = Math.max(0, hardware.diskGb - imageBudgetGb) * gigabyte;
  return Math.floor(afterImages * jobShare);
}

/** The slots that a job VM of this size takes on a machine. */
export function slotsFor(size: Pick<Size, "vcpu" | "memoryGb">): number {
  return Math.max(
    Math.ceil(size.vcpu / slotSize.vcpu),
    Math.ceil(size.memoryGb / slotSize.memoryGb),
  );
}

/** The most job VMs that a machine runs at a time, whatever its slots. */
export function vmLimit(hardware: Hardware): number {
  return hardware.platform === "macos" ? macosVmLimit : Infinity;
}

/**
 * How many jobs of a size fit on a machine at a time: by slots and disk,
 * and at most 2 on a Mac.
 */
export function jobsAtOnce(
  hardware: Hardware,
  slots: number,
  size: Size,
): number {
  const disk = { ...size, platform: hardware.platform };
  return Math.min(
    Math.floor(slots / slotsFor(size)),
    jobsInDisk(jobDiskBytes(hardware), disk),
    vmLimit(hardware),
  );
}

/** What leaves a machine fewer slots: its threads, or its memory. */
export function slotLimitOf(hardware: Hardware): "threads" | "memory" {
  const byThreads = Math.floor((hardware.threads * jobShare) / slotSize.vcpu);
  const byMemory = Math.floor(
    (hardware.memoryGb * jobShare) / slotSize.memoryGb,
  );
  return byMemory <= byThreads ? "memory" : "threads";
}

/**
 * A Hetzner AX42, the same for each of the three machines of mokly-ai. The
 * monthly cost is what mokly-ai entered for its machines, which it bought at
 * auction.
 */
export const ax42: Hardware = {
  platform: "linux-x64",
  cpu: "AMD Ryzen 7 PRO 8700GE",
  threads: 16,
  memoryGb: 64,
  disk: unbroken("2 × 512 GB NVMe"),
  diskGb: 1024,
  monthlyCost: 53.4,
};

/** office-mini-1, a mini PC in the office of mokly-ai, with one small disk. */
export const miniPc: Hardware = {
  platform: "linux-x64",
  cpu: "AMD Ryzen 9 7940HS",
  threads: 16,
  memoryGb: 64,
  disk: unbroken("512 GB NVMe"),
  diskGb: 512,
  monthlyCost: 25,
};

/**
 * office-pc-1, an older office PC below the machine minimum. Its 8 GB of
 * memory leave no room for one slot after the host reserve, so it connects
 * with no slots. The monthly cost is the power that mokly-ai entered.
 */
export const oldPc: Hardware = {
  platform: "linux-x64",
  cpu: "Intel Core i5-6500T",
  threads: 4,
  memoryGb: 8,
  disk: unbroken("256 GB SSD"),
  diskGb: 256,
  monthlyCost: 12,
};

/**
 * "16 threads · 64 GB", the line under a machine name. A Linux machine, x64
 * or arm64, names the hardware threads that the slot rule counts. Apple
 * Silicon runs one thread on each core, so a Mac names its cores.
 */
export function hardwareSize(hardware: Hardware): string {
  const unit = hardware.platform === "macos" ? "cores" : "threads";
  return dotJoin(
    unbroken(`${hardware.threads} ${unit}`),
    unbroken(`${hardware.memoryGb} GB`),
  );
}
