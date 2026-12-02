//! The public switch and placement on Settings, saved only after GitHub accepts them.

use std::sync::atomic::Ordering;

use axum::http::StatusCode;
use ciproxy_store_interface::dashboard::records::Role;
use ciproxy_store_interface::github::Repository;
use ciproxy_store_interface::organizations::{
    PublicPlacement, PublicRepositories, RepositoryAccess,
};
use ciproxy_store_interface::scale_sets::RunnerPool;
use serde_json::{Value, json as body};

use super::fixture::Fixture;
use super::fixture_io::json;

fn repository(id: i64, private: bool) -> Repository {
    Repository {
        id,
        full_name: format!("customer/{id}"),
        private,
        default_branch: "main".to_owned(),
    }
}

fn saved(fixture: &Fixture) -> (RepositoryAccess, PublicRepositories) {
    let organization = fixture
        .database
        .store
        .organization(fixture.workspace, fixture.organization.id)
        .unwrap()
        .unwrap();
    (organization.repositories, organization.public_repositories)
}

fn allowed(list: &Value) -> Vec<(String, bool)> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["id"].as_str().unwrap().to_owned(),
                row["allowed"].as_bool().unwrap(),
            )
        })
        .collect()
}

#[tokio::test]
async fn the_public_choice_is_saved_only_after_github_accepts_the_public_group() {
    let fixture = Fixture::new();
    let admin = fixture.login(7, Some(Role::Admin)).await;
    fixture
        .database
        .store
        .replace_repositories(
            fixture.workspace,
            fixture.organization.id,
            &[repository(301, true), repository(302, false)],
        )
        .unwrap();
    let organizations = fixture.path("/organizations");
    let repositories = fixture.path(&format!(
        "/organizations/{}/repositories",
        fixture.organization.id
    ));
    let list = json(
        fixture
            .request(Some(&admin), "GET", &organizations, None)
            .await,
    )
    .await;
    assert_eq!(
        list[0]["public_repositories"],
        body!({"allowed": false, "placement": "boat"})
    );
    assert_eq!(list[0]["repositories"]["public"], "1");
    assert_eq!(list[0]["repositories"]["allowed_public"], "0");
    let put = |access: Value, allowed: bool, placement: &str| {
        let request = body!({
            "access": access,
            "public_repositories": {"allowed": allowed, "placement": placement},
        });
        fixture.request(Some(&admin), "PUT", &repositories, Some(request))
    };

    let selected = body!({"mode": "selected", "ids": ["301", "302"]});
    assert_eq!(
        put(selected.clone(), false, "boat").await.status(),
        StatusCode::OK
    );
    assert_eq!(
        saved(&fixture),
        (
            RepositoryAccess::Selected(vec![301, 302]),
            PublicRepositories::default()
        )
    );
    let list = json(
        fixture
            .request(Some(&admin), "GET", &repositories, None)
            .await,
    )
    .await;
    assert_eq!(
        allowed(&list),
        vec![("301".to_owned(), true), ("302".to_owned(), false)]
    );

    fixture
        .remote
        .refuse_public_group
        .store(true, Ordering::SeqCst);
    assert_eq!(
        put(selected.clone(), true, "machines").await.status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(
        saved(&fixture),
        (
            RepositoryAccess::Selected(vec![301, 302]),
            PublicRepositories::default()
        )
    );
    let sets = fixture
        .database
        .store
        .scale_sets(fixture.workspace, fixture.organization.id)
        .unwrap();
    assert!(sets.iter().all(|set| set.pool == RunnerPool::Private));
    assert!(!sets.is_empty());

    fixture
        .remote
        .refuse_public_group
        .store(false, Ordering::SeqCst);
    assert_eq!(
        put(selected, true, "machines").await.status(),
        StatusCode::OK
    );
    let public = PublicRepositories {
        allowed: true,
        placement: PublicPlacement::Machines,
    };
    assert_eq!(
        saved(&fixture),
        (RepositoryAccess::Selected(vec![301, 302]), public)
    );
    let list = json(
        fixture
            .request(Some(&admin), "GET", &repositories, None)
            .await,
    )
    .await;
    assert_eq!(
        allowed(&list),
        vec![("301".to_owned(), true), ("302".to_owned(), true)]
    );
    let list = json(
        fixture
            .request(Some(&admin), "GET", &organizations, None)
            .await,
    )
    .await;
    assert_eq!(
        list[0]["public_repositories"],
        body!({"allowed": true, "placement": "machines"})
    );
    assert_eq!(list[0]["repositories"]["allowed_public"], "1");
    assert_eq!(list[0]["access"]["mode"], "selected");
    assert_eq!(
        put(body!({"mode": "selected", "ids": ["x"]}), true, "boat")
            .await
            .status(),
        StatusCode::BAD_REQUEST
    );
}
