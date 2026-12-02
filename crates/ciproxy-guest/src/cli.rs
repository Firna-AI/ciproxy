//! Composition of the Linux or macOS guest from explicit runtime configuration.

use std::path::PathBuf;

use async_trait::async_trait;
use ciproxy_protocol::identifiers::ImageId;
use clap::{Parser, Subcommand};

use crate::boat::BoatChannel;
use crate::boundary::{Channel, Power};
use crate::error::Result;
use crate::guest_setup::{GuestSetup, LinuxGuestSetup, MacGuestSetup};
use crate::platform::{Account, Platform};
use crate::power::{BoatPower, SystemShutdownCommand, VmPower};
use crate::process::StockRunner;
use crate::service::{Guest, Supervisor};
use crate::vsock::VsockChannel;

/// Options for one fresh guest. Registrations never use command-line flags.
#[derive(Parser)]
#[command(about = "Run one ephemeral GitHub Actions runner")]
pub struct Cli {
    /// Identifier recorded in the image's release manifest.
    #[arg(long)]
    image_id: String,
    /// Script that loads the image environment and executes the stock runner.
    #[arg(long, default_value = "/usr/local/libexec/ciproxy-runner")]
    runner_entry: PathBuf,
    /// Local account that runs the stock runner.
    #[arg(long, default_value = "runner")]
    runner_account: String,
    /// Configuration transport and shutdown mode.
    #[command(subcommand)]
    mode: Mode,
}

#[derive(Subcommand)]
enum Mode {
    /// Receive newline-delimited protocol JSON from the host over vsock.
    Vsock {
        /// Guest port of the own-machine agent's vsock connection.
        #[arg(long)]
        port: u32,
    },
    /// Consume one private launch file and POST the runner exit over HTTPS.
    ///
    /// A file with a job-start URL comes from the public pool. The runner
    /// then uses the source hook, and the guest asks that URL for the
    /// decision on the job.
    Boat {
        /// Root-owned mode 0600 file in a private runtime directory.
        #[arg(long)]
        registration_file: PathBuf,
    },
}

/// The guest application boundary, used only by the binary.
#[async_trait]
pub trait Application: Send + Sync {
    /// Construct the transport and supervise this fresh guest.
    async fn run(&self, cli: Cli) -> Result<()>;
}

/// Guest application for the platform of this build.
pub struct GuestApplication;

#[async_trait]
impl Application for GuestApplication {
    async fn run(&self, cli: Cli) -> Result<()> {
        let platform = Platform::current();
        // Own machines and public-pool Boat sandboxes use the source hook.
        let (channel, power, handoff): (Box<dyn Channel>, Box<dyn Power>, bool) = match cli.mode {
            Mode::Vsock { port } => (
                Box::new(VsockChannel::accept(port).await?),
                Box::new(VmPower {
                    platform,
                    command: Box::new(SystemShutdownCommand),
                }),
                true,
            ),
            Mode::Boat { registration_file } => {
                let channel = BoatChannel::from_file(&registration_file)?;
                let handoff = channel.job_hook();
                (Box::new(channel), Box::new(BoatPower), handoff)
            }
        };
        let account = Account::lookup(&cli.runner_account)?;
        let setup: Box<dyn GuestSetup> = match platform {
            Platform::Linux => Box::new(LinuxGuestSetup),
            Platform::MacOs => Box::new(MacGuestSetup),
        };
        let mut guest: Box<dyn Guest> = Box::new(Supervisor {
            image_id: ImageId(cli.image_id),
            channel,
            runner: Box::new(StockRunner::new(
                platform,
                account,
                cli.runner_entry,
                handoff,
                setup,
            )),
            power,
        });
        guest.run().await
    }
}
