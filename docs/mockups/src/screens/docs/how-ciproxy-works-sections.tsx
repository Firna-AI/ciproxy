// The last sections of the docs page How ciproxy works (how-ciproxy-works.tsx):
// slots and disk, overflow providers, the cache, and the job image. A link
// to a docs page that has no mockup yet shows as its plain title.

import { TextLink } from "../../components/actions.tsx";
import { paths } from "../../components/paths.ts";
import { slotSize } from "../../fixtures/hardware.ts";
import { overflow } from "../../fixtures/overflow.ts";
import { sizePhrase } from "../../fixtures/sizes.ts";
import { features, includes, tierOrder, tiers } from "../../fixtures/tiers.ts";
import { DocsH2 } from "./docs-parts.tsx";

/** The plans with sticky Docker disks, from the tier record. */
function stickyDiskPlans(): string {
  const names = tierOrder
    .filter((tier) => includes(tier, features.stickyDisks))
    .map((tier) => tiers[tier].name);
  const last = names.pop() ?? "";
  return names.length > 0 ? `${names.join(", ")} and ${last}` : last;
}

export function SlotsSection() {
  return (
    <>
      <DocsH2 id="slots-and-disk">Slots and disk</DocsH2>
      <p>
        A slot is {sizePhrase(slotSize)} of memory of a machine. The machine
        keeps a quarter of its threads and memory for the host, and the rest
        forms slots. A job takes as many slots as its size needs.
      </p>
      <p>
        A running job also holds the disk of its VM: the image and the free disk
        of its label. A machine first keeps disk for the images, then a quarter
        of the rest for the host. The machine cache uses the disk that the jobs
        leave.{" "}
        <TextLink to={paths.labelsReference}>Labels and VM sizes</TextLink>{" "}
        gives the numbers.
      </p>
    </>
  );
}

export function OverflowSection() {
  return (
    <>
      <DocsH2 id="where-a-job-runs">Where a job runs</DocsH2>
      <p>
        ciproxy starts a runner at the first place in the label order that can
        take the job. If no place can take it, the job stays queued in GitHub.
      </p>
      <ul className="docs-list">
        <li>
          When a Linux job reaches your machines in its label order, it can wait
          for room before it goes to the next place. The overflow wait is{" "}
          {overflow.waitSeconds} seconds by default. If none of your machines
          can run the job, it goes to the next place at once.
        </li>
        <li>
          Jobs move between providers without an extra wait. A job skips a
          provider when overflow is off, the provider is disconnected or
          unavailable, or the provider rejected its key.
        </li>
        <li>
          A job also skips a provider when its spend limit holds new starts, its
          account needs billing, a refusal blocks new starts, or no size fits.
        </li>
        <li>
          macOS jobs wait for a Mac that can take them. See{" "}
          <TextLink to={paths.labelsReference} fragment="macos-labels">
            macOS labels
          </TextLink>
          .
        </li>
      </ul>
      <p>
        If a provider refuses new sandboxes, ciproxy tries it again for jobs
        that still wait. ciproxy never reruns a job by itself.
      </p>
      <p>
        <TextLink to={paths.labelsReference} fragment="custom-labels">
          Labels and VM sizes
        </TextLink>{" "}
        explains how to set the order and the overflow wait.
      </p>
      <DocsH2 id="a-job-on-an-overflow-provider">
        A job on an overflow provider
      </DocsH2>
      <p>
        At each provider, ciproxy chooses the cheapest size in your account that
        covers the label&apos;s vCPU, memory, and complete VM disk. The disk
        holds the image, the label&apos;s free job disk, and the filesystem
        allowance. When no place fits, the label&apos;s{" "}
        <TextLink to={paths.labelsReference} fragment="custom-labels">
          When nothing fits
        </TextLink>{" "}
        setting decides what to do.
      </p>
      <p>
        Each sandbox has one runner that takes one job. The job page shows the
        provider and the size that ran the job. ciproxy deletes the sandbox when
        the job ends. ciproxy also deletes the sandbox of an idle runner when no
        waiting job needs it.
      </p>
      <p>
        Connect an overflow provider and Set a spend limit give the settings.
      </p>
    </>
  );
}

export function CacheSection() {
  return (
    <>
      <DocsH2 id="the-cache">The cache</DocsH2>
      <ul className="docs-list">
        <li>
          <span className="inline-code">actions/cache</span> and other actions
          that use the GitHub cache work without workflow edits.
        </li>
        <li>
          On your Linux machines, a job restores an entry from the machine cache
          when the machine has it, and from the GitHub cache otherwise. A save
          goes to both.
        </li>
        <li>Jobs on Macs and overflow providers use the GitHub cache.</li>
        <li>
          Only jobs on the default branch write entries that every branch can
          restore. Job isolation gives the rules.
        </li>
        <li>
          A failure of the machine cache never fails a job. The job then uses
          the GitHub cache.
        </li>
        <li>
          <strong>Clear cache</strong> on the page of a machine deletes every
          entry of its machine cache. It never deletes an entry of the GitHub
          cache.
        </li>
      </ul>
      <p>
        On {stickyDiskPlans()}, sticky Docker disks keep the Docker data of each
        repository on each Linux machine between its jobs. A macOS job VM has no
        Docker. Docker disks gives the rules.
      </p>
    </>
  );
}

export function JobImageSection() {
  return (
    <>
      <DocsH2 id="the-job-image">The job image</DocsH2>
      <p>
        Each Linux job starts with the software of the GitHub runner image for{" "}
        <span className="inline-code">ubuntu-latest</span>, on your machines and
        on overflow providers. Each macOS job starts with an image based on{" "}
        <span className="inline-code">macos-latest</span>. The macOS image
        reference lists the differences.
      </p>
      <p>
        A Linux job can run its steps in any Docker image, with the{" "}
        <span className="inline-code">container:</span> key of GitHub Actions,
        on every plan. Run steps in another image gives the full example.
      </p>
    </>
  );
}
