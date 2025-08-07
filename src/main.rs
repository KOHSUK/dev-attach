mod cli;
mod config;
mod container;
mod error;
mod git;
mod ide;
mod ui;

use clap::Parser;
use cli::Cli;
use config::Config;
use container::ContainerManager;
use error::{DevAttachError, Result};
use git::GitManager;
use ide::IdeManager;
use ui::InteractiveUI;

#[tokio::main]
async fn main() -> Result<()> {
    let args = Cli::parse();

    if args.config {
        let config_path = Config::get_config_path();
        println!("Configuration file location: {}", config_path.display());
        return Ok(());
    }

    if args.docker_debug {
        ContainerManager::show_docker_debug_info();
        return Ok(());
    }

    if args.test_containers {
        println!("Testing Docker connection and container listing...");
        let container_manager = ContainerManager::new()?;
        let containers = container_manager.list_running_containers().await?;
        println!("Found {} running containers:", containers.len());
        for (i, container) in containers.iter().enumerate() {
            println!("  {}. {} ({})", i + 1, container.name, container.image);
        }
        return Ok(());
    }

    if args.test_workflow {
        println!("Testing full workflow...");
        let config = Config::load()?;
        let container_manager = ContainerManager::new()?;
        let git_manager = GitManager::new();
        let ide_manager = IdeManager::new(config.clone());

        println!("1. Loading containers...");
        let containers = container_manager.list_running_containers().await?;
        if containers.is_empty() {
            println!("   No containers found!");
            return Ok(());
        }
        let selected_container = &containers[0]; // Use first container for testing
        println!(
            "   Selected: {} ({})",
            selected_container.name, selected_container.id
        );

        println!("2. Looking for workspace folders...");
        let folders = git_manager
            .find_folders_in_container(&selected_container.id, None)
            .await?;
        let workspace_path = if folders.is_empty() {
            println!("   No workspace folders found, using default path");
            git_manager
                .get_default_workspace_path(&selected_container.id)
                .await?
        } else {
            println!("   Found {} folders, using first one", folders.len());
            let selected_path = &folders[0].path;
            git_manager
                .validate_workspace_path(&selected_container.id, selected_path)
                .await?
        };
        println!("   Workspace path: {}", workspace_path);

        println!("3. Detecting available IDEs...");
        let available_ides = ide_manager.detect_available_ides().await;
        println!("   Found {} IDEs:", available_ides.len());
        for ide in &available_ides {
            println!("     - {}", ide.display_name());
        }

        if !available_ides.is_empty() {
            let selected_ide = &available_ides[0];
            println!("4. Generating IDE command...");
            let command = ide_manager.generate_attach_command(
                selected_ide,
                &selected_container.id,
                &workspace_path,
            )?;
            println!("   Command: {}", command);
            println!("✅ Workflow test completed successfully!");
        } else {
            println!("❌ No IDEs available");
        }

        return Ok(());
    }

    if args.test_attach {
        println!("Testing container attachment...");
        let config = Config::load()?;
        let container_manager = ContainerManager::new()?;
        let git_manager = GitManager::new();
        let ide_manager = IdeManager::new(config.clone());

        println!("1. Loading containers...");
        let containers = container_manager.list_running_containers().await?;
        if containers.is_empty() {
            println!("   No containers found!");
            return Ok(());
        }
        let selected_container = &containers[0];
        println!(
            "   Selected: {} ({})",
            selected_container.name, selected_container.id
        );

        println!("2. Determining workspace path...");
        let folders = git_manager
            .find_folders_in_container(&selected_container.id, None)
            .await?;
        let workspace_path = if folders.is_empty() {
            git_manager
                .get_default_workspace_path(&selected_container.id)
                .await?
        } else {
            let selected_path = &folders[0].path;
            git_manager
                .validate_workspace_path(&selected_container.id, selected_path)
                .await?
        };
        println!("   Workspace path: {}", workspace_path);

        println!("3. Testing IDE command generation...");
        let available_ides = ide_manager.detect_available_ides().await;
        if available_ides.is_empty() {
            println!("   No IDEs available for testing");
            return Ok(());
        }

        for ide in &available_ides {
            let command = ide_manager.generate_attach_command(
                ide,
                &selected_container.id,
                &workspace_path,
            )?;
            println!("   {} command: {}", ide.display_name(), command);
        }

        println!("✅ Attachment test completed successfully!");
        return Ok(());
    }

    let config = Config::load()?;
    let container_manager = ContainerManager::new()?;
    let git_manager = GitManager::new();
    let ide_manager = IdeManager::new(config.clone());
    let ui = InteractiveUI::new();

    if args.verbose {
        println!("Loading containers...");
    }

    let containers = container_manager.list_running_containers().await?;
    let selected_container_idx = ui.select_container(&containers)?;
    let selected_container = &containers[selected_container_idx];

    if args.verbose {
        println!(
            "Selected container: {} ({})",
            selected_container.name, selected_container.id
        );
        println!("Looking for workspace folders...");
    }

    let folders = git_manager
        .find_folders_in_container(&selected_container.id, None)
        .await?;
    let workspace_path = if let Some(folder_idx) = ui.select_workspace_folder(&folders)? {
        let selected_path = &folders[folder_idx].path;
        git_manager
            .validate_workspace_path(&selected_container.id, selected_path)
            .await?
    } else {
        git_manager
            .get_default_workspace_path(&selected_container.id)
            .await?
    };

    if args.verbose {
        println!("Using workspace path: {}", workspace_path);
        println!("Detecting available IDEs...");
    }

    let available_ides = ide_manager.detect_available_ides().await;
    if available_ides.is_empty() {
        return Err(DevAttachError::IdeNotFound(
            "No supported IDEs found on this system".to_string(),
        ));
    }

    let selected_ide = if let Some(ide_name) = &args.ide {
        available_ides
            .iter()
            .find(|ide| ide.command_name() == ide_name)
            .cloned()
            .ok_or_else(|| {
                DevAttachError::IdeNotFound(format!(
                    "IDE '{}' not found or not supported",
                    ide_name
                ))
            })?
    } else if available_ides.len() == 1 {
        available_ides[0].clone()
    } else {
        let ide_idx = ui.select_ide(&available_ides)?;
        available_ides[ide_idx].clone()
    };

    let command = ide_manager.generate_attach_command(
        &selected_ide,
        &selected_container.id,
        &workspace_path,
    )?;

    if args.dry_run {
        println!("Would execute: {}", command);
        return Ok(());
    }

    if !args.verbose && !ui.confirm_command(&command)? {
        return Ok(());
    }

    if args.verbose {
        println!("Launching IDE...");
    }

    ide_manager.launch_ide(&command).await?;

    if args.verbose {
        println!("IDE launched successfully!");
    }

    Ok(())
}
