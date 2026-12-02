//! Requester identity, atomic defaults, private access, and installation replay.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use ciproxy_store_interface::github_lifecycle::{GithubLifecycleTarget, LifecycleEvent};
use ciproxy_store_interface::labels::Label;
use ciproxy_store_interface::organizations::{Organization, RepositoryAccess};
use ciproxy_store_interface::scale_sets::ScaleSet;
use unimock::{MockFn, Unimock, matching};

use crate::app::webhook::{AccountKind, InstallationAction};
use crate::app::{
    AppId, AppService, GitHubApp, InstallAuthorityMock, InstallationDecision, InstallationOutcome,
    LifecycleOutputMock,
};
use crate::persistence::installation::InstallationStoreMock;
use crate::persistence::lifecycle::LifecycleStoreMock;
use crate::rest::GitHubRestMock;
use crate::scale_sets::{ScaleSetApi, ScaleSetApiMock, ScaleSetFactoryMock};

use crate::runtime::RuntimeMock;

use super::coordination::{coordination, delivery};

use super::support::{app, event, id, labels, organization, repositories};

#[tokio::test]
async fn requester_creates_named_workspace_with_atomic_defaults_and_private_group() {
    let ids = AtomicU64::new(0);
    let created = Arc::new(Mutex::new(Vec::new()));
    let observed = created.clone();
    let api: Arc<dyn ScaleSetApi> = Arc::new(Unimock::new((
        ScaleSetApiMock::ensure
            .some_call(matching!("ciproxy", 47, None, _))
            .returns(Ok(53)),
        ScaleSetApiMock::ensure
            .some_call(matching!("ciproxy-medium", 47, None, _))
            .returns(Ok(59)),
        ScaleSetApiMock::ensure
            .some_call(matching!("ciproxy-large", 47, None, _))
            .returns(Ok(61)),
        ScaleSetApiMock::ensure
            .some_call(matching!("ciproxy-arm64", 47, None, _))
            .returns(Ok(63)),
        ScaleSetApiMock::ensure
            .some_call(matching!("ciproxy-arm64-medium", 47, None, _))
            .returns(Ok(65)),
        ScaleSetApiMock::ensure
            .some_call(matching!("ciproxy-macos", 47, None, _))
            .returns(Ok(67)),
        ScaleSetApiMock::ensure
            .some_call(matching!("ciproxy-macos-medium", 47, None, _))
            .returns(Ok(71)),
    )));
    let _keep_api = api.clone();
    let mock = Unimock::new((
        (
            coordination(false),
            RuntimeMock::uuid
                .each_call(matching!())
                .answers_arc(Arc::new(move |_| {
                    id(u128::from(ids.fetch_add(1, Ordering::SeqCst)))
                })),
        ),
        InstallationStoreMock::associate
            .some_call(matching!(_))
            .answers(&|_, signed| Ok(signed.associate(None, false).unwrap())),
        InstallAuthorityMock::installation_decision
            .some_call(matching!((claim) if claim.requester_id == 41 && claim.github_id == 17 && claim.installation_id == 19))
            .returns(Ok(InstallationDecision::Direct)),
        InstallationStoreMock::by_github_id
            .each_call(matching!(17))
            .answers(&|_, _| Ok(vec![])),
        LifecycleStoreMock::register
            .some_call(matching!(_))
            .answers_arc(Arc::new(move |_, registration| {
                assert_eq!(registration.workspace.unwrap().name, "customer");
                assert_eq!(registration.defaults, labels());
                assert_eq!(registration.organization, installed());
                assert_eq!(registration.initial_admin, 41);
                let GithubLifecycleTarget::Active(prepared) = registration.target else {
                    panic!("active preparation");
                };
                assert_eq!(prepared.repositories, repositories());
                for set in prepared.scale_sets {
                    observed.lock().unwrap().push((
                        set.organization_id,
                        set.label_id,
                        set.github_id,
                        set.runner_group_id,
                    ));
                }
                Ok(registration.organization)
            })),
        InstallationStoreMock::pending_admin
            .some_call(matching!(_))
            .returns(Ok(Some(41))),
        InstallAuthorityMock::ensure_initial_admin
            .some_call(matching!(_, 41))
            .returns(Ok(())),
        InstallationStoreMock::confirm_admin
            .some_call(matching!(_))
            .returns(Ok(())),
        GitHubRestMock::repositories
            .some_call(matching!(19))
            .returns(Ok(repositories())),
        GitHubRestMock::restrict_runner_group
            .some_call(matching!(_, _, _, _, _))
            .answers(&|_, installation, login, name, ids, _| {
                assert_eq!(installation, 19);
                assert_eq!(login, "customer");
                assert_eq!(name, "ciproxy-2718-17");
                assert_eq!(ids, [23]);
                Ok(47)
            }),
        InstallationStoreMock::scale_sets
            .some_call(matching!(_))
            .returns(Ok(vec![])),
        InstallationStoreMock::runner_group
            .some_call(matching!(17))
            .returns(Ok(None)),
        ScaleSetFactoryMock::for_organization
            .some_call(matching!(_))
            .returns(Ok(api)),
        LifecycleOutputMock::changed
            .some_call(matching!(_))
            .returns(Ok(())),
        delivery(LifecycleEvent::Active(installed())),
    ));
    let service = AppService {
        app_id: AppId::new("2718".to_owned()),
        ..app(mock)
    };
    assert_eq!(
        service
            .installation(event(InstallationAction::Created))
            .await
            .unwrap(),
        InstallationOutcome::Organization(installed())
    );
    let mut created = created.lock().unwrap().clone();
    created.sort_by_key(|entry| entry.1);
    assert_eq!(
        created,
        vec![
            (id(9), id(2), 53, 47),
            (id(9), id(3), 59, 47),
            (id(9), id(4), 61, 47),
            (id(9), id(5), 63, 47),
            (id(9), id(6), 65, 47),
            (id(9), id(7), 67, 47),
            (id(9), id(8), 71, 47)
        ]
    );
}

