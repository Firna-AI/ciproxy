//! Default executable startup and bounded ownership of hosted background work.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use async_trait::async_trait;
use ciproxy_github::runtime::{Runtime, SystemRuntime};
use ciproxy_protocol::platform::Platform;
use ciproxy_store_interface::store::StoreFactory;
use ciproxy_store_pg::factory::PgStoreFactory;
use secrecy::ExposeSecret;
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::watch;
use tokio::time::{MissedTickBehavior, interval, timeout};

use crate::config::Config;
use crate::error::{Error, ErrorResultExt, Result};
use crate::image_release::{ImageReleases, SignedReleases, release_client};
use crate::image_signing::{CdnSigning, ImageSigning};
use crate::macos_release::read_macos_release;
use crate::startup_api::compose;
use crate::tasks::OwnedTask;

/// Executable boundary for the hosted process and its private configuration.
#[async_trait]
pub trait ControlPlane: Send + Sync {
    /// Resolve the pinned release and run the HTTP service until shutdown.
    async fn serve(&self, config: Config) -> Result<()>;
}

/// Production composition uses the existing mounted secrets and PostgreSQL store.
pub struct Production;

#[async_trait]
impl ControlPlane for Production {
    async fn serve(&self, mut config: Config) -> Result<()> {
        let mut terminate = signal(SignalKind::terminate()).internal()?;
        let starting = async {
            let http = release_client(Duration::from_secs(90)).build().internal()?;
            let clock: Arc<dyn Runtime> = Arc::new(SystemRuntime);
            let signing: Arc<dyn ImageSigning> = Arc::new(CdnSigning::new(
                config.cdn_signing_key_name.clone(),
                config.secret("cdn-signing-key")?.expose_secret(),
            )?);
            let cdn_releases = |http, manifest_path, platform| -> Box<dyn ImageReleases> {
                Box::new(SignedReleases {
                    http,
                    prefix: config.image_url_prefix.clone(),
                    manifest_path,
                    signing: signing.clone(),
                    clock: clock.clone(),
                    platform,
                })
            };
            let release =
                cdn_releases(http, config.image_manifest_path.clone(), Platform::LinuxX64)
                    .current()
                    .await?;
            config.images.push(release.download);
            config.image_disk_bytes = release.root_disk_bytes;
            // A short limit keeps optional reads inside the pod's start window.
            let optional_http = release_client(Duration::from_secs(30)).build().internal()?;
            if let Some(path) = &config.arm64_image_manifest_path {
                let releases =
                    cdn_releases(optional_http.clone(), path.clone(), Platform::LinuxArm64);
                match releases.current().await {
                    Ok(release) => config.images.push(release.download),
                    Err(error) => {
                        tracing::warn!(%error, "arm64 images are off because the release read failed")
                    }
                }
            } else {
                tracing::info!(
                    "arm64 images are off because ARM64_IMAGE_MANIFEST_PATH is unset or empty"
                );
            }
            if let Some(macos) =
                read_macos_release(&config.macos_images, optional_http, clock).await
            {
                config.images.push(macos);
            }
            let database_url = config.database_url.expose_secret().to_owned();
            let store = tokio::task::spawn_blocking(move || PgStoreFactory.connect(&database_url))
                .await
                .internal()?
                .internal()?;
            let composition = compose(&config, store).await?;
            let listener = TcpListener::bind(config.http_bind).await.internal()?;
            Ok::<_, Error>((composition, listener))
        };
        let (composition, listener) = tokio::select! {
            result = starting => result?,
            _ = terminate.recv() => return Ok(()),
            result = tokio::signal::ctrl_c() => { result.internal()?; return Ok(()); },
        };
        let (shutdown, stop) = watch::channel(false);
        let hosted = composition.hosted.clone();
        let core_stop = stop.clone();
        let mut core = OwnedTask(tokio::spawn(
            async move { hosted.supervise(core_stop).await },
        ));
        let mut http_stop = stop.clone();
        let mut http = OwnedTask(tokio::spawn(async move {
            axum::serve(listener, composition.router)
                .with_graceful_shutdown(async move {
                    let _ = http_stop.changed().await;
                })
                .await
                .internal()
        }));
        let mut billing_stop = stop.clone();
        let mut billing = OwnedTask(tokio::spawn(async move {
            let mut ticks = interval(Duration::from_secs(60));
            ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
            loop {
                tokio::select! {
                    _ = ticks.tick() => {
                        if let Err(error) = composition.cancellations.reconcile().await {
                            tracing::warn!(%error, "billing maintenance will retry");
                        }
                    },
                    _ = billing_stop.changed() => return Ok(()),
                }
            }
        }));
        let mut maintenance_stop = stop;
        let mut maintenance = OwnedTask(tokio::spawn(async move {
            let mut ticks = interval(Duration::from_secs(60));
            ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
            loop {
                tokio::select! {
                    _ = ticks.tick() => {
                        tokio::select! {
                            result = composition.maintenance.reconcile() => {
                                if let Err(error) = result {
                                    tracing::warn!(%error, "dashboard maintenance will retry");
                                }
                            },
                            _ = maintenance_stop.changed() => return Ok(()),
                        }
                    },
                    _ = maintenance_stop.changed() => return Ok(()),
                }
            }
        }));
        let result = tokio::select! {
            result = &mut core.0 => result.internal()?,
            result = &mut http.0 => result.internal()?,
            result = &mut maintenance.0 => result.internal()?,
            result = &mut billing.0 => result.internal()?,
            _ = terminate.recv() => Ok(()),
            result = tokio::signal::ctrl_c() => result.internal(),
        };
        shutdown.send_replace(true);
        composition.hosted.ready.store(false, Ordering::Release);
        let _ = timeout(Duration::from_secs(240), async {
            if !core.0.is_finished() {
                let _ = (&mut core.0).await;
            }
            if !http.0.is_finished() {
                let _ = (&mut http.0).await;
            }
            if !maintenance.0.is_finished() {
                let _ = (&mut maintenance.0).await;
            }
            if !billing.0.is_finished() {
                let _ = (&mut billing.0).await;
            }
        })
        .await;
        result
    }
}
