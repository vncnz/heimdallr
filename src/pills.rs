// I'm experimenting with new UI: some of this shit will be spread out in multiple files, ofc!

use cairo::{Context, Format, ImageSurface};
use chrono::Local;
use std::{collections::HashMap, time::{Duration, Instant}};
use colored::Colorize;

use crate::{
    config::{BoxStyle, Config}, countdown::Countdown, data::{AlarmIcon, BatteryDevice, UPowerDeviceKind}, dbg_println, niri::WindowInfo, security::MicCameraStatus, utils::{cr_text_layout, ease, get_color_gradient, rounded_rect_gradient, select_icon}
};

pub static PILL_FONT_SIZE: f64 = 14.0;
pub static PILL_MARGIN: f64 = 6.0;
pub static VERTICAL_PILL_MODULE_SIZE: f64 = 60.0;

pub struct AnimationState {
    current_size: (f64, f64),
    target_size: (f64, f64),
    animation_from: (f64, f64),
    animation_start: Option<Instant>,
    animation_duration: Duration,
}

impl AnimationState {
    fn new() -> Self {
        AnimationState {
            current_size: (0.0, 0.0),
            target_size: (0.0, 0.0),
            animation_from: (0.0, 0.0),
            animation_start: None,
            animation_duration: Duration::from_millis(500),
        }
    }

    fn with_size(size: (f64, f64)) -> Self {
        AnimationState {
            current_size: size,
            target_size: size,
            animation_from: size,
            animation_start: None,
            animation_duration: Duration::from_millis(500),
        }
    }

    fn step(&mut self) -> bool {
        if let Some(start) = self.animation_start {
            let elapsed = Instant::now().saturating_duration_since(start);
            let total = self.animation_duration;
            let ratio = (elapsed.as_secs_f64() / total.as_secs_f64()).min(1.0);
            // let eased = 1.0 - (1.0 - ratio).powi(3);
            let eased = ease(crate::utils::Easing::SpringStartAtEnd, ratio);

            self.current_size = (
                self.animation_from.0 + (self.target_size.0 - self.animation_from.0) * eased,
                self.animation_from.1 + (self.target_size.1 - self.animation_from.1) * eased,
            );

            let still_animating = ratio < 1.0;
            if !still_animating {
                self.current_size = self.target_size;
                self.animation_start = None;
            }

            still_animating
        } else {
            false
        }
    }

    fn set_target(&mut self, new_target: (f64, f64)) -> bool {
        let t = match new_target {
            (0.0, _y) => new_target,
            (x, y) => (x + PILL_MARGIN * 2.0, y)
        };
        let changed = self.target_size != t;

        let current_size = self.current_size;
        let ct = self.target_size;
        if changed {
            dbg_println!("{} new_target:{t:?} target_size:{ct:?} current_size:{current_size:?}", "changed target!".cyan());
        } else {
            // dbg_println!("{} new_target:{t:?} target_size:{ct:?} current_size:{current_size:?}", "NOT changed target!".blue());
        }

        if changed {
            self.animation_from = self.current_size;
            self.target_size = t;
            self.animation_start = Some(Instant::now());
            // dbg_println!("{} animation_start set to {:?}", "PillModuleBase".blue(), self.animation_start);
        }

        changed
    }
}

pub trait PillModuleTrait {
    fn draw(&mut self, cr: &Context, rect_width: f64, rect_height: f64, x: f64, y: f64);
    fn animation_state(&mut self) -> &mut AnimationState;

    fn step_animation(&mut self) -> bool {
        self.animation_state().step()
    }

    fn get_current_rect(&mut self) -> (f64, f64) {
        self.animation_state().current_size
    }

    fn get_desired_rect(&mut self) -> (f64, f64) {
        self.animation_state().target_size
    }
}

struct PillModuleBase {
    cached_layout: Option<pango::Layout>,
    cached_sizes: Option<(f64, f64)>,
    cached_text: Option<String>,
    cached_color: Option<(f64, f64, f64, f64)>,
    // vertical: bool
}

impl PillModuleBase {
    fn new() -> Self {
        PillModuleBase {
            cached_layout: None,
            cached_sizes: None,
            cached_text: None,
            cached_color: None,
            // vertical: false
        }
    }

    fn with_size(size: (f64, f64)) -> Self {
        PillModuleBase {
            cached_layout: None,
            cached_sizes: Some(size),
            cached_text: None,
            cached_color: None,
            // vertical: false
        }
    }

    /* fn set_vertical(&mut self, v: bool) {
        self.vertical = v;
    } */

    fn set_layout(
        &mut self,
        layout: pango::Layout,
        sizes: (f64, f64),
        text: String,
        color: (f64, f64, f64, f64),
    ) {
        self.cached_layout = Some(layout);
        self.cached_sizes = Some(sizes); // if self.vertical { Some((sizes.1, sizes.0)) } else { Some(sizes) };
        self.cached_text = Some(text);
        self.cached_color = Some(color);
    }

    fn clear(&mut self) {
        self.cached_layout = None;
        self.cached_sizes = None;
        self.cached_text = None;
        self.cached_color = None;
    }

    fn draw_centered(&self, cr: &Context, rect_width: f64, rect_height: f64, x: f64, y: f64) {
        if let (Some(layout), Some(sizes), Some(color)) =
            (&self.cached_layout, &self.cached_sizes, &self.cached_color)
        {
            cr.set_source_rgba(color.0, color.1, color.2, color.3);
            cr.move_to(
                x + rect_width / 2.0 - sizes.0 / 2.0,
                y + rect_height / 2.0 - sizes.1 / 2.0,
            );
            pangocairo::functions::show_layout(cr, layout);
            /* cr.save().unwrap();
            if self.vertical {
                let xc = x + rect_width / 2.0;
                let yc = y + rect_height / 2.0;
                cr.translate(xc, yc);
                cr.rotate(std::f64::consts::FRAC_PI_2);
                cr.move_to(- sizes.0 / 2.0, -sizes.1 / 2.0);
            } else {
                let xc = x + rect_width / 2.0 - sizes.0 / 2.0;
                let yc = y + rect_height / 2.0 - sizes.1 / 2.0;
                cr.move_to(xc, yc);
            }
            pangocairo::functions::show_layout(cr, layout);
            cr.restore().unwrap(); */

            // dbg_println!("Pill drawn in rect {sizes:?}");
        } else {
            // dbg_println!("Pill drawn in rect (0.0, 0.0)");
        }
    }
}

pub struct PillModuleClock {
    base: PillModuleBase,
    animation: AnimationState,
}

