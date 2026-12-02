// Labels from jobs: the prefix rules, the labels that ciproxy created for
// jobs, and the names that it could not create. When a job names one label
// that starts with ciproxy and the workspace lacks it, ciproxy creates the
// label as a copy of a template label: its platform, its size, and where its
// jobs run. The rule with the longest prefix that the name starts with picks
// the template, and names match without case. Every workspace starts with the
// rules ciproxy and ciproxy-macos, which keep their prefix and stay. A rule
// keeps a template label that was deleted, and new labels get the platform
// and the size that the deleted label had. A label from a job keeps its job
// and its template as ciproxy copied it, so a later change of the rules or of
// the template changes neither. ciproxy removes a label that it created after
// 30 days without a job: from its newest job, or from its creation while no
// job ran. The labels from jobs are a what-if of 18 November, 14:32, in which
// mokly-ai uses the feature since 3 November.

import { formatDay } from "./format.ts";
import type { Repo } from "./jobs.ts";
import type { Platform } from "./platform.ts";
import {
  boatOnlyLabel,
  labelNamed,
  macosLabel,
  spaceRefusal,
  type Label,
} from "./settings.ts";
import type { Size } from "./sizes.ts";

/** New labels whose name starts with the prefix copy the template label. */
export type PrefixRule = {
  prefix: string;
  /** The label that new labels copy, or the saved values of a deleted one. */
  template: Label;
  /** The template label was deleted, and the rule keeps its saved values. */
  templateDeleted?: true;
  /** A rule that every workspace starts with: it keeps its prefix and stays. */
  starting?: true;
};

/** The starting rule of each name that no rule with a longer prefix matches. */
export const ciproxyRule: PrefixRule = {
  prefix: "ciproxy",
  template: labelNamed("ciproxy"),
  starting: true,
};

/** The starting rule that gives macOS names a macOS template. */
const macosRule: PrefixRule = {
  prefix: "ciproxy-macos",
  template: macosLabel,
  starting: true,
};

/** The rules of every new workspace. */
export const startingRules: readonly PrefixRule[] = [ciproxyRule, macosRule];

/** The rule that Cal Moore adds: names such as ciproxy-large-e2e get large. */
export const largeRule: PrefixRule = {
  prefix: "ciproxy-large",
  template: labelNamed("ciproxy-large"),
};

/** The rules of the what-if with labels from jobs. */
export const rulesWithLarge: readonly PrefixRule[] = [
  ...startingRules,
  largeRule,
];

/**
 * A what-if: mokly-ai gave its render jobs ciproxy-16vcpu and added the rule
 * ciproxy-render with it as the template, then deleted the label on 16
 * November. New labels of the rule get its saved platform and size.
 */
export const deletedTemplateRule: PrefixRule = {
  prefix: "ciproxy-render",
  template: boatOnlyLabel,
  templateDeleted: true,
};

/** The rules of the what-if of a deleted template. */
export const deletedTemplateRules: readonly PrefixRule[] = [
  ...startingRules,
  deletedTemplateRule,
];

/** The rule of a new label: the longest prefix that its name starts with. */
function ruleFor(name: string, rules: readonly PrefixRule[]): PrefixRule {
  const lower = name.toLowerCase();
  const [rule] = rules
    .filter((entry) => lower.startsWith(entry.prefix.toLowerCase()))
    .sort((a, b) => b.prefix.length - a.prefix.length);
  if (!rule) throw new Error(`No rule for ${name}`);
  return rule;
}

/** A template label as ciproxy copied it: its name, platform, and size. */
export type CopiedTemplate = Size & { name: string; platform: Platform };

/**
 * The job that ciproxy created a label for: its repository and workflow, the
 * template that ciproxy copied for it, and the times from which ciproxy
 * counts the removal of the label.
 */
export type JobOrigin = {
  repo: Repo;
  workflow: string;
  /** The template at the creation of the label, as ciproxy copied it. */
  template: CopiedTemplate;
  createdAt: Date;
  /** The time of the newest job of the label; none while no job ran. */
  lastJobAt?: Date;
};

