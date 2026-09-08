use super::types::SourceVersion;
use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventOrigin {
    User,
    External,
    System,
    Plugin(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginEventKind {
    VaultReady,
    FileCreated,
    FileRenamed,
    FileDeleted,
    FileChanged,
    MetadataChanged,
    ActiveFileChanged,
    DocumentSaved,
    ResyncRequired,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginEvent {
    pub event_generation: u64,
    pub kind: PluginEventKind,
    pub relative_path: Option<String>,
    pub source_version: Option<SourceVersion>,
    pub origin: EventOrigin,
    pub coalesced: bool,
}

/// Bounded best-effort observation queue. Overflow intentionally collapses uncertain incremental
/// history into one `ResyncRequired` event rather than growing memory or pretending to be a log.
#[derive(Clone, Debug)]
pub struct PluginEventQueue {
    capacity: usize,
    next_generation: u64,
    queued: VecDeque<PluginEvent>,
}

impl PluginEventQueue {
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            next_generation: 1,
            queued: VecDeque::with_capacity(capacity.max(1)),
        }
    }

    pub fn push(
        &mut self,
        kind: PluginEventKind,
        relative_path: Option<String>,
        source_version: Option<SourceVersion>,
        origin: EventOrigin,
    ) {
        if kind == PluginEventKind::ResyncRequired {
            self.collapse_to_resync(origin);
            return;
        }
        let coalesce_index = is_coalescible(kind).then(|| {
            self.queued.iter().rposition(|event| {
                event.kind == kind && event.relative_path.as_deref() == relative_path.as_deref()
            })
        });
        if let Some(Some(index)) = coalesce_index {
            let event_generation = self.take_generation();
            let existing = &mut self.queued[index];
            existing.event_generation = event_generation;
            existing.source_version = source_version;
            existing.origin = origin;
            existing.coalesced = true;
            return;
        }
        if self.queued.len() >= self.capacity {
            self.collapse_to_resync(EventOrigin::System);
            return;
        }
        let event_generation = self.take_generation();
        self.queued.push_back(PluginEvent {
            event_generation,
            kind,
            relative_path,
            source_version,
            origin,
            coalesced: false,
        });
    }

    pub fn pop(&mut self) -> Option<PluginEvent> {
        self.queued.pop_front()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.queued.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.queued.is_empty()
    }

    fn collapse_to_resync(&mut self, origin: EventOrigin) {
        self.queued.clear();
        let event_generation = self.take_generation();
        self.queued.push_back(PluginEvent {
            event_generation,
            kind: PluginEventKind::ResyncRequired,
            relative_path: None,
            source_version: None,
            origin,
            coalesced: true,
        });
    }

    fn take_generation(&mut self) -> u64 {
        let current = self.next_generation;
        self.next_generation = self.next_generation.wrapping_add(1).max(1);
        current
    }
}

fn is_coalescible(kind: PluginEventKind) -> bool {
    matches!(
        kind,
        PluginEventKind::FileChanged
            | PluginEventKind::MetadataChanged
            | PluginEventKind::ActiveFileChanged
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_changes_coalesce_to_latest_observation() {
        let mut queue = PluginEventQueue::new(4);
        queue.push(
            PluginEventKind::FileChanged,
            Some("note.md".into()),
            None,
            EventOrigin::External,
        );
        queue.push(
            PluginEventKind::FileChanged,
            Some("note.md".into()),
            None,
            EventOrigin::User,
        );
        assert_eq!(queue.len(), 1);
        let event = queue.pop().expect("event");
        assert!(event.coalesced);
        assert_eq!(event.origin, EventOrigin::User);
    }

    #[test]
    fn overflow_requires_resync_instead_of_unbounded_growth() {
        let mut queue = PluginEventQueue::new(2);
        queue.push(
            PluginEventKind::FileCreated,
            Some("a.md".into()),
            None,
            EventOrigin::User,
        );
        queue.push(
            PluginEventKind::FileCreated,
            Some("b.md".into()),
            None,
            EventOrigin::User,
        );
        queue.push(
            PluginEventKind::FileCreated,
            Some("c.md".into()),
            None,
            EventOrigin::User,
        );
        assert_eq!(queue.len(), 1);
        assert_eq!(
            queue.pop().map(|event| event.kind),
            Some(PluginEventKind::ResyncRequired)
        );
    }
}
