import { defineScreen } from "@mokly/mokly";

import { related, relatedMvp } from "../../../../../components/related-docs.ts";
import { stateSchema } from "../../../../../components/state-schema.ts";
import { orgAddress } from "../../../../../fixtures/org.ts";
import {
  RepositoriesScreen,
  repositoriesStates,
} from "../../../../../screens/settings/repositories.tsx";

const publicRationale =
  "security.md, Public repositories: a separate switch, off by default, beside the risk text, so the risk needs an explicit choice. Each organization chooses the public placement, with Boat only as the default, so no own machine is open to public repositories by default. A public macOS job needs Your machines and Boat, because Boat has no macOS sandboxes. The fork rule refuses each job whose code comes from a fork.";

export const repositories = defineScreen({
  title: "Repository access of an organization",
  description:
    "Which repositories of mokly-ai may use ciproxy runners. The Organizations tab opens it for each organization of the workspace. All 14 private repositories of mokly-ai can; GitHub decides which repositories ciproxy sees. The switch Also allow public repositories is off, with its risk text, so the 2 public repositories keep their current runners.",
  relatedDocs: relatedMvp("security"),
  address: orgAddress("settings/organizations/mokly-ai"),
  propSchema: stateSchema(repositoriesStates),
  props: { state: "all" },
  render: (props, context) => (
    <RepositoriesScreen viewport={context.viewport} state={props.state} />
  ),
  variants: [
    {
      slug: "selected",
      title: "Selected repositories",
      description: "Only the checked repositories may use ciproxy runners.",
      props: { state: "selected" },
    },
    {
      slug: "public",
      title: "Public repositories allowed, on Boat only",
      description:
        "A what-if: an Admin turns on Also allow public repositories. The first choice becomes All repositories, 14 private and 2 public, and the placement shows with its default, Boat only.",
      rationale: publicRationale,
      relatedDocs: related("security", "jobRouting", "labels"),
      props: { state: "public" },
    },
    {
      slug: "public-selected",
      title: "Selected public repositories on your machines",
      description:
        "The same what-if with Selected repositories: the list shows the public repositories after the private ones, each with a Public tag, and mokly-examples is checked. The placement is Your machines and Boat, so public jobs use the same runners as private ones.",
      rationale: publicRationale,
      relatedDocs: related("security", "jobRouting", "labels"),
      props: { state: "public-selected" },
    },
  ],
});
