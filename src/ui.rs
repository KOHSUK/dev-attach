use crate::container::Container;
use crate::error::{DevAttachError, Result};
use crate::git::Worktree;
use crate::ide::IdeType;
use console::Term;
use dialoguer::{theme::ColorfulTheme, Confirm, Select};

pub struct InteractiveUI {
    theme: ColorfulTheme,
}

impl InteractiveUI {
    pub fn new() -> Self {
        Self {
            theme: ColorfulTheme::default(),
        }
    }

    pub fn select_container(&self, containers: &[Container]) -> Result<usize> {
        if containers.is_empty() {
            return Err(DevAttachError::NoContainers);
        }

        let items: Vec<String> = containers
            .iter()
            .map(|c| format!("{} ({})", c.name, c.image))
            .collect();

        let selection = Select::with_theme(&self.theme)
            .with_prompt("Select a container to attach to:")
            .items(&items)
            .default(0)
            .interact_on_opt(&Term::stderr())?;

        match selection {
            Some(index) => Ok(index),
            None => Err(DevAttachError::Ui("No container selected".to_string())),
        }
    }

    pub fn select_worktree(&self, worktrees: &[Worktree]) -> Result<Option<usize>> {
        if worktrees.is_empty() {
            return Ok(None);
        }

        let mut items: Vec<String> = worktrees
            .iter()
            .map(|w| format!("{} ({})", w.path, w.branch))
            .collect();

        items.push("Use default workspace path".to_string());

        let selection = Select::with_theme(&self.theme)
            .with_prompt("Select a worktree (or use default):")
            .items(&items)
            .default(0)
            .interact_on_opt(&Term::stderr())?;

        match selection {
            Some(index) if index < worktrees.len() => Ok(Some(index)),
            Some(_) => Ok(None), // "Use default workspace path" was selected
            None => Err(DevAttachError::Ui("No worktree selected".to_string())),
        }
    }

    pub fn select_ide(&self, ides: &[IdeType]) -> Result<usize> {
        if ides.is_empty() {
            return Err(DevAttachError::IdeNotFound("No IDEs found".to_string()));
        }

        if ides.len() == 1 {
            return Ok(0);
        }

        let items: Vec<String> = ides.iter().map(|ide| ide.display_name()).collect();

        let selection = Select::with_theme(&self.theme)
            .with_prompt("Select an IDE:")
            .items(&items)
            .default(0)
            .interact_on_opt(&Term::stderr())?;

        match selection {
            Some(index) => Ok(index),
            None => Err(DevAttachError::Ui("No IDE selected".to_string())),
        }
    }

    pub fn confirm_command(&self, command: &str) -> Result<bool> {
        println!("Command to execute: {}", command);

        let confirmation = Confirm::with_theme(&self.theme)
            .with_prompt("Execute this command?")
            .default(true)
            .interact_on_opt(&Term::stderr())?;

        Ok(confirmation.unwrap_or(false))
    }

    pub fn show_config_path(&self, path: &str) {
        println!("Configuration file location: {}", path);
    }
}