/** A label that ciproxy created for a job, which always has its origin. */
export type LabelFromJob = Label & { origin: JobOrigin };

/** A time of November 2026 in UTC. */
function november(day: number, hour: number, minute: number): Date {
  return new Date(Date.UTC(2026, 10, day, hour, minute));
}

/** The name, the platform, and the size that ciproxy copies of a template. */
function copyOf(template: Label): CopiedTemplate {
  const { name, platform, vcpu, memoryGb, freeDiskGb } = template;
  return { name, platform, vcpu, memoryGb, freeDiskGb };
}

/**
 * A label that ciproxy created for a job, as a copy of the template of the
 * rule of its name. Its origin keeps the template as ciproxy copied it.
 */
function fromJob(
  name: string,
  jobs: number,
  job: Omit<JobOrigin, "template">,
): LabelFromJob {
  const { template } = ruleFor(name, rulesWithLarge);
  const origin = { ...job, template: copyOf(template) };
  return { ...template, name, jobs, origin };
}

/**
 * A job of E2E in mokly-ai/mokly asked for ciproxy-large-e2e at 14:05, so
 * ciproxy created it as a copy of ciproxy-large. Its newest job ran at 14:28.
 */
export const newLabel: LabelFromJob = fromJob("ciproxy-large-e2e", 4, {
  repo: "mokly",
  workflow: "E2E",
  createdAt: november(18, 14, 5),
  lastJobAt: november(18, 14, 28),
});

/**
 * The labels that ciproxy created for jobs. The newest job of ciproxy-evals
 * ran on 4 November. No job ran on ciproxy-lint yet, so its removal counts
 * from its creation on 16 November.
 */
export const automaticLabels: readonly Label[] = [
  fromJob("ciproxy-evals", 6, {
    repo: "eval-runner",
    workflow: "Evals",
    createdAt: november(3, 9, 40),
    lastJobAt: november(4, 16, 12),
  }),
  newLabel,
  fromJob("ciproxy-lint", 0, {
    repo: "mokly-cloud",
    workflow: "CI",
    createdAt: november(16, 11, 20),
  }),
];

/** The days without a job after which ciproxy removes a label from a job. */
export const removalDays = 30;

const dayMs = 86_400_000;

/** The day on which ciproxy removes a label from a job, unless a job uses it. */
export function removalDay(origin: JobOrigin): string {
  const from = origin.lastJobAt ?? origin.createdAt;
  return formatDay(new Date(from.getTime() + removalDays * dayMs));
}

/**
 * Why ciproxy did not create a label that jobs asked for: Create labels from
 * jobs is off, GitHub refused the name, or the jobs name more than one label.
 */
export type MissingReason = "switch-off" | "refused" | "more-labels";

/** A name that jobs asked for, and that ciproxy did not create. */
export type MissingLabel = {
  name: string;
  repo: Repo;
  workflow: string;
  /** The jobs that asked for the name. */
  jobs: number;
  /** The newest job that asked for it. */
  lastJobAt: Date;
  /** The refusal of GitHub, which ciproxy keeps with a refused name. */
  refusal?: string;
};

/**
 * The names that jobs asked for on 18 November, before 14:32. GitHub refused
 * the name with a space as it refuses one in the add dialog.
 */
export const missingLabels = {
  "switch-off": {
    name: "ciproxy-docs",
    repo: "mokly",
    workflow: "Docs",
    jobs: 2,
    lastJobAt: november(18, 14, 20),
  },
  refused: {
    name: "ciproxy large",
    repo: "mokly",
    workflow: "Bench",
    jobs: 3,
    lastJobAt: november(18, 14, 24),
    refusal: spaceRefusal,
  },
  "more-labels": {
    name: "ciproxy-release",
    repo: "mokly-cloud",
    workflow: "Release",
    jobs: 2,
    lastJobAt: november(18, 14, 11),
  },
} satisfies Readonly<Record<MissingReason, MissingLabel>>;
