import assert from "node:assert/strict";
import test from "node:test";

import type { RepositoryView } from "../src/api/settings-schema.ts";
import {
  accessDraft,
  accessTexts,
  changed,
  policyOf,
  selectionOf,
  shownRepositories,
  toggled,
} from "../src/view/settings-repositories.ts";
import { linked } from "./settings-support.ts";

const repositories: RepositoryView[] = [
  { id: "7001", full_name: "mokly-ai/mokly", private: true, allowed: true },
  { id: "7002", full_name: "mokly-ai/infra", private: true, allowed: false },
  { id: "7003", full_name: "mokly-ai/site", private: false, allowed: false },
  { id: "7004", full_name: "mokly-ai/tools", private: true, allowed: true },
];

const off = { allowed: false, placement: "boat" } as const;
const onBoat = { allowed: true, placement: "boat" } as const;

test("a switch from all to selected starts with every private repository", () => {
  const organization = linked(1, "mokly-ai", {
    access: { mode: "all_private" },
  });
  const draft = accessDraft(organization, repositories);
  assert.equal(changed(organization, draft, repositories), false);
  const selected = { ...draft, mode: "selected" as const };
  assert.deepEqual(selectionOf(organization, selected, repositories), {
    mode: "selected",
    ids: ["7001", "7002", "7004"],
  });
  assert.equal(changed(organization, selected, repositories), true);
});

test("with the switch on, all starts with the public repositories too", () => {
  const organization = linked(1, "mokly-ai", {
    access: { mode: "all_private" },
    public_repositories: onBoat,
  });
  const draft = accessDraft(organization, repositories);
  assert.equal(draft.publicAllowed, true);
  assert.deepEqual(
    selectionOf(organization, { ...draft, mode: "selected" }, repositories),
    { mode: "selected", ids: ["7001", "7002", "7003", "7004"] },
  );
});

test("the selected repositories save in list order, and the switch off keeps public picks", () => {
  const organization = linked(1, "mokly-ai", {
    access: { mode: "selected", ids: ["7004", "7003", "7001"] },
  });
  const draft = accessDraft(organization, repositories);
  assert.equal(changed(organization, draft, repositories), false);
  // The form does not show the public repository, so a hidden pick changes
  // nothing.
  const hidden = toggled(draft, "7003");
  assert.equal(changed(organization, hidden, repositories), false);
  const next = toggled(hidden, "7004");
  assert.deepEqual(selectionOf(organization, next, repositories), {
    mode: "selected",
    ids: ["7001", "7003"],
  });
  assert.equal(changed(organization, next, repositories), true);
  assert.deepEqual(
    selectionOf(organization, { ...next, mode: "all_private" }, repositories),
    { mode: "all_private" },
  );
});

test("the list shows the public repositories after the private ones while the switch is on", () => {
  const organization = linked(1, "mokly-ai", {
    access: { mode: "selected", ids: ["7001"] },
  });
  const draft = accessDraft(organization, repositories);
  const ids = (list: RepositoryView[]) => list.map((repo) => repo.id);
  assert.deepEqual(ids(shownRepositories(draft, repositories)), [
    "7001",
    "7002",
    "7004",
  ]);
  const on = { ...draft, publicAllowed: true };
  assert.deepEqual(ids(shownRepositories(on, repositories)), [
    "7001",
    "7002",
    "7004",
    "7003",
  ]);
  const picked = toggled(on, "7003");
  assert.deepEqual(policyOf(organization, picked, repositories), {
    access: { mode: "selected", ids: ["7001", "7003"] },
    public_repositories: onBoat,
  });
});

test("the switch and the placement change the policy, and a hidden placement does not", () => {
  const organization = linked(1, "mokly-ai", {
    access: { mode: "all_private" },
    public_repositories: off,
  });
  const draft = accessDraft(organization, repositories);
  const on = { ...draft, publicAllowed: true };
  assert.equal(changed(organization, on, repositories), true);
  const machines = { ...on, placement: "machines" as const };
  assert.deepEqual(policyOf(organization, machines, repositories), {
    access: { mode: "all_private" },
    public_repositories: { allowed: true, placement: "machines" },
  });
  const offAgain = { ...machines, publicAllowed: false };
  assert.equal(changed(organization, offAgain, repositories), false);
  assert.deepEqual(
    policyOf(organization, offAgain, repositories).public_repositories,
    off,
  );
  const saved = linked(1, "mokly-ai", {
    access: { mode: "all_private" },
    public_repositories: onBoat,
  });
  const moved = {
    ...accessDraft(saved, repositories),
    placement: "machines" as const,
  };
  assert.equal(changed(saved, moved, repositories), true);
});

test("the access texts count the private repositories and name the public ones", () => {
  const organization = linked(1, "mokly-ai", {
    access: { mode: "selected", ids: ["7001"] },
  });
  const draft = accessDraft(organization, repositories);
  assert.deepEqual(accessTexts("mokly-ai", draft, repositories), {
    allTitle: "All private repositories",
    allBody: "3 repositories, and new ones as you add them",
    selectedBody: "1 of 3 repositories",
    publicNote: "The public repository of mokly-ai keeps its current runners.",
  });
  const privates = repositories.filter((repo) => repo.private);
  assert.equal(
    accessTexts("mokly-ai", accessDraft(organization, privates), privates)
      .publicNote,
    null,
  );
});

test("with the switch on, the access texts count every repository", () => {
  const organization = linked(1, "mokly-ai", {
    access: { mode: "selected", ids: ["7001", "7003"] },
    public_repositories: onBoat,
  });
  const draft = accessDraft(organization, repositories);
  assert.deepEqual(accessTexts("mokly-ai", draft, repositories), {
    allTitle: "All repositories",
    allBody: "3 private and 1 public repository, and new ones as you add them",
    selectedBody: "2 of 4 repositories",
    publicNote: null,
  });
  const two = [
    ...repositories,
    { id: "7005", full_name: "mokly-ai/docs", private: false, allowed: false },
  ];
  const texts = accessTexts(
    "mokly-ai",
    { ...draft, publicAllowed: false },
    two,
  );
  assert.equal(
    texts.publicNote,
    "The 2 public repositories of mokly-ai keep their current runners.",
  );
});