impl PillModuleTrait for PillModuleClock {
    fn draw(&mut self, cr: &Context, rect_width: f64, rect_height: f64, x: f64, y: f64) {
        if rect_width >= VERTICAL_PILL_MODULE_SIZE {
            if let Some(text) = self.base.cached_text.clone() {
                if let Some((hours, minutes)) = text.split_once(':') {
                    cr.set_source_rgba(1.0, 1.0, 1.0, 1.0);
                    let (hours_layout, hours_size) = cr_text_layout(cr, hours, 18.0, None).unwrap();
                    let (minutes_layout, minutes_size) = cr_text_layout(cr, minutes, 18.0, None).unwrap();
                    let total_height = hours_size.1 + minutes_size.1 + 2.0;
                    cr.move_to(x + (rect_width - hours_size.0) / 2.0, y + (rect_height - total_height) / 2.0);
                    pangocairo::functions::show_layout(cr, &hours_layout);
                    cr.move_to(x + (rect_width - minutes_size.0) / 2.0, y + (rect_height - total_height) / 2.0 + hours_size.1 + 2.0);
                    pangocairo::functions::show_layout(cr, &minutes_layout);
                    return;
                }
            }
        }
        self.base.draw_centered(cr, rect_width, rect_height, x, y);
    }

    fn animation_state(&mut self) -> &mut AnimationState {
        &mut self.animation
    }
}

impl PillModuleClock {
    pub fn new() -> Self {
        PillModuleClock {
            base: PillModuleBase::with_size((45.0, 20.0)),
            animation: AnimationState::with_size((45.0, 20.0)),
        }
    }

    pub fn update_data(&mut self, cr: &cairo::Context) -> (bool, bool) {
        let date = Local::now();
        let text = date.format("%H:%M").to_string();

        if self.base.cached_text.as_ref() == Some(&text) {
            return (false, false);
        }

        let (layout, sizes) = cr_text_layout(&cr, &text, PILL_FONT_SIZE, None).unwrap();
        let color = (1.0, 1.0, 1.0, 1.0);

        self.base.set_layout(layout, sizes, text, color);
        dbg_println!("{} target:{sizes:?}", "PillClock update_data".blue());
        (true, self.animation.set_target(sizes))
    }
}

pub struct PillModuleCountdown {
    base: PillModuleBase,
    animation: AnimationState,
    last_status: (bool, String),
    timer: Countdown,
    style: BoxStyle,
}

impl PillModuleTrait for PillModuleCountdown {
    fn draw(&mut self, cr: &Context, rect_width: f64, rect_height: f64, x: f64, y: f64) {
        if self.style == BoxStyle::VerticalPill && self.timer.is_active() {
            let progress = if self.last_status.0 {
                1.0
            } else if self.timer.direction == crate::countdown::CountdownDirection::Down {
                self.timer.progress().clamp(0.0, 1.0)
            } else {
                1.0
            };
            let gauge_color = if self.last_status.0 {
                (1.0, 0.2, 0.2, 1.0)
            } else {
                get_color_gradient(progress * 0.5)
            };
            let symbol = if self.last_status.0 { "󱫌" } else { "󱫡" };

            draw_vertical_gauge(cr, (x, y), rect_width, symbol, &self.last_status.1, progress, gauge_color);
            return;
        }

        if self.last_status.0 {
            let r = 2.0;
            rounded_rect_gradient(&cr, x + PILL_MARGIN / 2.0, y + 3.0, rect_width - PILL_MARGIN, rect_height - 6.0, r, vec![(0.0, get_color_gradient(1.0))], crate::utils::GradientDirection::Horizontal, false, None);
        }

        self.base.draw_centered(&cr, rect_width, rect_height, x, y);
    }

    fn animation_state(&mut self) -> &mut AnimationState {
        &mut self.animation
    }
}

impl PillModuleCountdown {
    pub fn new(style: BoxStyle) -> Self {
        PillModuleCountdown {
            base: PillModuleBase::new(),
            animation: AnimationState::new(),
            last_status: (false, "".into()),
            timer: Countdown::new(),
            style,
        }
    }

    pub fn update_data(&mut self, cr: &cairo::Context) -> (bool, bool) {
        let (status, time) = self.timer.format_custom_duration(); // TODO: Optimizable!
        if self.last_status.0 == status && self.last_status.1 == time {
            return (false, false);
        }

        let target = if self.timer.is_active() {
            if self.style == BoxStyle::VerticalPill {
                self.base.clear();
                (VERTICAL_PILL_MODULE_SIZE, VERTICAL_PILL_MODULE_SIZE)
            } else {
                let w = if status { 1.0 } else { self.timer.get_warning() };
                let icon = if status { "󱫌" } else { "󱫡" };
                let color = if status { (0.0, 0.0, 0.0, 1.0) } else { get_color_gradient(w) };
                let text = format!("{icon} {time}");
                let (layout, sizes) = cr_text_layout(cr, &text, PILL_FONT_SIZE, None).unwrap();
                self.base.set_layout(layout, sizes, text, color);
                sizes
            }
        } else {
            self.base.clear();
            (0.0, 0.0)
        };
        self.last_status = (status, time.clone());

        (true, self.animation.set_target(target))
    }
}

pub struct PillModuleLaptopBattery {
    base: PillModuleBase,
    animation: AnimationState,
    battery: Option<crate::battery::BatteryStats>,
    style: BoxStyle,
    vertical_display: Option<(String, String, (f64, f64, f64, f64))>,
}

impl PillModuleTrait for PillModuleLaptopBattery {
    fn draw(&mut self, cr: &Context, rect_width: f64, rect_height: f64, x: f64, y: f64) {
        if self.style == BoxStyle::VerticalPill {
            if let (Some(battery), Some((icon, eta, color))) =
                (&self.battery, &self.vertical_display)
            {
                draw_vertical_gauge(
                    cr,
                    (x, y),
                    VERTICAL_PILL_MODULE_SIZE,
                    icon,
                    eta,
                    battery.percentage / 100.0,
                    *color,
                );
            }
            return;
        }

        self.base.draw_centered(cr, rect_width, rect_height, x, y);
    }

    fn animation_state(&mut self) -> &mut AnimationState {
        &mut self.animation
    }
}

impl PillModuleLaptopBattery {
    pub fn new(style: BoxStyle) -> Self {
        PillModuleLaptopBattery {
            base: PillModuleBase::new(),
            animation: AnimationState::new(),
            battery: None,
            style,
            vertical_display: None,
        }
    }

