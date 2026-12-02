// The Slots panel of one machine: the slot bar and the slots, each with the
// job it runs or its warm runner, or why the machine shows no slots. The name
// of a job opens its job page. A long job context wraps to a second line
// rather than being cut off. A free slot whose job the disk cannot hold says
// so. On a Mac, a free slot says so too while the Mac runs its 2 VMs. A
// machine with no slots says where the jobs of its platform go: a Linux x64
// job to the other machines and to Boat, and a Linux arm64 or a macOS job,
// which Boat does not run, to a free machine of its platform.

import { TextLink } from "../../components/actions.tsx";
import { SlotStrip } from "../../components/figures.tsx";
import { paths } from "../../components/paths.ts";
import { slotSize } from "../../fixtures/hardware.ts";
import type { Machine, SlotState } from "../../fixtures/machines.ts";
import {
  boatServes,
  machineWords,
  macosVmLimit,
  platformName,
  type Platform,
} from "../../fixtures/platform.ts";
import { defaultLabelJobs } from "../../fixtures/settings.ts";
import { sizePhrase } from "../../fixtures/sizes.ts";
import {
  arm64SlotJobs,
  ax42OneSlotJobs,
  macSlotJobs,
  type SlotJob,
} from "../../fixtures/slots.ts";

/** The jobs in the busy slots of the machine page of each platform. */
const slotJobs: Readonly<Record<Platform, readonly SlotJob[]>> = {
  "linux-x64": ax42OneSlotJobs,
  "linux-arm64": arm64SlotJobs,
  macos: macSlotJobs,
};

/** What a free slot says: free, or why it takes no job now. */
function freeText(index: number, usable: number, atLimit: boolean): string {
  if (atLimit) return "Free, the Mac runs its 2 VMs";
  return index < usable ? "Free" : "Free, no disk for a job";
}

function MachineSlots({
  slots,
  jobs,
  usable = slots.length,
  vmLimit,
}: {
  slots: readonly SlotState[];
  /** The jobs of the busy slots, in their order. */
  jobs: readonly SlotJob[];
  /** The slots whose jobs of the default label the disk can hold. */
  usable?: number;
  /** The most VMs that the machine runs at a time: 2 on a Mac. */
  vmLimit?: number;
}) {
  const vms = slots.filter((slot) => slot !== "free").length;
  const atLimit = vmLimit !== undefined && vms >= vmLimit;
  let busyIndex = 0;
  return (
    <ul className="slot-list">
      {slots.map((slot, i) => {
        const job = slot === "busy" ? jobs[busyIndex++] : undefined;
        return (
          <li key={i} className="slot-list-row">
            <span className={`slot slot-${slot}`} aria-hidden="true" />
            <span className="caption slot-number">Slot {i + 1}</span>
            {job ? (
              <span className="slot-job">
                <TextLink to={paths.job}>{job.name}</TextLink>
                <span className="caption">{job.context}</span>
              </span>
            ) : (
              <span className="slot-job muted">
                {slot === "warm"
                  ? "Warm runner, ready"
                  : freeText(i, usable, atLimit)}
              </span>
            )}
            <span className="duration">{job?.time ?? ""}</span>
          </li>
        );
      })}
    </ul>
  );
}

/** Where the jobs go while a machine of this platform has no slots. */
function noSlotsText(platform: Platform): string {
  if (boatServes(platform)) {
    return "No slots. Jobs run on your other machines and on Boat.";
  }
  const machine = machineWords[platform].a;
  return `No slots. Jobs of ${platformName[platform]} labels wait until ${machine} has a free slot.`;
}

/** The slots, their size, and on a Mac the limit of its VMs. */
export function SlotsCaption({ machine }: { machine: Machine }) {
  const count = machine.slots.length;
  const slots = `${count} ${count === 1 ? "slot" : "slots"}`;
  const mac = machine.hardware.platform === "macos";
  return (
    <p className="caption">
      {slots} of {sizePhrase(slotSize)}
      {mac ? `, and at most ${macosVmLimit} VMs at once` : ""}. A larger VM size
      takes several slots.
    </p>
  );
}

/** The slot bar and what each slot runs, or why the machine shows none. */
export function SlotsBody({ machine }: { machine: Machine }) {
  if (machine.status === "offline") {
    return (
      <p className="small muted">Slots show again when the machine is back.</p>
    );
  }
  if (machine.status === "preparing") {
    return (
      <p className="small muted">Slots take jobs when the machine is ready.</p>
    );
  }
  const { platform } = machine.hardware;
  if (machine.slots.length === 0) {
    return <p className="small muted">{noSlotsText(platform)}</p>;
  }
  return (
    <>
      <SlotStrip slots={machine.slots} />
      <MachineSlots
        slots={machine.slots}
        usable={defaultLabelJobs(machine.hardware).atOnce}
        jobs={slotJobs[platform]}
        vmLimit={platform === "macos" ? macosVmLimit : undefined}
      />
    </>
  );
}
