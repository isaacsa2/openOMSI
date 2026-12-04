//! Passenger controls shared by the native options pages.
use super::*;

pub(super) fn set_weight_spread(app: &mut App, value: f32) -> Option<(&'static str, String)> {
    app.settings.passenger_weight_spread = value.clamp(0.0, 50.0);
    Some((
        "passenger_weight_spread",
        app.settings.passenger_weight_spread.to_string(),
    ))
}

pub(super) fn set_connection_percent(app: &mut App, value: f32) -> Option<(&'static str, String)> {
    if !value.is_finite() {
        return None;
    }
    app.settings.passenger_transfer_percent = value.round().clamp(0.0, 100.0);
    if let Some(humans) = app.session.humans.as_mut() {
        humans.transfer_percent = if app
            .args
            .passenger_connections_allowed(app.net.lan.is_some())
            && app.settings.passenger_connections
        {
            app.settings.passenger_transfer_percent
        } else {
            0.0
        };
    }
    Some((
        "passenger_transfer_percent",
        app.settings.passenger_transfer_percent.to_string(),
    ))
}
