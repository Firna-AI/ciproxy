//! Real HTTP proves that the lookup by name finds only this environment's group.

use std::sync::atomic::Ordering;

use ciproxy_github::rest::GitHubRest;
use ciproxy_store_interface::scale_sets::RunnerPool;
use reqwest::Method;
use serde_json::Value;

use super::fake_http::Server;
use super::recovery_http_tests::rest_client;

fn group_writes(requests: &[(Method, String, Value)]) -> Vec<(&Method, &str, Option<&str>)> {
    requests
        .iter()
        .filter_map(|(method, path, body)| {
            let route = path.strip_prefix("/api/v3/orgs/customer/actions/runner-groups")?;
            (*method != Method::GET).then_some((method, route, body["name"].as_str()))
        })
        .collect()
}

#[tokio::test]
async fn group_lookup_without_saved_id_leaves_other_environment_untouched() {
    for other in ["ciproxy-17", "ciproxy-9001-17"] {
        let server = Server::start(None).await;
        let resource = &server.state.resource;
        resource.group_exists.store(true, Ordering::SeqCst);
        *resource.group_name.lock().unwrap() = other.to_owned();
        let group = rest_client(&server)
            .restrict_runner_group(
                19,
                "customer",
                "ciproxy-3571-17",
                RunnerPool::Private,
                &[23],
                None,
            )
            .await
            .unwrap();
        let requests = server.state.requests.lock().unwrap();
        assert_eq!(
            (group, group_writes(&requests)),
            (
                97,
                vec![
                    (&Method::POST, "", Some("ciproxy-3571-17")),
                    (&Method::PUT, "/97/repositories", None),
                ],
            ),
            "the group of another environment is named {other}"
        );
    }

    let server = Server::start(None).await;
    let resource = &server.state.resource;
    resource.group_exists.store(true, Ordering::SeqCst);
    *resource.group_name.lock().unwrap() = "ciproxy-3571-17".to_owned();
    *resource.selected_repository_ids.lock().unwrap() = vec![23];
    resource
        .additional_groups
        .lock()
        .unwrap()
        .push((83, "ciproxy-9001-17".to_owned()));
    let group = rest_client(&server)
        .restrict_runner_group(
            19,
            "customer",
            "ciproxy-3571-17",
            RunnerPool::Private,
            &[29],
            None,
        )
        .await
        .unwrap();
    let requests = server.state.requests.lock().unwrap();
    assert_eq!(
        (
            group,
            resource.group_creates.load(Ordering::SeqCst),
            group_writes(&requests),
            resource.selected_repository_ids.lock().unwrap().as_slice(),
        ),
        (
            47,
            0,
            vec![
                (&Method::PATCH, "/47", Some("ciproxy-3571-17")),
                (&Method::PUT, "/47/repositories", None),
            ],
            &[29][..],
        )
    );
}
