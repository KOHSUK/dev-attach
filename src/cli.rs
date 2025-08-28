use clap::Parser;

#[derive(Parser)]
#[command(name = "dev-attach")]
#[command(about = "Attach to dev containers with IDE support")]
#[command(version)]
pub struct Cli {
    /// IDE to use (auto-detect if not specified)
    #[arg(short, long)]
    pub ide: Option<String>,

    /// Direct file path to open (workspace file, etc.)
    #[arg(short, long)]
    pub file: Option<String>,

    /// Show verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Dry run - show commands without executing
    #[arg(long)]
    pub dry_run: bool,

    /// Show config file location
    #[arg(long)]
    pub config: bool,

    /// Show Docker connection debug information
    #[arg(long)]
    pub docker_debug: bool,

    /// Test container listing without interactive UI
    #[arg(long)]
    pub test_containers: bool,

    /// Test full workflow with first available container
    #[arg(long)]
    pub test_workflow: bool,

    /// Test container attachment without launching IDE
    #[arg(long)]
    pub test_attach: bool,
}
