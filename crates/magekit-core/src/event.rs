//! Event system for inter-component communication

use parking_lot::RwLock;
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

/// Event bus for application-wide events
pub struct EventBus {
    listeners: RwLock<HashMap<TypeId, Vec<Box<dyn Fn(&dyn Any) + Send + Sync>>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            listeners: RwLock::new(HashMap::new()),
        }
    }

    /// Subscribe to events of type T
    pub fn subscribe<T: 'static, F>(&self, callback: F)
    where
        F: Fn(&T) + Send + Sync + 'static,
    {
        let type_id = TypeId::of::<T>();
        let wrapper = move |event: &dyn Any| {
            if let Some(typed_event) = event.downcast_ref::<T>() {
                callback(typed_event);
            }
        };

        let mut listeners = self.listeners.write();
        listeners
            .entry(type_id)
            .or_insert_with(Vec::new)
            .push(Box::new(wrapper));
    }

    /// Emit an event to all subscribers
    pub fn emit<T: 'static>(&self, event: T) {
        let type_id = TypeId::of::<T>();
        let listeners = self.listeners.read();

        if let Some(callbacks) = listeners.get(&type_id) {
            for callback in callbacks {
                callback(&event);
            }
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

/// Global event bus instance
pub fn global_event_bus() -> &'static Arc<EventBus> {
    use std::sync::OnceLock;
    static EVENT_BUS: OnceLock<Arc<EventBus>> = OnceLock::new();
    EVENT_BUS.get_or_init(|| Arc::new(EventBus::new()))
}

// Common events

/// File system change event
#[derive(Debug, Clone)]
pub struct FileSystemChanged {
    pub path: std::path::PathBuf,
    pub kind: FileChangeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileChangeKind {
    Created,
    Modified,
    Deleted,
    Renamed,
}

/// Navigation event
#[derive(Debug, Clone)]
pub struct NavigationChanged {
    pub path: std::path::PathBuf,
}

/// Selection changed event
#[derive(Debug, Clone)]
pub struct SelectionChanged {
    pub paths: Vec<std::path::PathBuf>,
}

/// Operation progress event
#[derive(Debug, Clone)]
pub struct OperationProgress {
    pub operation_id: u64,
    pub progress: f32,
    pub message: String,
}

/// Operation completed event
#[derive(Debug, Clone)]
pub struct OperationCompleted {
    pub operation_id: u64,
    pub success: bool,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn test_event_bus() {
        let bus = EventBus::new();
        let counter = Arc::new(AtomicUsize::new(0));
        let counter_clone = counter.clone();

        bus.subscribe::<NavigationChanged, _>(move |_event| {
            counter_clone.fetch_add(1, Ordering::SeqCst);
        });

        bus.emit(NavigationChanged {
            path: std::path::PathBuf::from("/test"),
        });

        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }
}
