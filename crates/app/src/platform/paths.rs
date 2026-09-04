use gpui::{PathPromptOptions, SharedString};

#[must_use]
pub fn vault_prompt_options() -> PathPromptOptions {
    PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(SharedString::from("Open Vault")),
    }
}

#[must_use]
pub fn move_prompt_options() -> PathPromptOptions {
    PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(SharedString::from("Move to folder")),
    }
}
