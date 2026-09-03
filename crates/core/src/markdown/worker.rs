use super::SyntaxSnapshot;
use crate::{Revision, TextPoint};
use async_channel::{Receiver, Sender};
use std::{sync::Arc, thread};
use tree_sitter::{InputEdit, Point};
use tree_sitter_md::{MarkdownParser, MarkdownTree};

#[derive(Clone, Debug)]
pub struct EditDescriptor {
    pub start_byte: usize,
    pub old_end_byte: usize,
    pub new_end_byte: usize,
    pub start_position: TextPoint,
    pub old_end_position: TextPoint,
    pub new_end_position: TextPoint,
}

impl From<EditDescriptor> for InputEdit {
    fn from(value: EditDescriptor) -> Self {
        Self {
            start_byte: value.start_byte,
            old_end_byte: value.old_end_byte,
            new_end_byte: value.new_end_byte,
            start_position: Point::new(value.start_position.row, value.start_position.byte_column),
            old_end_position: Point::new(
                value.old_end_position.row,
                value.old_end_position.byte_column,
            ),
            new_end_position: Point::new(
                value.new_end_position.row,
                value.new_end_position.byte_column,
            ),
        }
    }
}

#[derive(Clone, Debug)]
pub enum ParseCommand {
    Replace {
        revision: Revision,
        source: Arc<str>,
    },
    Edit {
        revision: Revision,
        source: Arc<str>,
        edit: EditDescriptor,
    },
    Shutdown,
}

#[derive(Clone, Debug)]
pub struct ParseWorkerResult {
    pub syntax: SyntaxSnapshot,
}

pub struct ParseWorker {
    pub commands: Sender<ParseCommand>,
    pub results: Receiver<ParseWorkerResult>,
}

impl ParseWorker {
    #[must_use]
    pub fn spawn(capacity: usize) -> Self {
        let (tx, rx) = async_channel::bounded::<ParseCommand>(capacity.max(1));
        let (result_tx, result_rx) = async_channel::bounded::<ParseWorkerResult>(capacity.max(1));
        thread::Builder::new()
            .name("inkvault-markdown".into())
            .spawn(move || {
                let mut parser = MarkdownParser::default();
                let mut tree: Option<MarkdownTree> = None;
                while let Ok(command) = rx.recv_blocking() {
                    let (revision, source, edit) = match command {
                        ParseCommand::Replace { revision, source } => (revision, source, None),
                        ParseCommand::Edit {
                            revision,
                            source,
                            edit,
                        } => (revision, source, Some(edit)),
                        ParseCommand::Shutdown => break,
                    };
                    match edit {
                        Some(edit) => {
                            if let Some(old) = tree.as_mut() {
                                old.edit(&edit.into());
                            }
                        }
                        None => tree = None,
                    }
                    let parsed = parser.parse(source.as_bytes(), tree.as_ref());
                    if let Some(parsed) = parsed {
                        let syntax = SyntaxSnapshot::from_tree(revision, &parsed);
                        tree = Some(parsed);
                        let _ = result_tx.try_send(ParseWorkerResult { syntax });
                    }
                }
            })
            .expect("failed to start markdown worker");
        Self {
            commands: tx,
            results: result_rx,
        }
    }
}
