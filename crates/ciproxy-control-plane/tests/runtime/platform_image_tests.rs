//! Each machine gets the image release of its own platform, and only that one.

use super::clock::clock;
use super::settled::Settled;
use super::support::Fixture;
use ciproxy_control_plane::image_signing::{CdnSigning, PlatformSigning};
use ciproxy_control_plane::macos_release::MacosImageSettings;
use ciproxy_control_plane::runtime::{ImageOffer, MachineRuntime};
use ciproxy_gateway::gateway::MachineGatewayMock;
use ciproxy_gateway::types::Delivery;
use ciproxy_github::assignments::AssignmentService;
use ciproxy_github::persistence::StoreAdapter;
use ciproxy_protocol::agent::ControlMessage;
use ciproxy_protocol::identifiers::ImageId;
use ciproxy_protocol::images::ImageDownload;
use ciproxy_protocol::platform::Platform;
use ciproxy_protocol::secret::Secret;
use ciproxy_store_interface::runners::RunnerState;
use std::sync::{Arc, Mutex};
use unimock::{MockFn, Unimock, matching};
use uuid::Uuid;

fn release(platform: Platform, name: &str) -> ImageDownload {
    ImageDownload {
        image_id: ImageId(name.to_owned()),
        platform,
        download_url: Secret::new(format!("https://images.example/{name}.tar")),
        sha256: "a".repeat(64),
        size_bytes: 100,
        root_disk_bytes: 60_263_759_872,
    }
}

/// Run one tick with a machine of each platform, and return each image fetch.
async fn fetches(images: Vec<ImageOffer>) -> ([Uuid; 3], Vec<(Uuid, ImageId, String)>) {
    let mut fixture = Fixture::new();
    fixture
        .store
        .update_runner(
            fixture.workspace,
            fixture.organization,
            fixture.intent.runner.id,
            RunnerState::Stopped,
            Some(47),
        )
        .unwrap();
    let [arm64, mac] = [Platform::LinuxArm64, Platform::MacosArm64].map(|platform| {
        let id = fixture.add_machine_on(platform);
        let mut machine = fixture
            .store
            .machines(fixture.workspace)
            .unwrap()
            .into_iter()
            .find(|machine| machine.id == id)
            .unwrap();
        machine.draining = true;
        machine.warm_runners = 0;
        fixture
            .store
            .update_machine(fixture.workspace, &machine)
            .unwrap();
        id
    });
    let machines = [fixture.machine, arm64, mac];
    let sent = Arc::new(Mutex::new(Vec::new()));
    let observed = sent.clone();
    let gateway = Arc::new(Unimock::new(
        MachineGatewayMock::send
            .each_call(matching!(_, _, _))
            .answers_arc(Arc::new(move |_, _, machine, message| {
                if let ControlMessage::FetchImage { image, .. } = message {
                    let url = image.download_url.expose_secret().to_owned();
                    observed
                        .lock()
                        .unwrap()
                        .push((machine, image.image_id, url));
                }
                Ok(Delivery::Connected)
            })),
    ));
    let clock = clock(true);
    let runtime = MachineRuntime::new(
        fixture.store.clone(),
        gateway,
        Arc::new(Unimock::new(())),
        Arc::new(AssignmentService {
            store: Arc::new(StoreAdapter::new(fixture.store.clone(), clock.clone())),
        }),
        clock,
        images,
        Arc::new(Unimock::new(())),
    );
    runtime.settled_tick().await.unwrap();
    let mut fetched = sent.lock().unwrap().clone();
    fetched.sort_by_key(|(machine, _, _)| machines.iter().position(|id| id == machine));
    (machines, fetched)
}

/// The released image of each machine, with no signature.
fn unsigned(images: Vec<ImageDownload>) -> Vec<ImageOffer> {
    images.into_iter().map(ImageOffer::unsigned).collect()
}

fn ids(fetched: Vec<(Uuid, ImageId, String)>) -> Vec<(Uuid, ImageId)> {
    fetched
        .into_iter()
        .map(|(machine, id, _)| (machine, id))
        .collect()
}

#[tokio::test]
async fn each_machine_gets_the_release_of_its_platform() {
    let ([x64, arm64, mac], fetched) = fetches(unsigned(releases().to_vec())).await;
    assert_eq!(
        ids(fetched),
        vec![
            (x64, ImageId("linux-release".to_owned())),
            (arm64, ImageId("arm64-release".to_owned())),
            (mac, ImageId("macos-release".to_owned())),
        ]
    );
}

#[tokio::test]
async fn machines_get_no_image_while_their_platform_has_no_release() {
    for (platform, name, index) in [
        (Platform::LinuxX64, "linux-release", 0),
        (Platform::LinuxArm64, "arm64-release", 1),
    ] {
        let (machines, fetched) = fetches(unsigned(vec![release(platform, name)])).await;
        assert_eq!(
            ids(fetched),
            vec![(machines[index], ImageId(name.to_owned()))],
            "{platform:?}"
        );
    }
}

fn cdn() -> Arc<CdnSigning> {
    Arc::new(CdnSigning::new("test-key".to_owned(), "AAECAwQFBgcICQoLDA0ODw==").unwrap())
}

fn releases() -> [ImageDownload; 3] {
    [
        release(Platform::LinuxX64, "linux-release"),
        release(Platform::LinuxArm64, "arm64-release"),
        release(Platform::MacosArm64, "macos-release"),
    ]
}

#[tokio::test]
async fn each_fetch_image_url_carries_the_signature_of_its_own_release() {
    let macos = MacosImageSettings {
        url_prefix: Some("https://account.r2.example/ciproxy-macos-images".to_owned()),
        manifest_path: Some("releases/macos-release/manifest.json".to_owned()),
        key: Some(Secret::new(
            r#"{"access_key_id": "fixture-key-id", "secret_access_key": "fixture-secret"}"#,
        )),
    };
    let signing = PlatformSigning {
        linux: cdn(),
        macos: macos.download_signing(),
    };
    let (machines, fetched) = fetches(signing.offers(&releases())).await;
    assert_eq!(
        fetched
            .iter()
            .map(|(machine, _, _)| *machine)
            .collect::<Vec<_>>(),
        machines
    );
    for ((_, _, actual), expected) in fetched.iter().zip([
        "https://images.example/linux-release.tar",
        "https://images.example/arm64-release.tar",
    ]) {
        let (url, signature) = actual.split_once("&Signature=").unwrap();
        assert_eq!(
            url,
            format!("{expected}?Expires=1793887200&KeyName=test-key")
        );
        assert_eq!(signature.len(), 28);
    }
    let (unsigned, signature) = fetched[2].2.split_once("&X-Amz-Signature=").unwrap();
    assert_eq!(
        unsigned,
        "https://images.example/macos-release.tar?X-Amz-Algorithm=AWS4-HMAC-SHA256\
         &X-Amz-Credential=fixture-key-id%2F20261105%2Fauto%2Fs3%2Faws4_request\
         &X-Amz-Date=20261105T120000Z&X-Amz-Expires=7200&X-Amz-SignedHeaders=host"
    );
    assert_eq!(signature.len(), 64);
}

#[tokio::test]
async fn a_macos_release_without_its_r2_signer_is_never_sent_unsigned() {
    let signing = PlatformSigning {
        linux: cdn(),
        macos: None,
    };
    let ([x64, arm64, _], fetched) = fetches(signing.offers(&releases())).await;
    assert_eq!(
        ids(fetched),
        vec![
            (x64, ImageId("linux-release".to_owned())),
            (arm64, ImageId("arm64-release".to_owned())),
        ]
    );
}