    pub fn update_data(
        &mut self,
        cr: &cairo::Context,
        battery: Option<crate::battery::BatteryStats>,
        show_watts: bool,
    ) -> bool {
        self.battery = battery;
        self.vertical_display = None;

        let target = if let Some(bat) = &self.battery {
            if bat.state == crate::battery::BatteryState::FullyCharged {
                self.base.clear();
                (0.0, 0.0)
            } else {
                let total_mins = bat.eta_minutes.unwrap_or_default().ceil() as u64;
                let hours = total_mins / 60;
                let minutes = total_mins % 60;

                let format_eta = |show_minutes: bool| match (hours, minutes) {
                    (0, 0) => "now".to_string(),
                    (0, m) => format!("{}m", m),
                    (1, m) => format!("1h{}m", m),
                    (h, m) => {
                        if !show_minutes {
                            format!("{h}h")
                        } else {
                            format!("{h}h{m}m")
                        }
                    }
                };
                let eta = format_eta(!show_watts);

                let flow = match bat.flow {
                    Some(f) => f.round(),
                    None => 0.0,
                };

                let battery_icon: String = match bat.state {
                    crate::battery::BatteryState::Charging => "󱐋".into(),
                    crate::battery::BatteryState::Discharging => "󰯆".into(),
                    crate::battery::BatteryState::NotCharging => "󱧥".into(),
                    _ => {
                        let slice: &[&str] =
                            &["󰂎", "󰁺", "󰁻", "󰁼", "󰁽", "󰁾", "󰁿", "󰂀", "󰂁", "󰂂", "󰁹"].as_slice();
                        select_icon(0.0, 100.0, bat.percentage, slice)
                            .unwrap()
                            .into()
                    }
                };

                let bat_symb = match (&bat.state, show_watts) {
                    (crate::battery::BatteryState::Charging, true)
                    | (crate::battery::BatteryState::Discharging, true) => {
                        format!("{battery_icon} {eta} / {flow}W")
                    }
                    (crate::battery::BatteryState::Charging, false)
                    | (crate::battery::BatteryState::Discharging, false) => {
                        format!("{battery_icon} {eta}")
                    }
                    _ => battery_icon.clone(),
                };

                let bat_color = match bat.state {
                    crate::battery::BatteryState::Charging => (0.1, 1.0, 0.2, 1.0),
                    crate::battery::BatteryState::Discharging => {
                        get_color_gradient(((100.0 - bat.percentage) / 100.0).max(0.35))
                    }
                    crate::battery::BatteryState::NotCharging => (0.6, 0.6, 1.0, 1.0),
                    crate::battery::BatteryState::FullyCharged => (0.5, 0.5, 0.8, 0.8),
                    _ => (1.0, 1.0, 1.0, 0.4),
                };

                self.vertical_display = Some((battery_icon, format_eta(true), bat_color));

                let (layout, sizes) = cr_text_layout(&cr, &bat_symb, PILL_FONT_SIZE, None).unwrap();
                self.base.set_layout(layout, sizes, bat_symb, bat_color);
                if self.style == BoxStyle::VerticalPill {
                    (VERTICAL_PILL_MODULE_SIZE, VERTICAL_PILL_MODULE_SIZE)
                } else {
                    sizes
                }
            }
        } else {
            self.base.clear();
            (0.0, 0.0)
        };

        // dbg_println!("{}", "PillBattery update_data".blue());
        self.animation.set_target(target);
        true
    }
}

pub struct PillModuleWarnings {
    icons: Vec<AlarmIcon>,
    bases: Vec<PillModuleBase>,
    animation: AnimationState,
    style: BoxStyle,
}

impl PillModuleTrait for PillModuleWarnings {
    fn draw(&mut self, cr: &Context, _rect_width: f64, rect_height: f64, x: f64, y: f64) {
        if self.style == BoxStyle::VerticalPill {
            for (index, icon) in self.icons.iter().enumerate() {
                let gauge_y = y + index as f64 * VERTICAL_PILL_MODULE_SIZE;
                let value = format!("{:.0}%", (icon.warn.clamp(0.0, 1.0) * 100.0).round());
                let color = get_color_gradient(icon.warn);

                draw_vertical_gauge(
                    cr,
                    (x, gauge_y),
                    VERTICAL_PILL_MODULE_SIZE,
                    &icon.symbol,
                    &value,
                    icon.warn,
                    color,
                );
            }
            return;
        }

        let mut x = x + PILL_MARGIN;
        for b in &self.bases {
            let width = b.cached_sizes.unwrap_or_default().0;
            b.draw_centered(cr, width, rect_height, x, y);
            x += width + 4.0;
        }
    }

    fn animation_state(&mut self) -> &mut AnimationState {
        &mut self.animation
    }

    fn get_current_rect(&mut self) -> (f64, f64) {
        let sizes = self.animation_state().current_size;
        sizes
    }
}

impl PillModuleWarnings {
    pub fn new(style: BoxStyle) -> Self {
        PillModuleWarnings {
            icons: Vec::new(),
            bases: Vec::new(),
            animation: AnimationState::new(),
            style,
        }
    }

    pub fn update_data(&mut self, cr: &cairo::Context, icons: Vec<AlarmIcon>) -> (bool, bool) {
        self.icons = icons;
        // self.bases = self.icons.iter().map(|b| )
        let mut w = 0.0;
        self.bases = Vec::new();
        for i in &self.icons {
            // dbg_println!("{} w:{w} icon:{:?} warn:{:?}", "PillWarnings update_data icon".red(), i.symbol, i.warn);
            let (layout, sizes) = cr_text_layout(&cr, &i.symbol, PILL_FONT_SIZE, None).unwrap();
            let color = get_color_gradient(i.warn);
            let mut base = PillModuleBase::new();
            if w > 0.0 { w += 4.0; }
            w += sizes.0;
            base.set_layout(layout, sizes, i.symbol.clone(), color);
            self.bases.push(base);
        }

        let desired = if self.style == BoxStyle::VerticalPill {
            if self.icons.is_empty() {
                (0.0, 0.0)
            } else {
                (VERTICAL_PILL_MODULE_SIZE, (self.icons.len() as f64) * VERTICAL_PILL_MODULE_SIZE)
            }
        } else {
            (w, 20.0)
        };
        let changed = desired != self.animation.target_size;
        if changed {
            (true, self.animation.set_target(desired))
        } else {
            (false, false)
        }
    }
}




pub struct PillModuleSecurity {
    base: PillModuleBase,
    animation: AnimationState,
}

impl PillModuleTrait for PillModuleSecurity {
    fn draw(&mut self, cr: &Context, rect_width: f64, rect_height: f64, x: f64, y: f64) {
        if self.base.cached_layout.is_some() {
            let r = 2.0;
            rounded_rect_gradient(&cr, x + PILL_MARGIN / 2.0, y + 3.0, rect_width - PILL_MARGIN, rect_height - 6.0, r, vec![(0.0, (1.0, 0.58, 0.0, 0.75))], crate::utils::GradientDirection::Horizontal, false, None);
        }

        self.base.draw_centered(&cr, rect_width, rect_height, x, y);
    }

