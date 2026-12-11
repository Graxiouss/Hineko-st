//! Battery levels for connected Bluetooth peripherals.

use crate::gfx::{TextStyle, Weight};
use crate::icons::Icon;
use crate::state::AppState;
use crate::ui::Ui;
use poni_core::geom::{palette, Point, Rect};

const HEIGHT: f32 = 256.0;
const ROW_H: f32 = 36.0;
const MAX_ROWS: usize = 6;

pub fn height(_st: &AppState) -> f32 {
    HEIGHT
}

pub fn draw(ui: &mut Ui, st: &mut AppState, area: Rect) {
    if st.wireless_battery_error {
        super::empty_state(ui, area, Icon::Bluetooth, "Bluetooth unavailable", "Couldn't read connected devices.");
        return;
    }
    let Some(devices) = st.wireless_batteries.as_ref() else {
        super::empty_state(ui, area, Icon::Battery, "Checking devices", "Looking for connected Bluetooth devices.");
        return;
    };
    if devices.is_empty() {
        super::empty_state(
            ui,
            area,
            Icon::Battery,
            "No connected devices",
            "Connect a Bluetooth device to see its battery.",
        );
        return;
    }

    let rows = devices.len().min(MAX_ROWS);
    for (i, device) in devices.iter().take(rows).enumerate() {
        let y = area.y + 2.0 + i as f32 * ROW_H;
        let icon_center = Point::new(area.x + 9.0, y + 13.0);
        ui.c.icon(Icon::Bluetooth, Rect::from_center(icon_center, 14.0, 14.0), palette::TEXT_DIM);

        let value = device.percent.map_or_else(|| "—".to_string(), |p| format!("{}%", p.min(100)));
        let value_style = TextStyle::body().weight(Weight::Semibold).tabular().right();
        let value_w = 42.0;
        let name_r = Rect::new(area.x + 22.0, y + 2.0, (area.w - 72.0).max(0.0), 18.0);
        ui.c.text(&device.name, name_r, &TextStyle::body().weight(Weight::Semibold));
        ui.c.text(&value, Rect::new(area.right() - value_w, y + 2.0, value_w, 18.0), &value_style);

        let bar = Rect::new(area.x + 22.0, y + 25.0, (area.w - 68.0).max(0.0), 4.0);
        ui.c.fill_rrect(bar, 2.0, palette::TRACK);
        if let Some(percent) = device.percent {
            let p = percent.min(100);
            let color = if p <= 20 { palette::RED } else if p >= 80 { palette::GREEN } else { palette::BLUE };
            ui.c.fill_rrect(Rect::new(bar.x, bar.y, bar.w * f32::from(p) / 100.0, bar.h), 2.0, color);
        }
    }
    if devices.len() > MAX_ROWS {
        let remaining = devices.len() - MAX_ROWS;
        ui.c.text(
            &format!("and {remaining} more connected"),
            Rect::new(area.x + 22.0, area.y + 2.0 + rows as f32 * ROW_H, area.w - 22.0, 18.0),
            &TextStyle::footnote().color(palette::TEXT_DIM),
        );
    }
}
