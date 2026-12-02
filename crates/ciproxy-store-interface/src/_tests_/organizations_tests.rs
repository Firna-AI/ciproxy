//! Saved lifecycle snapshots from before the public choice still decode.

use serde_json::json;

use crate::organizations::{
    AppState, Organization, PublicPlacement, PublicRepositories, RepositoryAccess,
};

#[test]
fn an_older_snapshot_without_the_public_choice_reads_the_default() {
    let older = json!({
        "id": "00000000-0000-0000-0000-000000000001",
        "workspace_id": "00000000-0000-0000-0000-000000000002",
        "github_id": 17,
        "login": "customer",
        "installation_id": 19,
        "app_state": "Active",
        "repositories": "AllPrivate",
        "removed_at": null,
        "delete_after": null,
    });
    let organization: Organization = serde_json::from_value(older).unwrap();
    assert_eq!(organization.app_state, AppState::Active);
    assert_eq!(organization.repositories, RepositoryAccess::AllPrivate);
    assert_eq!(
        organization.public_repositories,
        PublicRepositories {
            allowed: false,
            placement: PublicPlacement::Boat,
        }
    );
}

#[test]
fn the_public_choice_uses_snake_case_values() {
    let public = PublicRepositories {
        allowed: true,
        placement: PublicPlacement::Machines,
    };
    assert_eq!(
        serde_json::to_value(public).unwrap(),
        json!({"allowed": true, "placement": "machines"})
    );
}