/// The new organization takes its ID after the seven default labels.
fn installed() -> Organization {
    Organization {
        id: id(9),
        ..organization()
    }
}

#[tokio::test]
async fn admin_intent_uses_shared_workspace_and_replay_keeps_label_edits() {
    let mut existing = organization();
    existing.repositories = RepositoryAccess::Selected(vec![23, 29, 101]);
    let registrations = existing.clone();
    let mut edited = labels().remove(0);
    edited.size.vcpus = 6;
    let api: Arc<dyn ScaleSetApi> = Arc::new(Unimock::new(
        ScaleSetApiMock::ensure
            .some_call(matching!("ciproxy", 47, Some(53), _))
            .returns(Ok(53)),
    ));
    let service = app(Unimock::new((
        coordination(false),
        InstallationStoreMock::associate
            .some_call(matching!(_))
            .answers(&|_, signed| {
                let mut claim = signed.associate(None, true).unwrap();
                claim.user_verified = true;
                claim.workspace_id = Some(id(1));
                Ok(claim)
            }),
        InstallAuthorityMock::installation_decision
            .some_call(matching!((claim) if claim.requester_id == 41 && claim.github_id == 17 && claim.installation_id == 19))
            .returns(Ok(InstallationDecision::Target {
                workspace_id: id(1),
                admin_approved: true,
                billing_hold: false,
            })),
        InstallationStoreMock::by_github_id
            .each_call(matching!(17))
            .answers_arc(Arc::new(move |_, _| Ok(vec![registrations.clone()]))),
        LifecycleStoreMock::register
            .some_call(matching!(_))
            .answers(&|_, registration| {
                assert_eq!(registration.workspace, None);
                assert_eq!(registration.defaults, Vec::<Label>::new());
                assert_eq!(
                    registration.organization.repositories,
                    RepositoryAccess::Selected(vec![23, 29, 101])
                );
                Ok(registration.organization)
            }),
        InstallationStoreMock::pending_admin
            .some_call(matching!(_))
            .returns(Ok(None)),
        GitHubRestMock::repositories
            .some_call(matching!(19))
            .returns(Ok(repositories())),
        GitHubRestMock::restrict_runner_group
            .some_call(matching!(_, _, _, _, _))
            .answers(&|_, installation, login, _, ids, _| {
                assert_eq!(installation, 19);
                assert_eq!(login, "customer");
                assert_eq!(ids, [23]);
                Ok(47)
            }),
        InstallationStoreMock::scale_sets
            .some_call(matching!(_))
            .returns(Ok(vec![ScaleSet {
                id: id(6),
                organization_id: id(5),
                label_id: id(2),
                github_id: 53,
                runner_group_id: 47,
            }])),
        ScaleSetFactoryMock::for_organization
            .some_call(matching!(_))
            .returns(Ok(api)),
        RuntimeMock::uuid.some_call(matching!()).returns(id(99)),
        InstallationStoreMock::activation
            .some_call(matching!(_))
            .returns(Ok(Default::default())),
        InstallationStoreMock::labels
            .some_call(matching!(_))
            .returns(Ok(vec![edited])),
        delivery(LifecycleEvent::Active(existing.clone())),
        LifecycleOutputMock::changed
            .some_call(matching!(_))
            .returns(Ok(())),
    )));
    assert_eq!(
        service
            .installation(event(InstallationAction::Created))
            .await
            .unwrap(),
        InstallationOutcome::Organization(existing)
    );
}

#[tokio::test]
async fn personal_installation_returns_organizations_only_without_creating_resources() {
    let service = app(Unimock::new(()));
    let mut personal = event(InstallationAction::Created);
    personal.installation.account.kind = AccountKind::User;
    assert_eq!(
        service.installation(personal).await.unwrap(),
        InstallationOutcome::OrganizationsOnly {
            installation_id: 19,
            remove_url: "https://github.com/settings/installations/19".to_owned(),
        }
    );
}