    fn animation_state(&mut self) -> &mut AnimationState {
        &mut self.animation
    }
}

impl PillModuleSecurity {
    pub fn new() -> Self {
        PillModuleSecurity {
            base: PillModuleBase::new(),
            animation: AnimationState::new()
        }
    }

    pub fn update_data(
        &mut self,
        cr: &cairo::Context,
        security: &MicCameraStatus
    ) -> bool {
        let text = security.mic_active.clone().into_iter().map(|s| format!("󰍬 {s}"))
            .chain(security.camera_active.clone().into_iter().map(|s| format!("󰖠 {s}")))
            .collect::<Vec<_>>().join("  ·  ");

        let target = if text.is_empty() {
            self.base.clear();
            (0.0, 0.0)
        } else {
            let (layout, sizes) = cr_text_layout(&cr, &text, PILL_FONT_SIZE, None).unwrap();
            let target = (sizes.0, sizes.1);
            self.base
                .set_layout(layout, target, text, (0.0, 0.0, 0.0, 1.0));
            target
        };

        dbg_println!("{}", "PillSecurity update_data".blue());
        self.animation.set_target(target)
    }
}

pub struct PillModuleNiri {
    base: PillModuleBase,
    animation: AnimationState,
}

impl PillModuleTrait for PillModuleNiri {
    fn draw(&mut self, cr: &Context, rect_width: f64, rect_height: f64, x: f64, y: f64) {
        /* if self.base.cached_layout.is_some() {
            let r = 2.0;
            rounded_rect_gradient(&cr, x + PILL_MARGIN / 2.0, y + 3.0, rect_width - PILL_MARGIN, rect_height - 6.0, r, vec![(0.0, (1.0, 0.58, 0.0, 1.0))], crate::utils::GradientDirection::Horizontal, false, None);
        } */

        self.base.draw_centered(&cr, rect_width, rect_height, x, y);
    }

    fn animation_state(&mut self) -> &mut AnimationState {
        &mut self.animation
    }
}

impl PillModuleNiri {
    pub fn new() -> Self {
        PillModuleNiri {
            base: PillModuleBase::new(),
            animation: AnimationState::new()
        }
    }

    pub fn update_data(
        &mut self,
        cr: &cairo::Context,
        data: Vec<WindowInfo>
    ) -> bool {
        let text = data.clone().into_iter().map(|s| format!("󰺁 {}", s.appid))
            .collect::<Vec<_>>().join("  ·  ");

        let target = if text.is_empty() {
            self.base.clear();
            (0.0, 0.0)
        } else {
            let (layout, sizes) = cr_text_layout(&cr, &text, PILL_FONT_SIZE, None).unwrap();
            let target = (sizes.0, sizes.1);
            self.base
                .set_layout(layout, target, text.clone(), (1.0, 0.3, 0.3, 1.0));
            target
        };

        dbg_println!("{} {}", "PillNiri update_data".blue(), text);
        self.animation.set_target(target);
        true
    }
}


pub struct PillModuleDevices {
    batteries: Vec<BatteryDevice>,
    bases: Vec<PillModuleBase>,
    animation: AnimationState,
    max_percentage: f64,
    style: BoxStyle,
}

impl PillModuleTrait for PillModuleDevices {
    fn draw(&mut self, cr: &Context, _rect_width: f64, rect_height: f64, x: f64, y: f64) {
        if self.style == BoxStyle::VerticalPill {
            for (index, battery) in self.batteries.iter()
                .filter(|battery| battery.percentage <= self.max_percentage)
                .enumerate()
            {
                let icon = Self::icon_for_device(battery);
                let gauge_y = y + index as f64 * VERTICAL_PILL_MODULE_SIZE;
                draw_vertical_gauge(
                    cr,
                    (x, gauge_y),
                    VERTICAL_PILL_MODULE_SIZE,
                    icon,
                    &format!("{:.0}%", battery.percentage.clamp(0.0, 100.0)),
                    battery.percentage / 100.0,
                    get_color_gradient(battery.warn),
                );
            }
            return;
        }

        // rounded_rect_gradient(&cr, x, y, _rect_width, rect_height, 0.0, vec![(0.0, (1.0, 0.0, 0.0, 0.5))], crate::utils::GradientDirection::Horizontal, false, None);

        let mut x = x + PILL_MARGIN;

        for b in &self.bases {
            let width = b.cached_sizes.unwrap_or_default().0;
            b.draw_centered(cr, width, rect_height, x, y);
            x += width + 4.0;
        }
    }

    fn animation_state(&mut self) -> &mut AnimationState {
        &mut self.animation
    }

    fn get_current_rect(&mut self) -> (f64, f64) {
        let sizes = self.animation_state().current_size;
        // dbg_println!("{} current_size:{sizes:?}", "PillDevices get_current_rect".red());
        sizes
    }
}

impl PillModuleDevices {
    pub fn new(max_percentage: f64, style: BoxStyle) -> Self {
        PillModuleDevices {
            batteries: Vec::new(),
            bases: Vec::new(),
            animation: AnimationState::new(),
            max_percentage,
            style,
        }
    }

    pub fn update_data(&mut self, cr: &cairo::Context, batteries: Vec<BatteryDevice>) -> bool {
        let data_changed = self.batteries != batteries;
        self.batteries = batteries;
        
        let mut w = 0.0;
        self.bases = Vec::new();
        for b in &self.batteries {
            if b.percentage <= self.max_percentage {
                let icon = Self::icon_for_device(b);
                let text: String = icon.to_string();
                let (layout, sizes) = cr_text_layout(&cr, &text, PILL_FONT_SIZE, None).unwrap();
                let color = get_color_gradient(b.warn);
                let mut base = PillModuleBase::new();
                if w > 0.0 { w += 4.0; }
                w += sizes.0; // layout.width() as f64;
                base.set_layout(layout, sizes, text.to_owned(), color);
                self.bases.push(base);

                // Percentage
                /* if b.percentage < self.max_percentage {
                    let text: String = format!("{:.0}%", b.percentage).to_string();
                    let (layout, mut sizes) = cr_text_layout(&cr, &text, PILL_FONT_SIZE / 1.9, None).unwrap();
                    sizes = (sizes.0, 10.0);
                    let color = get_color_gradient(b.warn);
                    let mut base = PillModuleBase::new();
                    base.set_vertical(true);
                    if w > 0.0 { w += 4.0; }
                    w += sizes.1; // FIXME: Improve using the assigned value or keep this explicit x/y swap?
                    base.set_layout(layout, sizes, text.to_owned(), color);
                    self.bases.push(base);
                } */

                /* let sizes = (self.batteries.len() as f64 * (PILL_FONT_SIZE + 2.0), 20.0);
                dbg_println!("{} target:{sizes:?}", "PillBatteries update_data".blue());
                self.animation.set_target(sizes); */
            }
        }
        
        let desired = if self.style == BoxStyle::VerticalPill {
            let count = self.batteries.iter()
                .filter(|battery| battery.percentage <= self.max_percentage)
                .count();
            if count == 0 {
                (0.0, 0.0)
            } else {
                (VERTICAL_PILL_MODULE_SIZE, count as f64 * VERTICAL_PILL_MODULE_SIZE)
            }
        } else {
            (w, 20.0)
        };
        let size_changed = desired != self.animation.target_size;
        if size_changed {
            dbg_println!("{} target:{desired:?}", "PillDevices update_data".blue());
            self.animation.set_target(desired);
        }
        data_changed || size_changed
    }

