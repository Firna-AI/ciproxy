//! Platform rules at the label, settings, and machine HTTP boundaries.

use axum::http::StatusCode;
use ciproxy_protocol::platform::Platform;
use ciproxy_store_interface::dashboard::records::Role;
use ciproxy_store_interface::labels::WhenNothingFits;
use serde_json::{Value, json};

use super::capacity_fixture;
use super::fixture::{Browser, Fixture};
use super::fixture_io::json;
use super::machine_tests::{register, register_with_report, report};

fn label(name: &str, platform: &str) -> Value {
    json!({
        "name": name, "platform": platform, "vcpus": 2, "memory_gb": 8,
        "disk_gb": 20, "allow_machines": true, "allow_boat": false,
        "when_nothing_fits": "wait"
    })
}

#[tokio::test]
async fn labels_outside_boat_platforms_refuse_boat_and_keep_their_platform() {
    let mut fixture = Fixture::new();
    fixture.state.capacity = capacity_fixture::standard();
    let admin = fixture.login(7, Some(Role::Admin)).await;
    let _machine = register(&fixture, &admin).await;
    for (name, platform) in [("mac-build", "macos_arm64"), ("arm-build", "linux_arm64")] {
        assert_own_only_label(&fixture, &admin, name, platform).await;
    }

    let machines = json(
        fixture
            .request(Some(&admin), "GET", &fixture.path("/machines"), None)
            .await,
    )
    .await;
    assert_eq!(machines[0]["platform"], "linux_x64");
    assert_eq!(machines[0]["virtualization"], "available");
    assert_eq!(machines[0]["vm_limit"], Value::Null);
}

async fn assert_own_only_label(fixture: &Fixture, admin: &Browser, name: &str, platform: &str) {
    let labels = fixture.path("/labels");
    for (field, value) in [
        ("allow_boat", json!(true)),
        ("when_nothing_fits", json!("largest_boat")),
    ] {
        let mut refused = label(name, platform);
        refused[field] = value;
        let response = fixture
            .request(Some(admin), "POST", &labels, Some(refused))
            .await;
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "{platform}: {field}"
        );
    }

    let response = fixture
        .request(Some(admin), "POST", &labels, Some(label(name, platform)))
        .await;
    assert_eq!(response.status(), StatusCode::OK, "{platform}");
    let saved = json(response).await;
    assert_eq!(saved["label"]["platform"], platform);
    assert_eq!(saved["label"]["allow_machines"], true);
    assert_eq!(saved["label"]["allow_boat"], false);
    assert_eq!(saved["label"]["when_nothing_fits"], "wait");
    assert_eq!(saved["fit"]["eligible_machines"], 0, "the Linux machine");
    assert_eq!(saved["fit"]["boat"]["state"], "disabled");

    let path = fixture.path(&format!("/labels/{}", saved["id"].as_str().unwrap()));
    assert_eq!(
        fixture
            .request(Some(admin), "PUT", &path, Some(label(name, "linux_x64")))
            .await
            .status(),
        StatusCode::CONFLICT
    );

    let store = &fixture.database.store;
    let mut stale = store
        .labels(fixture.workspace)
        .unwrap()
        .into_iter()
        .find(|label| label.name == name)
        .unwrap();
    stale.allow_boat = true;
    stale.when_nothing_fits = WhenNothingFits::LargestBoat;
    store.update_label(fixture.workspace, &stale).unwrap();
    let current = json(fixture.request(Some(admin), "GET", &labels, None).await).await;
    let current = current
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == saved["id"])
        .unwrap();
    assert_eq!(
        current["fit"]["boat"]["state"], "disabled",
        "{platform}: stored switch"
    );
    assert_eq!(current["fit"]["placement"], "waits");
}

#[tokio::test]
async fn settings_reports_which_platforms_boat_serves() {
    let fixture = Fixture::new();
    let admin = fixture.login(7, Some(Role::Admin)).await;
    let settings = json(
        fixture
            .request(Some(&admin), "GET", &fixture.path("/settings"), None)
            .await,
    )
    .await;
    assert_eq!(settings["boat_platforms"], json!(["linux_x64"]));
}

#[tokio::test]
async fn an_arm64_machine_uses_only_its_platforms_default_label_size() {
    let mut fixture = Fixture::new();
    fixture.state.capacity = capacity_fixture::standard();
    let admin = fixture.login(7, Some(Role::Admin)).await;
    let mut arm = report();
    arm.hardware.platform = Platform::LinuxArm64;
    let (id, _handshake) = register_with_report(&fixture, &admin, arm).await;
    let machine = fixture.path(&format!("/machines/{id}"));
    let labels = fixture.path("/labels");
    let wrong = fixture
        .request(
            Some(&admin),
            "POST",
            &labels,
            Some(label("ciproxy-arm64", "linux_x64")),
        )
        .await;
    assert_eq!(wrong.status(), StatusCode::OK);
    let wrong = json(wrong).await;
    let view = json(fixture.request(Some(&admin), "GET", &machine, None).await).await;
    assert_eq!(view["platform"], "linux_arm64");
    assert_eq!(view["default_jobs_by_slots"], Value::Null);

    let wrong_path = fixture.path(&format!("/labels/{}", wrong["id"].as_str().unwrap()));
    assert_eq!(
        fixture
            .request(Some(&admin), "DELETE", &wrong_path, None)
            .await
            .status(),
        StatusCode::OK
    );
    let mut arm = label("ciproxy-arm64", "linux_arm64");
    arm["vcpus"] = json!(4);
    assert_eq!(
        fixture
            .request(Some(&admin), "POST", &labels, Some(arm))
            .await
            .status(),
        StatusCode::OK
    );
    let view = json(fixture.request(Some(&admin), "GET", &machine, None).await).await;
    assert_eq!(view["default_jobs_by_slots"], "3");
}
