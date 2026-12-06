use eframe::egui::{
    Color32, ComboBox, CornerRadius, IdSalt, Margin, Ui, Vec2, style::StyleModifier,
};
use strum::IntoEnumIterator;

pub trait MyComboBoxOption: PartialEq + Clone + IntoEnumIterator {
    fn value(&self) -> Self {
        self.clone()
    }
    fn as_str<'a>(&self) -> &'a str;
    fn all() -> Vec<Self> {
        Self::iter().collect()
    }
}

pub struct MyComboBox<T: MyComboBoxOption> {
    id: IdSalt,
    size: Vec2,
    corner_radius: CornerRadius,
    bg_fill: Color32,
    options_margin: Margin,
    options_spacing: Vec2,
    options: Vec<T>,
    popup_style: StyleModifier,
}

impl<T: MyComboBoxOption> Default for MyComboBox<T> {
    fn default() -> Self {
        Self {
            id: IdSalt::new("my_combo_box"),
            size: Default::default(),
            corner_radius: Default::default(),
            bg_fill: Default::default(),
            options_margin: Default::default(),
            options_spacing: Default::default(),
            options: Default::default(),
            popup_style: Default::default(),
        }
    }
}

#[allow(dead_code)]
impl<T: MyComboBoxOption> MyComboBox<T> {
    pub fn new(id: String) -> Self {
        Self {
            id: IdSalt::new(id),
            size: Default::default(),
            corner_radius: Default::default(),
            bg_fill: Default::default(),
            options_margin: Default::default(),
            options_spacing: Default::default(),
            options: Default::default(),
            popup_style: Default::default(),
        }
    }
    pub fn size(mut self, size: Vec2) -> Self {
        self.size = size;
        self
    }
    pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self {
        self.corner_radius = corner_radius;
        self
    }
    pub fn bg_fill(mut self, color: Color32) -> Self {
        self.bg_fill = color;
        self
    }
    pub fn options_margin(mut self, margin: Margin) -> Self {
        self.options_margin = margin;
        self
    }
    pub fn options_spacing(mut self, spacing: Vec2) -> Self {
        self.options_spacing = spacing;
        self
    }
    pub fn options(mut self, options: Vec<T>) -> Self {
        self.options = options;
        self
    }
    pub fn popup_style(mut self, popup_style: StyleModifier) -> Self {
        self.popup_style = popup_style;
        self
    }
    pub fn show(&mut self, ui: &mut Ui, current_value: &mut T) {
        ui.scope(|ui| {
            ui.visuals_mut().widgets.inactive.corner_radius = self.corner_radius;
            ui.visuals_mut().widgets.hovered.corner_radius = self.corner_radius;
            ui.visuals_mut().widgets.active.corner_radius = self.corner_radius;
            ui.visuals_mut().widgets.open.corner_radius = self.corner_radius;
            ui.visuals_mut().widgets.inactive.weak_bg_fill = self.bg_fill;
            ui.style_mut().spacing.interact_size = self.size;
            ComboBox::from_id_salt(self.id)
                .selected_text(current_value.as_str())
                .popup_style(self.popup_style.clone())
                .show_ui(ui, |ui| {
                    ui.visuals_mut().widgets.inactive.corner_radius = self.corner_radius;
                    ui.visuals_mut().widgets.hovered.corner_radius = self.corner_radius;
                    ui.visuals_mut().widgets.active.corner_radius = self.corner_radius;
                    ui.visuals_mut().widgets.open.corner_radius = self.corner_radius;
                    for option in &self.options {
                        ui.selectable_value(current_value, option.value(), option.as_str());
                    }
                });
        });
        // ORIGINAL COPY / OLD VERSION
        // ui.scope(|ui| {
        //     let radius = CornerRadius::same(0);
        //     ui.visuals_mut().widgets.inactive.corner_radius = radius;
        //     ui.visuals_mut().widgets.hovered.corner_radius = radius;
        //     ui.visuals_mut().widgets.active.corner_radius = radius;
        //     ui.visuals_mut().widgets.open.corner_radius = radius;
        //     ui.visuals_mut().widgets.inactive.weak_bg_fill =
        //         Self::BUTTON_COLOR;
        //     ui.style_mut().spacing.interact_size.y = Self::BUTTON_HEIGHT;
        //     ComboBox::from_id_salt(format!("task_{}_status", task.id))
        //         .selected_text(task.status.as_str())
        //         .popup_style(StyleModifier::new(|s| {
        //             s.visuals.menu_corner_radius = CornerRadius::same(0);
        //             s.spacing.menu_margin = Margin::ZERO;
        //             s.spacing.item_spacing = Vec2::ZERO;
        //             // s.spacing.interact_size = Self::BUTTON_SIZE;
        //         }))
        //         .show_ui(ui, |ui| {
        //             ui.visuals_mut().widgets.inactive.corner_radius =
        //                 radius;
        //             ui.visuals_mut().widgets.hovered.corner_radius = radius;
        //             ui.visuals_mut().widgets.active.corner_radius = radius;
        //             ui.visuals_mut().widgets.open.corner_radius = radius;
        //             ui.selectable_value(
        //                 &mut task.status,
        //                 TaskStatus::Planned,
        //                 TaskStatus::Planned.as_str(),
        //             );
        //             ui.selectable_value(
        //                 &mut task.status,
        //                 TaskStatus::InProgress,
        //                 TaskStatus::InProgress.as_str(),
        //             );
        //             ui.selectable_value(
        //                 &mut task.status,
        //                 TaskStatus::Completed,
        //                 TaskStatus::Completed.as_str(),
        //             );
        //         });
        // });
    }
}