    fn icon_for_device(battery: &BatteryDevice) -> &'static str {
        match (&battery.kind, battery.is_bluetooth) {
            (UPowerDeviceKind::Mouse, true) => "󰦋",
            (UPowerDeviceKind::Mouse, false) => "󰍽",
            (UPowerDeviceKind::Phone, true) => "󰏳",
            (UPowerDeviceKind::Phone, false) => "󰏲",
            (UPowerDeviceKind::Tablet, _) => "",
            (UPowerDeviceKind::RemoteControl, _) => "󰻅",
            (UPowerDeviceKind::Speakers, _) => "󰦢",
            (UPowerDeviceKind::Headphones, true) => "󰥰",
            (UPowerDeviceKind::Headset, true) => "󰥰",
            (UPowerDeviceKind::GamingInput, _) => "󱤙",
            (UPowerDeviceKind::Keyboard, _) => "󰌌",
            (_, true) => "󰂱",
            (_, false) => "󰾰",
        }
    }
}


















pub struct PillNotificationFull {
    appname_base: PillModuleBase,
    body_base: PillModuleBase,
    animation: AnimationState,
    // display-only notification manager
    queue: Vec<crate::notifications::Notification>,
    stack: Vec<crate::notifications::Notification>,
    current: Option<crate::notifications::Notification>,
    current_expire: Option<Instant>,
    display_timeout: Duration,
}

impl PillModuleTrait for PillNotificationFull {
    fn draw(&mut self, cr: &Context, _rect_width: f64, _rect_height: f64, x: f64, y: f64) {
        // self.body_base.draw_centered(&cr, rect_width, rect_height, x, y);

        let x = x + PILL_MARGIN;
        let mut y = y;

        let sizes = self.appname_base.cached_sizes.unwrap_or_default();
        self.appname_base.draw_centered(cr, sizes.0, sizes.1, x, y);
        y += sizes.1 + 4.0;

        let sizes = self.body_base.cached_sizes.unwrap_or_default();
        self.body_base.draw_centered(cr, sizes.0, sizes.1, x, y);
        // *y += sizes.1 + 4.0;
    }

    fn animation_state(&mut self) -> &mut AnimationState {
        &mut self.animation
    }
}

impl PillNotificationFull {
    pub fn new() -> Self {
        PillNotificationFull {
            appname_base: PillModuleBase::new(),
            body_base: PillModuleBase::new(),
            animation: AnimationState::new(),
            queue: Vec::new(),
            stack: Vec::new(),
            current: None,
            current_expire: None,
            display_timeout: Duration::from_secs(3),
        }
    }

    pub fn update_data(&mut self, cr: &cairo::Context, new_notif: Option<crate::notifications::Notification>) -> bool {
        // let new_notif = notifications.first().cloned();
        // let changed = self.last_notification != new_notif;
        /* if changed {
            self.last_notification = new_notif;
            // eprintln!("{} last_notification: {:?}", "PillContainer update_data_notifications".red(), self.last_notification);
            /* match self.last_notification {
                None => { self.mode = PillMode::Normal; }
                Some(_) => { self.mode = PillMode::Notification; }
            } */
        } */

        let target = if let Some(notif) = new_notif {

            let white = (1.0, 1.0, 1.0, 1.0);

            let (appname_layout, appname_sizes) = cr_text_layout(&cr, &notif.app_name, PILL_FONT_SIZE - 3.0, Some(500.0)).unwrap();

            let target = (appname_sizes.0, appname_sizes.1);
            
            self.appname_base.set_layout(appname_layout, target, notif.app_name.to_string(), white);
            
            
            // let datetime = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            // let (datetime_layout, datetime_sizes) = cr_text_layout(&cr, &datetime, PILL_FONT_SIZE, Some(500.0)).unwrap();

            
            // let text: &str = "EXAMPLE NOTIFICATION VERY LONG TEXT THAT SHOULD BE BALANCED AND WRAPPED IN THE PILL, BUT IT'S NOT IMPLEMENTED YET. THIS IS JUST A PLACEHOLDER FOR NOW.";
            let text = if notif.body.is_empty() { notif.summary } else { notif.body };

            let (body_layout, body_sizes) = cr_text_layout(&cr, &text, PILL_FONT_SIZE, Some(500.0)).unwrap();
            let target = (body_sizes.0, body_sizes.1);

            self.body_base.set_layout(body_layout, target, text.to_string(), white);
            // dbg_println!("{} {target:?}", "Notification target".blue());
            (
                appname_sizes.0.max(body_sizes.0),
                appname_sizes.1 + body_sizes.1 + 4.0
            )
        } else {
            self.appname_base.clear();
            self.body_base.clear();
            // dbg_println!("{} zero", "Notification target".blue());
            (0.0, 0.0)
        };

