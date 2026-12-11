//! Battery levels for connected Bluetooth peripherals.

use crate::gfx::{TextStyle, Weight};
use crate::icons::Icon;
use crate::state::{AppState, WirelessAccessory};
use crate::ui::Ui;
use poni_core::geom::{palette, Point, Rect};

const ROW_H: f32 = 49.0;
const MAX_ROWS: usize = 4;
const EMPTY_HEIGHT: f32 = 80.0;
const TOP_PAD: f32 = 2.0;
const BOTTOM_PAD: f32 = 6.0;

pub fn height(st: &AppState) -> f32 {
    let Some(devices) = st.wireless_batteries.as_ref().filter(|_| !st.wireless_battery_error) else {
        return EMPTY_HEIGHT;
    };
    if devices.is_empty() {
        return EMPTY_HEIGHT;
    }

    let rows = devices.len().min(MAX_ROWS);
    let overflow = if devices.len() > MAX_ROWS { 20.0 } else { 0.0 };
    TOP_PAD + rows as f32 * ROW_H + overflow + BOTTOM_PAD
}

fn accessory_icon(accessory: WirelessAccessory) -> Icon {
    match accessory {
        WirelessAccessory::Headphones => Icon::Headphones,
        WirelessAccessory::Mouse => Icon::Mouse,
        WirelessAccessory::Keyboard => Icon::Keyboard,
        WirelessAccessory::Watch => Icon::Watch,
        WirelessAccessory::Gamepad => Icon::Gamepad,
        WirelessAccessory::Phone => Icon::Phone,
        WirelessAccessory::Speaker => Icon::Volume,
        WirelessAccessory::Other => Icon::Bluetooth,
    }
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
        let icon_center = Point::new(area.x + 13.0, y + 19.0);
        ui.c.icon(accessory_icon(device.accessory), Rect::from_center(icon_center, 22.0, 22.0), palette::TEXT_DIM);

        let value = device.percent.map_or_else(|| "—".to_string(), |p| format!("{}%", p.min(100)));
        let value_style = TextStyle::new(19.0).weight(Weight::Semibold).tabular().right();
        let value_w = 56.0;
        let name_r = Rect::new(area.x + 34.0, y + 2.0, (area.w - 100.0).max(0.0), 24.0);
        ui.c.text(&device.name, name_r, &TextStyle::new(16.0).weight(Weight::Semibold));
        ui.c.text(&value, Rect::new(area.right() - value_w, y + 2.0, value_w, 24.0), &value_style);

        let bar = Rect::new(area.x + 34.0, y + 32.0, (area.w - 47.0).max(0.0), 12.0);
        ui.c.stroke_rrect(bar, 3.0, palette::TEXT_DIM, 1.0);
        let terminal = Rect::new(bar.right() + 1.0, bar.y + 3.0, 3.0, 6.0);
        ui.c.fill_rrect(terminal, 1.5, palette::TEXT_DIM);
        if let Some(percent) = device.percent {
            let p = percent.min(100);
            let color = if p <= 20 { palette::RED } else if p >= 80 { palette::GREEN } else { palette::BLUE };
            let fill = Rect::new(bar.x + 2.0, bar.y + 2.0, (bar.w - 4.0) * f32::from(p) / 100.0, bar.h - 4.0);
            ui.c.fill_rrect(fill, 2.0, color);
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

#[cfg(test)]
mod tests {
    use super::*;
    use poni_core::settings::Settings;
    use poni_core::store::Store;

    fn state() -> AppState {
        AppState::new(Settings::default(), Store::default())
    }

    #[test]
    fn accessory_types_select_matching_icons() {
        assert_eq!(accessory_icon(WirelessAccessory::Headphones), Icon::Headphones);
        assert_eq!(accessory_icon(WirelessAccessory::Mouse), Icon::Mouse);
        assert_eq!(accessory_icon(WirelessAccessory::Keyboard), Icon::Keyboard);
        assert_eq!(accessory_icon(WirelessAccessory::Watch), Icon::Watch);
        assert_eq!(accessory_icon(WirelessAccessory::Gamepad), Icon::Gamepad);
        assert_eq!(accessory_icon(WirelessAccessory::Phone), Icon::Phone);
        assert_eq!(accessory_icon(WirelessAccessory::Speaker), Icon::Volume);
        assert_eq!(accessory_icon(WirelessAccessory::Other), Icon::Bluetooth);
    }

    #[test]
    fn accessory_names_are_recognized() {
        assert_eq!(WirelessAccessory::from_name("AirPods Pro"), WirelessAccessory::Headphones);
        assert_eq!(WirelessAccessory::from_name("Logitech Mouse"), WirelessAccessory::Mouse);
        assert_eq!(WirelessAccessory::from_name("Keychron K2"), WirelessAccessory::Keyboard);
        assert_eq!(WirelessAccessory::from_name("Apple Watch"), WirelessAccessory::Watch);
        assert_eq!(WirelessAccessory::from_name("Xbox Controller"), WirelessAccessory::Gamepad);
        assert_eq!(WirelessAccessory::from_name("Pixel 9"), WirelessAccessory::Phone);
        assert_eq!(WirelessAccessory::from_name("JBL Speaker"), WirelessAccessory::Speaker);
        assert_eq!(WirelessAccessory::from_name("Unknown accessory"), WirelessAccessory::Other);
    }

    #[test]
    fn island_height_tracks_the_connected_device_count() {
        let mut st = state();
        assert_eq!(height(&st), EMPTY_HEIGHT);

        st.wireless_batteries = Some(vec![crate::state::WirelessBattery {
            name: "Keyboard".into(),
            percent: Some(80),
            accessory: WirelessAccessory::Keyboard,
        }]);
        let one = height(&st);
        assert_eq!(one, TOP_PAD + ROW_H + BOTTOM_PAD);

        st.wireless_batteries.as_mut().unwrap().push(crate::state::WirelessBattery {
            name: "Mouse".into(),
            percent: Some(60),
            accessory: WirelessAccessory::Mouse,
        });
        assert!(height(&st) > one);
        assert_eq!(height(&st), TOP_PAD + 2.0 * ROW_H + BOTTOM_PAD);

        st.wireless_batteries.as_mut().unwrap().resize(
            MAX_ROWS + 2,
            crate::state::WirelessBattery { name: "Device".into(), percent: None, accessory: WirelessAccessory::Other },
        );
        assert_eq!(height(&st), TOP_PAD + MAX_ROWS as f32 * ROW_H + 20.0 + BOTTOM_PAD);
    }
}
