// The generated dashboard contract. Rust owns every type here; the app
// imports the generated declarations relatively, so it needs no new package
// dependency. Each alias names one generated schema and adds nothing.

import type { components } from "../../../api/index.ts";

type Schemas = components["schemas"];

export type ActivationReason = Schemas["ActivationReason"];
export type ActivationView = Schemas["ActivationView"];
export type BoatAccountView = Schemas["BoatAccountView"];
export type BoatConnection = Schemas["BoatConnection"];
export type BoatKeyCheck = Schemas["BoatKeyCheck"];
export type BoatLabelFit = Schemas["BoatLabelFit"];
export type BoatSpendView = Schemas["BoatSpendView"];
export type BoatWallet = Schemas["BoatWallet"];
export type BoatWallets = Schemas["BoatWallets"];
export type CacheView = Schemas["CacheView"];
export type DiskView = Schemas["DiskView"];
export type EligibleWorkspace = Schemas["EligibleWorkspace"];
export type InstallCommand = Schemas["InstallCommand"];
export type InstallLink = Schemas["InstallLink"];
export type InstallationState = Schemas["InstallationState"];
export type JobCacheCounts = Schemas["JobCacheCounts"];
export type JobCacheSource = Schemas["JobCacheSource"];
export type JobLabel = Schemas["JobLabel"];
export type JobLocation = Schemas["JobLocation"];
export type JobRefusal = Schemas["JobRefusal"];
export type JobStatus = Schemas["JobStatus"];
export type JobView = Schemas["JobView"];
export type JobVmSize = Schemas["JobVmSize"];
export type LabelBoatSize = Schemas["LabelBoatSize"];
export type LabelFit = Schemas["LabelFit"];
export type LabelInput = Schemas["LabelInput"];
export type LabelMachineFit = Schemas["LabelMachineFit"];
export type LabelPlacement = Schemas["LabelPlacement"];
export type LabelView = Schemas["LabelView"];
export type LinkState = Schemas["LinkState"];
export type MachineView = Schemas["MachineView"];
export type MemberProfile = Schemas["MemberProfile"];
export type NothingFits = Schemas["NothingFits"];
export type OrganizationLinkView = Schemas["OrganizationLinkView"];
export type OrganizationRepositories = Schemas["OrganizationRepositories"];
export type OrganizationTier = Schemas["OrganizationTier"];
export type OrganizationUpgrade = Schemas["OrganizationUpgrade"];
export type OrganizationView = Schemas["OrganizationView"];
export type OverflowPolicy = Schemas["OverflowPolicy"];
export type OverflowSettings = Schemas["OverflowSettings"];
export type PendingInstallation = Schemas["PendingInstallation"];
export type Problem = Schemas["Problem"];
export type ProblemCode = Schemas["ProblemCode"];
export type RemovedOrganization = Schemas["RemovedOrganization"];
export type PublicPlacement = Schemas["PublicPlacement"];
export type PublicRepositoryChoice = Schemas["PublicRepositoryChoice"];
export type RepositoryPolicy = Schemas["RepositoryPolicy"];
export type RepositorySelection = Schemas["RepositorySelection"];
export type SessionView = Schemas["SessionView"];
export type SetupJob = Schemas["SetupJob"];
export type SetupOutcome = Schemas["SetupOutcome"];
export type SetupPhase = Schemas["SetupPhase"];
export type SetupPlace = Schemas["SetupPlace"];
export type SetupView = Schemas["SetupView"];
export type SignInState = Schemas["SignInState"];
export type SlotState = Schemas["SlotState"];
export type SlotView = Schemas["SlotView"];
export type Success = Schemas["Success"];
export type WorkspaceChoice = Schemas["WorkspaceChoice"];
export type WorkspaceRole = Schemas["WorkspaceRole"];
export type WorkspaceView = Schemas["WorkspaceView"];