        self.animation.set_target(target)
    }

    // Push a new notification into the display manager. Returns (visible_changed, needs_recalc)
    pub fn push_notification(&mut self, cr: &cairo::Context, notif: crate::notifications::Notification) -> (bool, bool) {
        let mut changed_visible = false;
        let mut needs_recalc = false;

        if notif.replaces_id > 0 {

            // Replace the currently displayed notification immediately, if need to
            if self.current.as_ref().is_some_and(|n| n.id == notif.replaces_id) {
                let _ = self.update_data(cr, Some(notif.clone()));
                self.current_expire = if notif.urgency == 2 {
                    None
                } else {
                    Some(Instant::now() + self.display_timeout)
                };
                self.current = Some(notif);
                return (true, true);
            }

            // Replace a queued notification instead of adding a duplicate, if need to
            if let Some(index) = self.queue.iter().position(|n| n.id == notif.replaces_id) {
                self.queue.remove(index);
                self.queue.insert(0, notif);
                return (false, false);
            }

            // Replace a critical notification stored in the stack, if need to
            if let Some(index) = self.stack.iter().position(|n| n.id == notif.replaces_id) {
                self.stack.remove(index);
                self.stack.push(notif);
                return (false, false);
            }
        }

        let curr_urg = self.current.as_ref().map(|n| n.urgency);

        match (curr_urg, notif.urgency) {
            (None, 0..=1) => {
                // idle, normal -> show
                let _ = self.update_data(cr, Some(notif.clone()));
                self.current = Some(notif);
                self.current_expire = Some(Instant::now() + self.display_timeout);
                changed_visible = true;
                needs_recalc = true;
            }
            (None, 2) => {
                // idle, critical -> show without timeout
                let _ = self.update_data(cr, Some(notif.clone()));
                self.current = Some(notif);
                self.current_expire = None;
                changed_visible = true;
                needs_recalc = true;
            }
            (Some(curr), new) if curr <= 1 && new <= 1 => {
                // showing normal + normal -> replace and reset timer
                let _ = self.update_data(cr, Some(notif.clone()));
                self.current = Some(notif);
                self.current_expire = Some(Instant::now() + self.display_timeout);
                changed_visible = true;
                needs_recalc = true;
            }
            (Some(curr), new) if curr <= 1 && new == 2 => {
                // showing normal + critical -> replace and no timeout
                let _ = self.update_data(cr, Some(notif.clone()));
                self.current = Some(notif);
                self.current_expire = None;
                changed_visible = true;
                needs_recalc = true;
            }
            (Some(curr), new) if curr == 2 && new == 2 => {
                // showing critical + critical -> push on stack
                self.stack.push(notif);
            }
            (Some(curr), new) if curr == 2 && new <= 1 => {
                // showing critical + normal -> ignore new notif
            }
            _ => {
                // fallback: queue it
                self.queue.insert(0, notif);
            }
        }

        (changed_visible, needs_recalc)
    }

    // Tick expiration/rotation. Returns (visible_changed, needs_recalc)
    pub fn tick(&mut self, cr: &cairo::Context) -> (bool, bool) {
        let mut changed = false;
        let mut needs_recalc = false;

        if let Some(exp) = self.current_expire {
            if Instant::now() > exp {
                // current expired
                changed = true;
                if let Some(next) = self.queue.pop() {
                    let _ = self.update_data(cr, Some(next.clone()));
                    self.current = Some(next);
                    self.current_expire = Some(Instant::now() + self.display_timeout);
                    needs_recalc = true;
                } else if let Some(next) = self.stack.pop() {
                    let _ = self.update_data(cr, Some(next.clone()));
                    self.current = Some(next);
                    self.current_expire = None; // criticals from stack keep no timeout
                    needs_recalc = true;
                } else {
                    // nothing to show
                    let _ = self.update_data(cr, None);
                    self.current = None;
                    self.current_expire = None;
                    needs_recalc = true;
                }
            }
        }

        (changed, needs_recalc)
    }

    pub fn dismiss_current(&mut self, cr: &cairo::Context) -> bool {
        if self.current.is_some() {
            if let Some(next) = self.queue.pop() {
                let _ = self.update_data(cr, Some(next.clone()));
                self.current = Some(next);
                self.current_expire = Some(Instant::now() + self.display_timeout);
            } else if let Some(next) = self.stack.pop() {
                let _ = self.update_data(cr, Some(next.clone()));
                self.current = Some(next);
                self.current_expire = None;
            } else {
                let _ = self.update_data(cr, None);
                self.current = None;
                self.current_expire = None;
            }
            return true;
        }
        false
    }

    pub fn current_notification(&self) -> Option<&crate::notifications::Notification> {
        self.current.as_ref()
    }

}




















enum PillMode {
    Normal,
    Notification(u8)
}

pub struct Pill {
    mode: PillMode,
    style: BoxStyle,
    last_notification: Option<crate::notifications::Notification>,
    animation: AnimationState,
    // dummy_surface: cairo::ImageSurface,
    dummy_context: cairo::Context,
    // normal_target: (f64, f64),

    pub needs_redraw: bool,
    pub needs_recalc: bool,

    pill_clock: PillModuleClock,
    pill_battery: PillModuleLaptopBattery,
    pill_warnings: PillModuleWarnings,
    pill_security: PillModuleSecurity,
    pill_niri: PillModuleNiri,
    pill_countdown: PillModuleCountdown,
    pill_devices: PillModuleDevices,

    pill_clock_rect: (f64, f64),
    pill_battery_rect: (f64, f64),
    pill_warnings_rect: (f64, f64),
    pill_security_rect: (f64, f64),
    pill_niri_rect: (f64, f64),
    pill_countdown_rect: (f64, f64),
    pill_devices_rect: (f64, f64),

    pill_notification_full: PillNotificationFull,
    // pill_notification_full_rect: (f64, f64)
}

impl PillModuleTrait for Pill {
    fn animation_state(&mut self) -> &mut AnimationState {
        &mut self.animation
    }

    fn draw(&mut self, cr: &Context, _rect_width: f64, rect_height: f64, x: f64, y: f64) {
        match self.mode {
            PillMode::Normal => self.draw_normal(cr, _rect_width, rect_height, x, y),
            PillMode::Notification(_) => self.draw_notification(cr, _rect_width, rect_height, x, y)
        }
        self.needs_redraw = false;
    }

    fn step_animation(&mut self) -> bool {
        let mut animating = self.animation.step();

        for module in self.normal_modules_mut() {
            animating |= module.step_animation();
        }

        animating |= self.pill_notification_full.step_animation();
        animating
    }

    fn get_current_rect(&mut self) -> (f64, f64) {
        self.animation.current_size
    }

    fn get_desired_rect(&mut self) -> (f64, f64) {
        self.animation.target_size
    }
}

impl Pill {
    pub fn new(config: &Config) -> Self {
        let dummy_surface = ImageSurface::create(Format::ARgb32, 1, 1).unwrap();
        let dummy_context = Context::new(&dummy_surface).unwrap();
        Pill {
            mode: PillMode::Normal,
            style: config.style,
            last_notification: None,
            animation: AnimationState::new(),
            // dummy_surface,
            dummy_context,

            needs_redraw: true,
            needs_recalc: true,

            pill_clock: PillModuleClock::new(),
            pill_battery: PillModuleLaptopBattery::new(config.style),
            pill_warnings: PillModuleWarnings::new(config.style),
            pill_security: PillModuleSecurity::new(),
            pill_niri: PillModuleNiri::new(),
            pill_countdown: PillModuleCountdown::new(config.style),
            pill_devices: PillModuleDevices::new(config.show_devices_battery_max_level, config.style),
            pill_notification_full: PillNotificationFull::new(),    
            pill_clock_rect: (0.0, 0.0),
            pill_battery_rect: (0.0, 0.0),
            pill_warnings_rect: (0.0, 0.0),
            pill_security_rect: (0.0, 0.0),
            pill_niri_rect: (0.0, 0.0),
            pill_countdown_rect: (0.0, 0.0),
            pill_devices_rect: (0.0, 0.0),
            // pill_notification_full_rect: (0.0, 0.0)
        }
    }

