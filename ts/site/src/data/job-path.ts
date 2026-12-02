// The text of the picture on the docs page How ciproxy works, as the docs
// mockup gives it: the parts of ciproxy and the path of one job, from the
// queue in GitHub to the end of its VM, and the path to an overflow provider.
// The numbers are the steps of "A job on your machines" on the same page.

/** The part that a box shows. It also names the place of the box. */
export type JobPathPart =
  "github" | "ciproxy" | "runner" | "machine" | "provider";

export type JobPathBox = {
  part: JobPathPart;
  /** The step number in "A job on your machines", for boxes on that path. */
  step?: number;
  title: string;
  text: string;
};

export type JobPath = {
  /** The path of a job on your machines, in the order of its steps. */
  steps: readonly JobPathBox[];
  /** The path from ciproxy to an overflow provider account. */
  provider: JobPathBox;
  providerWhen: string;
  caption: string;
};

export const jobPath: JobPath = {
  steps: [
    {
      part: "github",
      step: 1,
      title: "GitHub",
      text: "Queues a job of a ciproxy label.",
    },
    {
      part: "ciproxy",
      step: 2,
      title: "ciproxy",
      text: "Keeps a warm runner ready, or starts a runner where a machine has room.",
    },
    {
      part: "runner",
      step: 3,
      title: "The runner",
      text: "Runs the job in a fresh VM that no other job used.",
    },
    {
      part: "machine",
      step: 4,
      title: "Your machine",
      text: "The agent ends the VM when the job ends.",
    },
  ],
  provider: {
    part: "provider",
    title: "Your overflow provider",
    text: "Runs the job in its own sandbox.",
  },
  providerWhen: "When the label order sends a Linux job to a provider",
  caption: "A job on ciproxy, from the queue in GitHub to the end of its VM.",
};
