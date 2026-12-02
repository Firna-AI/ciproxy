// The notices of the machine page: a drain, a lost contact, a machine that
// cannot start VMs, a machine without room for a slot, a machine whose disk
// holds fewer jobs than its slots, a Mac with room for 1 job only, and a
// machine that gets its first job image. A machine without room for a slot
// names what leaves no room, its threads or its memory, and the least of it
// that a machine needs, so that a Raspberry Pi with 8 GB learns that memory
// is the cause.
// Each names what happens to the jobs, and the fix when one exists; only an
// Admin gets the install command of a fix.
// After Clear cache, or a change that the machine gets when it connects
// again, a notice says so, because the page shows the effect later.

import { LinkAction } from "../../components/actions.tsx";
import { Notice } from "../../components/feedback.tsx";
import {
  DiskLimitNotice,
  ImageNotice,
  NoVirtualizationNotice,
} from "../../components/install-command.tsx";
import { paths } from "../../components/paths.ts";
import { unbroken } from "../../fixtures/format.ts";
import {
  linuxMinimum,
  slotLimitOf,
  slotSize,
} from "../../fixtures/hardware.ts";
import { offlineFor, type Machine } from "../../fixtures/machines.ts";
import { machineWords, macosVmLimit } from "../../fixtures/platform.ts";
import { sizePhrase } from "../../fixtures/sizes.ts";

/** The states of the machine page that lead with a notice. */
export type NoticeState =
  | "draining"
  | "offline"
  | "no-slots"
  | "disk-limit"
  | "clear-requested"
  | "saved-offline"
  | "no-room"
  | "preparing"
  | "mac-one-slot"
  | "mac-no-virtualization";

/** A Mac whose threads or memory leave room for fewer than 2 slots. */
function MacSlotNotice({ machine }: { machine: Machine }) {
  const slots = machine.slots.length;
  const unit = slots === 1 ? "job" : "jobs";
  const memory = slotLimitOf(machine.hardware) === "memory";
  return (
    <Notice
      tone="info"
      title={`${machine.name} runs ${slots} ${unit} at a time`}
    >
      Its {memory ? "memory leaves" : "cores leave"} room for {slots}{" "}
      {slots === 1 ? "slot" : "slots"} after the host reserve. A Mac with more{" "}
      {memory ? "memory" : "cores"} runs up to {macosVmLimit} jobs at a time.
    </Notice>
  );
}

/**
 * A machine whose threads or memory leave no room for one slot after the host
 * reserve. The fix names the least memory or cores of a machine.
 */
function NoRoomNotice({ machine }: { machine: Machine }) {
  const { hardware } = machine;
  const memory = slotLimitOf(hardware) === "memory";
  const another = machineWords[hardware.platform].a;
  const cause = memory
    ? `its ${unbroken(`${hardware.memoryGb} GB`)} of memory leaves`
    : `its ${unbroken(`${hardware.threads} threads`)} leave`;
  const need = memory
    ? `${unbroken(`${linuxMinimum.memoryGb} GB`)} of memory`
    : unbroken(`${linuxMinimum.cores} cores`);
  return (
    <Notice tone="danger" title={`${machine.name} has no slots`}>
      After the host reserve, {cause} no room for a slot of{" "}
      {sizePhrase(slotSize)}. Use {another} with {need} or more.
    </Notice>
  );
}

function DrainingNotice({ machine }: { machine: Machine }) {
  const finishing = machine.slots.filter((slot) => slot === "busy").length;
  return (
    <Notice tone="warning" title="Draining">
      {finishing} jobs are finishing. The machine takes no new jobs, and it
      keeps no warm runners.
    </Notice>
  );
}

export function MachineNotice({
  state,
  machine,
  admin,
}: {
  state: NoticeState;
  machine: Machine;
  admin: boolean;
}) {
  const fix = admin ? (
    <LinkAction to={paths.addMachine} size="sm">
      Show install command
    </LinkAction>
  ) : undefined;
  switch (state) {
    case "draining":
      return <DrainingNotice machine={machine} />;
    case "saved-offline":
      return (
        <>
          <Notice tone="info" title="Saved">
            {machine.name} gets the change when it connects again.
          </Notice>
          <DrainingNotice machine={machine} />
        </>
      );
    case "clear-requested":
      return (
        <Notice tone="info" title={`${machine.name} is clearing its cache`} />
      );
    case "no-room":
      return <NoRoomNotice machine={machine} />;
    case "offline":
      return (
        <Notice tone="danger" title={`${machine.name} is offline`}>
          ciproxy lost contact with it {offlineFor} ago. Check that the machine
          is on and can reach ciproxy.dev.
        </Notice>
      );
    case "no-slots":
      return <NoVirtualizationNotice name={machine.name} actions={fix} />;
    case "mac-no-virtualization":
      return <NoVirtualizationNotice name={machine.name} mac actions={fix} />;
    case "mac-one-slot":
      return <MacSlotNotice machine={machine} />;
    case "disk-limit":
      return (
        <DiskLimitNotice name={machine.name} hardware={machine.hardware} />
      );
    case "preparing":
      return (
        <ImageNotice name={machine.name}>
          Jobs start on it when it is ready. Until then, jobs run on your other
          machines and on Boat.
        </ImageNotice>
      );
  }
}