    pub fn update_data_clock(&mut self) -> bool {
        let changed = self.pill_clock.update_data(&self.dummy_context);
        if changed.1 {
            self.pill_clock_rect = self.pill_clock.get_current_rect();
            self.needs_recalc = true;
        }
        if changed.0 { self.needs_redraw = true; }
        return changed.0 || changed.1
    }

    pub fn set_countdown (&mut self, input: &str) -> Result<u64, &'static str> {
        self.pill_countdown.timer.fill_from_timespan(input) // FIXME: this should be in the pill itself
    }

    /* pub fn is_countdown_active (&self) -> bool {
        self.pill_countdown.timer.is_active()
    } */

    pub fn update_data_battery(&mut self, battery: Option<crate::battery::BatteryStats>, show_watts: bool) -> bool {
        let changed = self.pill_battery.update_data(&self.dummy_context, battery, show_watts);
        if changed { self.pill_battery_rect = self.pill_battery.get_current_rect(); }
        return changed
    }

    pub fn update_data_warnings(&mut self, icons: &HashMap<String, AlarmIcon>) -> bool {
        let icons: Vec<AlarmIcon> = icons.values().cloned().filter(|icon| icon.symbol != "󱫡" && icon.symbol != "󱫌").collect();
        let changed = self.pill_warnings.update_data(&self.dummy_context, icons);
        if changed.1 {
            self.pill_warnings_rect = self.pill_warnings.get_current_rect();
            self.needs_recalc = true;
        }
        if changed.0 { self.needs_redraw = true; }
        return changed.0 || changed.1
    }

    pub fn update_data_countdown(&mut self) -> bool {
        let changed = self.pill_countdown.update_data(&self.dummy_context);
        if changed.1 {
            self.pill_countdown_rect = self.pill_countdown.get_current_rect();
            self.needs_recalc = true;
        }
        if changed.0 { self.needs_redraw = true; }
        return changed.0 || changed.1
    }

    pub fn update_data_security(&mut self, security: &MicCameraStatus) -> bool {
        let changed = self.pill_security.update_data(&self.dummy_context, security);
        if changed {
            self.pill_security_rect = self.pill_security.get_current_rect();
            self.needs_recalc = true; // Well, to have the same width on change is very unlikely, I can set true without check
            self.needs_redraw = true;
        }
        changed
    }

    pub fn update_data_niri(&mut self, data: Vec<WindowInfo>) -> bool {
        let changed = self.pill_niri.update_data(&self.dummy_context, data);
        if changed {
            self.pill_niri_rect = self.pill_niri.get_current_rect();
            self.needs_recalc = true; // Well, to have the same width on change is very unlikely, I can set true without check
            self.needs_redraw = true;
        }
        changed
    }

    pub fn update_data_devices(&mut self, batteries: Vec<BatteryDevice>) -> bool {
        let changed = self.pill_devices.update_data(&self.dummy_context, batteries);
        if changed {
            // eprintln!("{}", format!("old_rect {:?}   new_rect {:?}    to be updated? {}", self.pill_devices_rect, new_rect, self.pill_devices_rect != new_rect).red());
            if self.pill_devices_rect != self.pill_devices.get_desired_rect() {
                self.pill_devices_rect = self.pill_devices.get_current_rect();
                self.needs_recalc = true;
            }
            self.needs_redraw = true;
        }
        return changed
    }
    
    // Notification management wrappers
    pub fn push_notification(&mut self, notif: crate::notifications::Notification) -> (bool, bool) {
        let prev = self.pill_notification_full.current_notification().cloned();
        let res = self.pill_notification_full.push_notification(&self.dummy_context, notif);
        let now = self.pill_notification_full.current_notification().cloned();
        if prev != now {
            if let Some(n) = now {
                self.mode = PillMode::Notification(n.urgency);
                self.animation.set_target(self.pill_notification_full.get_desired_rect());
            } else {
                self.mode = PillMode::Normal;
                self.needs_recalc = true;
            }
            self.needs_redraw = true;
        }
        res
    }

    pub fn tick_notifications(&mut self) -> (bool, bool) {
        let prev = self.pill_notification_full.current_notification().cloned();
        let res = self.pill_notification_full.tick(&self.dummy_context);
        let now = self.pill_notification_full.current_notification().cloned();
        if prev != now {
            if let Some(n) = now {
                self.mode = PillMode::Notification(n.urgency);
                self.animation.set_target(self.pill_notification_full.get_desired_rect());
            } else {
                self.mode = PillMode::Normal;
                self.needs_recalc = true;
            }
            self.needs_redraw = true;
        }
        res
    }

    pub fn dismiss_current_notification(&mut self) -> bool {
        let prev = self.pill_notification_full.current_notification().cloned();
        let res = self.pill_notification_full.dismiss_current(&self.dummy_context);
        let now = self.pill_notification_full.current_notification().cloned();
        if prev != now {
            if let Some(n) = now {
                self.mode = PillMode::Notification(n.urgency);
                self.animation.set_target(self.pill_notification_full.get_desired_rect());
            } else {
                self.mode = PillMode::Normal;
                self.needs_recalc = true;
            }
            self.needs_redraw = true;
        }
        res
    }
    
    pub fn update_data_notifications(&mut self, notifications: &Vec<crate::notifications::Notification>) -> bool {
        // eprintln!("{} {}", "Updating notifications vec, len".red(), notifications.len());
        let new_notif = notifications.first().cloned();
        let changed = self.last_notification != new_notif;
        // eprintln!("{} len {} changed {changed}", "Updating notifications vec".red(), notifications.len());

        if changed {
            let _ = self.pill_notification_full.update_data(&self.dummy_context, new_notif);
            self.last_notification = notifications.first().cloned();

            if self.last_notification.is_some() {
                self.mode = PillMode::Notification(self.last_notification.as_ref().unwrap().urgency);
                self.animation.set_target(self.pill_notification_full.get_desired_rect());
            } else {
                self.mode = PillMode::Normal;
                // self.recalculate_normal_target();
                // eprintln!("{} len {} changed {changed} needs_recalc true", "Updating notifications vec".red(), notifications.len());
                self.needs_recalc = true;
            }

            // eprintln!("{} len {} changed {changed} needs_redraw true", "Updating notifications vec".red(), notifications.len());
            self.needs_redraw = true;
        }

        // eprintln!("{} {:?}", "Now last_notification is ".red(), self.last_notification);

        changed
    }

    pub fn get_bg_color(&self) -> (f64, f64, f64, f64) {
        match self.mode {
            PillMode::Notification(2) => (0.5, 0.08, 0.08, 0.85), // (0.3, 0.15, 0.2, 0.85),
            _ => (0.08, 0.08, 0.12, 0.85) // (0.1, 0.1, 0.15, 0.85)
        }
    }

    fn draw_notification(&mut self, cr: &Context, _rect_width: f64, rect_height: f64, x: f64, y: f64) {
        self.pill_notification_full.draw(&cr, _rect_width, rect_height, x, y);
    }

    fn draw_normal(&mut self, cr: &Context, _rect_width: f64, rect_height: f64, x: f64, y: f64) {
        self.sync_child_rects_for_draw();

        if self.style == BoxStyle::VerticalPill {
            let mut rects = self.normal_rects_mut();
            rects.reverse();

            let mut active_height = 0.0;
            for (rect, _) in rects.iter_mut() {
                if rect.0 > 0.0 {
                    active_height += rect.1.max(VERTICAL_PILL_MODULE_SIZE);
                }
            }
            let mut module_y = y + rect_height - PILL_MARGIN - active_height;

            for (rect, module) in rects {
                if rect.0 > 0.0 {
                    let module_height = rect.1.max(VERTICAL_PILL_MODULE_SIZE);
                    module.draw(cr, VERTICAL_PILL_MODULE_SIZE, module_height, x, module_y);
                    module_y += module_height;
                }
            }
        } else {
            let mut module_x = x;
            for (rect, module) in self.normal_rects_mut() {
                if rect.0 > 0.0 {
                    module.draw(cr, rect.0, rect_height, module_x, y);
                    module_x += rect.0;
                }
            }
        }
    }

    fn normal_modules_mut(&mut self) -> [&mut dyn PillModuleTrait; 7] {
        [
            &mut self.pill_clock,
            &mut self.pill_battery,
            &mut self.pill_warnings,
            &mut self.pill_security,
            &mut self.pill_niri,
            &mut self.pill_countdown,
            &mut self.pill_devices,
        ]
    }

    fn normal_rects_mut(&mut self) -> [(&mut (f64, f64), &mut dyn PillModuleTrait); 7] {
        [
            (&mut self.pill_clock_rect, &mut self.pill_clock),
            (&mut self.pill_battery_rect, &mut self.pill_battery),
            (&mut self.pill_countdown_rect, &mut self.pill_countdown),
            (&mut self.pill_security_rect, &mut self.pill_security),
            (&mut self.pill_devices_rect, &mut self.pill_devices),
            (&mut self.pill_warnings_rect, &mut self.pill_warnings),
            (&mut self.pill_niri_rect, &mut self.pill_niri),
        ]
    }

    pub fn recalculate_normal_target(&mut self) {
        self.needs_recalc = false;

        let rect_width = self
            .normal_modules_mut()
            .into_iter()
            .map(|module| module.get_desired_rect().0)
            .filter(|width| *width > 0.0)
            .sum::<f64>();

        dbg_println!("{} recalculate_normal_target rect_width:{rect_width:?}", "PillContainer".blue());
        dbg_println!("{} recalculate_normal_target rects: clock:{:?} battery:{:?} warnings:{:?} countdown:{:?} security:{:?} niri:{:?} devices:{:?}", "PillContainer".blue(), self.pill_clock_rect, self.pill_battery_rect, self.pill_warnings_rect, self.pill_countdown_rect, self.pill_security_rect, self.pill_niri_rect, self.pill_devices_rect);

        let rect_height = if self.style == BoxStyle::VerticalPill {
            let mut total_height = 0.0;
            let mut modules = self.normal_modules_mut();
            for module in modules.iter_mut() {
                let desired = module.get_desired_rect();
                if desired.0 > 0.0 {
                    total_height += desired.1.max(VERTICAL_PILL_MODULE_SIZE);
                }
            }
            total_height.max(VERTICAL_PILL_MODULE_SIZE)
        } else {
            26.0
        };
        let fake_width = if self.style == BoxStyle::VerticalPill {
            60.0
        } else {
            rect_width - PILL_MARGIN * 2.0
        };

        match self.mode {
            PillMode::Normal => {
                self.animation.set_target((fake_width, rect_height));
            }
            PillMode::Notification(_) => {
                // I don't want to change the target when in notification mode, so I cache the value and restore it when switching back to normal mode
            }
        }
    }

    fn sync_child_rects_for_draw(&mut self) {
        for (rect, module) in self.normal_rects_mut() {
            *rect = module.get_current_rect();
        }
    }
}

