//! The repositories of each managed group follow the switch and the access.

use ciproxy_store_interface::github::Repository;
use ciproxy_store_interface::organizations::{
    Organization, PublicPlacement, PublicRepositories, RepositoryAccess,
};
use ciproxy_store_interface::scale_sets::RunnerPool;

use crate::app::AppId;
use crate::app::pools::{active_pools, group_name, pool_repositories};

use super::support::organization;

fn repository(id: i64, private: bool) -> Repository {
    Repository {
        id,
        full_name: format!("customer/repository-{id}"),
        private,
        default_branch: "main".to_owned(),
    }
}

fn mixed() -> Vec<Repository> {
    vec![
        repository(23, true),
        repository(24, true),
        repository(29, false),
        repository(30, false),
    ]
}

fn with(access: RepositoryAccess, allowed: bool) -> Organization {
    let mut organization = organization();
    organization.repositories = access;
    organization.public_repositories = PublicRepositories {
        allowed,
        placement: PublicPlacement::Boat,
    };
    organization
}

#[test]
fn the_switch_off_keeps_one_private_group_with_private_repositories_only() {
    let organization = with(RepositoryAccess::AllPrivate, false);
    assert_eq!(active_pools(&organization), vec![RunnerPool::Private]);
    assert_eq!(
        pool_repositories(&organization, &mixed(), RunnerPool::Private),
        vec![23, 24]
    );
    assert_eq!(
        pool_repositories(&organization, &mixed(), RunnerPool::Public),
        Vec::<i64>::new()
    );
}

#[test]
fn the_switch_on_with_all_repositories_splits_them_by_visibility() {
    let organization = with(RepositoryAccess::AllPrivate, true);
    assert_eq!(
        active_pools(&organization),
        vec![RunnerPool::Private, RunnerPool::Public]
    );
    assert_eq!(
        pool_repositories(&organization, &mixed(), RunnerPool::Private),
        vec![23, 24]
    );
    assert_eq!(
        pool_repositories(&organization, &mixed(), RunnerPool::Public),
        vec![29, 30]
    );
}

#[test]
fn selected_ids_split_by_visibility_and_ignore_public_ids_while_the_switch_is_off() {
    let selected = RepositoryAccess::Selected(vec![24, 30, 99]);
    let on = with(selected.clone(), true);
    assert_eq!(
        pool_repositories(&on, &mixed(), RunnerPool::Private),
        vec![24]
    );
    assert_eq!(
        pool_repositories(&on, &mixed(), RunnerPool::Public),
        vec![30]
    );
    let off = with(selected, false);
    assert_eq!(
        pool_repositories(&off, &mixed(), RunnerPool::Private),
        vec![24]
    );
    assert_eq!(
        pool_repositories(&off, &mixed(), RunnerPool::Public),
        Vec::<i64>::new()
    );
}

#[test]
fn a_repository_that_turned_public_leaves_the_private_group_at_the_next_sync() {
    let organization = with(RepositoryAccess::AllPrivate, false);
    let before = vec![repository(23, true), repository(29, true)];
    assert_eq!(
        pool_repositories(&organization, &before, RunnerPool::Private),
        vec![23, 29]
    );
    let after = vec![repository(23, true), repository(29, false)];
    assert_eq!(
        pool_repositories(&organization, &after, RunnerPool::Private),
        vec![23]
    );
}

#[test]
fn each_pool_has_its_own_stable_group_name() {
    let app_id = AppId::new("3571".to_owned());
    assert_eq!(
        group_name(&app_id, 17, RunnerPool::Private),
        "ciproxy-3571-17"
    );
    assert_eq!(
        group_name(&app_id, 17, RunnerPool::Public),
        "ciproxy-3571-17-public"
    );
}
