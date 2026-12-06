use eframe::egui::{Color32, CornerRadius, Frame, Label, Margin, RichText, Ui, Vec2, vec2};

#[derive(Default)]
pub struct FramedLabel {
    text: String,
    color: Color32,
    fill: Color32,
    corner_radius: CornerRadius,
    size: Vec2,
    inner_margin: Margin,
}

#[allow(dead_code)]
impl FramedLabel {
    const DEFAULT_WIDTH: f32 = 30.0;
    const DEFAULT_HEIGHT: f32 = 30.0;
    const DEFAULT_SIZE: Vec2 = vec2(Self::DEFAULT_WIDTH, Self::DEFAULT_HEIGHT);
    const DEFAULT_COLOR: Color32 = Color32::from_gray(30);
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: Color32::WHITE,
            fill: Self::DEFAULT_COLOR,
            corner_radius: Default::default(),
            size: Self::DEFAULT_SIZE,
            inner_margin: Margin::ZERO,
        }
    }
    pub fn color(mut self, color: Color32) -> Self {
        self.color = color;
        self
    }
    pub fn fill(mut self, fill: Color32) -> Self {
        self.fill = fill;
        self
    }
    pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self {
        self.corner_radius = corner_radius;
        self
    }
    pub fn size(mut self, size: impl Into<Vec2>) -> Self {
        self.size = size.into();
        self
    }
    pub fn inner_margin(mut self, inner_margin: Margin) -> Self {
        self.inner_margin = inner_margin;
        self
    }
    pub fn show(&self, ui: &mut Ui) {
        Frame::new()
            .fill(self.fill)
            .corner_radius(self.corner_radius)
            .inner_margin(self.inner_margin)
            .show(ui, |ui| {
                ui.add_sized(
                    self.size,
                    Label::new(RichText::new(&self.text).color(self.color)),
                );
            });
        // ORIGINAL COPY / OLD VERSION
        // Frame::new()
        //     .fill(Self::BUTTON_COLOR)
        //     .corner_radius(0)
        //     .show(ui, |ui| {
        //         ui.add_sized(
        //             [ui.available_width(), Self::FRAMED_LABEL_HEIGHT],
        //             Label::new(
        //                 RichText::new(&task.title).color(Color32::WHITE),
        //             ),
        //         );
        //     });
    }
}
