import type { components } from "../../api/index.ts";
import { fields } from "./harness-state.ts";

type Schemas = components["schemas"];

export function labelInput(value: unknown): Schemas["LabelInput"] | undefined {
  if (!fields(value)) return undefined;
  const {
    name,
    vcpus,
    memory_gb,
    disk_gb,
    allow_machines,
    allow_boat,
    when_nothing_fits,
    platform,
  } = value;
  if (
    platform !== undefined &&
    platform !== "linux_x64" &&
    platform !== "macos_arm64"
  )
    return undefined;
  if (
    typeof name !== "string" ||
    typeof vcpus !== "number" ||
    typeof memory_gb !== "number" ||
    typeof disk_gb !== "number" ||
    ![vcpus, memory_gb, disk_gb].every(
      (number) => Number.isInteger(number) && number >= 1,
    ) ||
    typeof allow_machines !== "boolean" ||
    typeof allow_boat !== "boolean" ||
    (when_nothing_fits !== "wait" && when_nothing_fits !== "largest_boat")
  )
    return undefined;
  return {
    ...(platform === undefined ? {} : { platform }),
    name,
    vcpus,
    memory_gb,
    disk_gb,
    allow_machines,
    allow_boat,
    when_nothing_fits,
  };
}

function selectionInput(
  value: unknown,
): Schemas["RepositorySelection"] | undefined {
  if (!fields(value)) return undefined;
  if (value.mode === "all_private") return { mode: "all_private" };
  if (
    value.mode === "selected" &&
    Array.isArray(value.ids) &&
    value.ids.every((id: unknown) => typeof id === "string")
  )
    return { mode: "selected", ids: value.ids };
  return undefined;
}

export function repositoryInput(
  value: unknown,
): Schemas["RepositoryPolicy"] | undefined {
  if (!fields(value)) return undefined;
  const access = selectionInput(value.access);
  const choice = value.public_repositories;
  if (access === undefined || !fields(choice)) return undefined;
  if (typeof choice.allowed !== "boolean") return undefined;
  if (choice.placement !== "boat" && choice.placement !== "machines")
    return undefined;
  return {
    access,
    public_repositories: {
      allowed: choice.allowed,
      placement: choice.placement,
    },
  };
}

export function roleInput(value: unknown): Schemas["RoleChange"] | undefined {
  if (!fields(value)) return undefined;
  if (
    value.role === "admin" ||
    value.role === "billing" ||
    value.role === "viewer"
  )
    return { role: value.role };
  return undefined;
}
