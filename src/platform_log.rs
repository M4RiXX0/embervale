//! An expired Wayland key-repeat timer may already have an event waiting
//! in the same poll batch. calloop 0.13 logs a warning per stale token.
//! Keep all other diagnostics (including source unregister failures) and
//! leave an explicit RUST_LOG configuration entirely unfiltered.
use bevy::log::{
    self,
    tracing::{
        Event, Level, Subscriber,
        field::{Field, Visit},
    },
    tracing_subscriber::{Layer, layer::Context},
};

pub fn plugin() -> log::LogPlugin {
    log::LogPlugin {
        custom_layer: |_| {
            if cfg!(target_os = "linux") && std::env::var_os("RUST_LOG").is_none() {
                Some(Box::new(ExpiredSource))
            } else {
                None
            }
        },
        ..Default::default()
    }
}

struct ExpiredSource;

#[derive(Default)]
struct Warning {
    event_loop: bool,
    expired: bool,
}

impl Visit for Warning {
    fn record_str(&mut self, field: &Field, value: &str) {
        match field.name() {
            "log.target" => self.event_loop = value == "calloop::loop_logic",
            "message" => {
                self.expired = value.starts_with(
                    "[calloop] Received an event for non-existence source: TokenInner {",
                )
            }
            _ => {}
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.record_str(field, &format!("{value:?}"));
        }
    }
}

impl<S: Subscriber> Layer<S> for ExpiredSource {
    fn event_enabled(&self, event: &Event<'_>, _: Context<'_, S>) -> bool {
        if *event.metadata().level() != Level::WARN {
            return true;
        }
        let mut warning = Warning {
            event_loop: event.metadata().target() == "calloop::loop_logic",
            ..Default::default()
        };
        event.record(&mut warning);
        !(warning.event_loop && warning.expired)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::log::{
        tracing,
        tracing_subscriber::{Registry, layer::SubscriberExt},
    };
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    #[derive(Default, Clone)]
    struct Counter(Arc<AtomicUsize>);
    impl<S: Subscriber> Layer<S> for Counter {
        fn on_event(&self, _: &Event<'_>, _: Context<'_, S>) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[test]
    fn only_a_stale_source_warning_is_suppressed() {
        let count = Counter::default();
        let subscriber = Registry::default().with(ExpiredSource).with(count.clone());
        tracing::subscriber::with_default(subscriber, || {
            const STALE: &str = "[calloop] Received an event for non-existence source: TokenInner { id: 3, version: 44, sub_id: 0 }";
            tracing::warn!(target: "calloop::loop_logic", "{STALE}");
            tracing::warn!(target: "log", { "log.target" = "calloop::loop_logic" }, "{STALE}");
            assert_eq!(count.0.load(Ordering::Relaxed), 0);
            tracing::warn!(target: "other", "{STALE}");
            tracing::error!(target: "calloop::loop_logic", "{STALE}");
            tracing::warn!(target: "calloop::loop_logic", "Failed to unregister source");
            assert_eq!(count.0.load(Ordering::Relaxed), 3);
        });
    }
}
