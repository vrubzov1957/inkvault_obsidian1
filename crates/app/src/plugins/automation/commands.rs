use super::types::AutomationError;
use std::collections::{HashMap, HashSet};

pub const MAX_DYNAMIC_COMMANDS_PER_PLUGIN: usize = 128;
const MAX_LOCAL_ID_BYTES: usize = 192;
const MAX_TITLE_BYTES: usize = 160;
const MAX_CAPABILITY_NAME_BYTES: usize = 128;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandContext {
    #[default]
    Global,
    Document,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandPredicate {
    ActiveDocument,
    SelectionNonempty,
    WritableDocument,
    MarkdownFile,
    CapabilityAvailable(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DynamicCommandSpec {
    pub stable_local_id: String,
    pub title: String,
    pub context: CommandContext,
    pub predicates: Vec<CommandPredicate>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandHostState<'a> {
    pub active_document: bool,
    pub selection_nonempty: bool,
    pub writable_document: bool,
    pub markdown_file: bool,
    pub available_capabilities: HashSet<&'a str>,
}

impl CommandHostState<'_> {
    #[must_use]
    pub fn allows(&self, command: &DynamicCommandSpec) -> bool {
        command.predicates.iter().all(|predicate| match predicate {
            CommandPredicate::ActiveDocument => self.active_document,
            CommandPredicate::SelectionNonempty => self.selection_nonempty,
            CommandPredicate::WritableDocument => self.writable_document,
            CommandPredicate::MarkdownFile => self.markdown_file,
            CommandPredicate::CapabilityAvailable(capability) => {
                self.available_capabilities.contains(capability.as_str())
            }
        })
    }
}

/// Whole-set registry for user-configured commands. Replacement validates the complete proposed
/// set before mutating state, so a malformed update can never partially unregister commands.
#[derive(Clone, Debug, Default)]
pub struct DynamicCommandRegistry {
    by_plugin: HashMap<String, Vec<DynamicCommandSpec>>,
}

impl DynamicCommandRegistry {
    pub fn replace(
        &mut self,
        plugin_id: &str,
        commands: Vec<DynamicCommandSpec>,
    ) -> Result<(), AutomationError> {
        validate_plugin_id(plugin_id)?;
        if commands.len() > MAX_DYNAMIC_COMMANDS_PER_PLUGIN {
            return Err(AutomationError::Policy(format!(
                "dynamic command set has {} entries; max is {MAX_DYNAMIC_COMMANDS_PER_PLUGIN}",
                commands.len()
            )));
        }
        let mut seen = HashSet::with_capacity(commands.len());
        for command in &commands {
            validate_command(command)?;
            if !seen.insert(command.stable_local_id.as_str()) {
                return Err(AutomationError::InvalidArgument(format!(
                    "duplicate dynamic command id `{}`",
                    command.stable_local_id
                )));
            }
        }
        if commands.is_empty() {
            self.by_plugin.remove(plugin_id);
        } else {
            self.by_plugin.insert(plugin_id.to_owned(), commands);
        }
        Ok(())
    }

    pub fn remove_plugin(&mut self, plugin_id: &str) {
        self.by_plugin.remove(plugin_id);
    }

    #[must_use]
    pub fn commands_for(&self, plugin_id: &str) -> &[DynamicCommandSpec] {
        self.by_plugin.get(plugin_id).map_or(&[], Vec::as_slice)
    }

    pub fn enabled_for<'a>(
        &'a self,
        plugin_id: &str,
        state: &'a CommandHostState<'a>,
    ) -> impl Iterator<Item = &'a DynamicCommandSpec> + 'a {
        self.commands_for(plugin_id)
            .iter()
            .filter(move |command| state.allows(command))
    }
}

fn validate_command(command: &DynamicCommandSpec) -> Result<(), AutomationError> {
    if !is_identifier(&command.stable_local_id)
        || command.stable_local_id.len() > MAX_LOCAL_ID_BYTES
    {
        return Err(AutomationError::InvalidArgument(format!(
            "invalid dynamic command id `{}`",
            command.stable_local_id
        )));
    }
    if command.title.is_empty()
        || command.title.len() > MAX_TITLE_BYTES
        || command.title.chars().any(char::is_control)
    {
        return Err(AutomationError::InvalidArgument(format!(
            "dynamic command `{}` has an invalid title",
            command.stable_local_id
        )));
    }
    for predicate in &command.predicates {
        if let CommandPredicate::CapabilityAvailable(capability) = predicate
            && (capability.is_empty()
                || capability.len() > MAX_CAPABILITY_NAME_BYTES
                || !capability.bytes().all(|byte| {
                    byte.is_ascii_lowercase()
                        || byte.is_ascii_digit()
                        || matches!(byte, b'.' | b'-')
                }))
        {
            return Err(AutomationError::InvalidArgument(format!(
                "invalid capability predicate `{capability}`"
            )));
        }
    }
    Ok(())
}

fn validate_plugin_id(plugin_id: &str) -> Result<(), AutomationError> {
    if is_identifier(plugin_id) && plugin_id.len() <= 128 {
        Ok(())
    } else {
        Err(AutomationError::InvalidArgument(
            "plugin id is not a safe identifier".into(),
        ))
    }
}

fn is_identifier(value: &str) -> bool {
    let bytes = value.as_bytes();
    let Some(first) = bytes.first().copied() else {
        return false;
    };
    let Some(last) = bytes.last().copied() else {
        return false;
    };
    let edge = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    edge(first)
        && edge(last)
        && !value.contains("..")
        && bytes
            .iter()
            .all(|byte| edge(*byte) || matches!(byte, b'.' | b'_' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(id: &str) -> DynamicCommandSpec {
        DynamicCommandSpec {
            stable_local_id: id.into(),
            title: "Run template".into(),
            context: CommandContext::Document,
            predicates: vec![
                CommandPredicate::ActiveDocument,
                CommandPredicate::WritableDocument,
            ],
        }
    }

    #[test]
    fn replacement_is_atomic_and_duplicate_ids_are_rejected() {
        let mut registry = DynamicCommandRegistry::default();
        registry
            .replace("example.plugin", vec![command("template.one")])
            .expect("initial set");
        let error = registry.replace(
            "example.plugin",
            vec![command("template.two"), command("template.two")],
        );
        assert!(error.is_err());
        assert_eq!(
            registry.commands_for("example.plugin")[0].stable_local_id,
            "template.one"
        );
    }

    #[test]
    fn predicates_are_host_evaluable_without_guest_execution() {
        let command = command("template.one");
        let state = CommandHostState {
            active_document: true,
            writable_document: true,
            ..CommandHostState::default()
        };
        assert!(state.allows(&command));
        let read_only = CommandHostState {
            active_document: true,
            writable_document: false,
            ..CommandHostState::default()
        };
        assert!(!read_only.allows(&command));
    }
}