pub fn draw_vertical_gauge(
    cr: &Context,
    position: (f64, f64),
    size: f64,
    center_symbol: &str,
    bottom_text: &str,
    gauge_value: f64,
    gauge_color: (f64, f64, f64, f64),
) {
    let (x, y) = position;
    let cx = x + size / 2.0;
    let cy = y + size * 23.0 / 60.0;
    let radius = size * 18.0 / 60.0;
    let start = 135.0_f64.to_radians();
    let sweep = std::f64::consts::TAU * 0.75;

    /* cr.set_source_rgba(1.0, 1.0, 1.0, 0.14);
    cr.set_line_width((size * 3.5 / 60.0).max(2.0));
    cr.arc(cx, cy, radius, start, start + sweep);
    cr.stroke().unwrap();

    cr.set_source_rgba(gauge_color.0, gauge_color.1, gauge_color.2, gauge_color.3);
    cr.arc(cx, cy, radius, start, start + sweep * gauge_value.clamp(0.0, 1.0));
    cr.stroke().unwrap(); */

    let (symbol_layout, symbol_size) = cr_text_layout(cr, center_symbol, PILL_FONT_SIZE * 1.4, None).unwrap();
    cr.set_source_rgba(gauge_color.0, gauge_color.1, gauge_color.2, gauge_color.3);
    cr.move_to(cx - symbol_size.0 / 2.0, cy - symbol_size.1 / 2.0);
    pangocairo::functions::show_layout(cr, &symbol_layout);

    /* let (value_layout, value_size) = cr_text_layout(cr, bottom_text, PILL_FONT_SIZE, None).unwrap();
    let circle_bottom = cy + radius;
    cr.move_to(cx - value_size.0 / 2.0, circle_bottom - value_size.1 / 2.0);
    pangocairo::functions::show_layout(cr, &value_layout); */
}