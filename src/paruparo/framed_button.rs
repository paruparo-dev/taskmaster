use eframe::egui::{Button, Color32, CornerRadius, Response, Sense, Ui, Vec2, vec2};

const DEFAULT_WIDTH: f32 = 30.0;
const DEFAULT_HEIGHT: f32 = 30.0;
const DEFAULT_SIZE: Vec2 = vec2(DEFAULT_WIDTH, DEFAULT_HEIGHT);
const DEFAULT_FILL: Color32 = Color32::from_gray(30);

pub struct FramedButton {
	center_text: String,
	left_text: String,
	right_text: String,
	size: Vec2,
	min_size: Vec2,
	fill: Color32,
	corner_radius: CornerRadius,
	sense: Sense,
}

#[allow(dead_code)]
impl FramedButton {
	pub fn new() -> Self {
		Self {
			center_text: String::default(),
			left_text: String::default(),
			right_text: String::default(),
			size: DEFAULT_SIZE,
			min_size: DEFAULT_SIZE,
			fill: DEFAULT_FILL,
			corner_radius: CornerRadius::ZERO,
			sense: Sense::click(),
		}
	}
	pub fn center_text(mut self, text: impl Into<String>) -> Self {
		self.center_text = text.into();
		self
	}
	pub fn left_text(mut self, text: impl Into<String>) -> Self {
		self.left_text = text.into();
		self
	}
	pub fn right_text(mut self, text: impl Into<String>) -> Self {
		self.right_text = text.into();
		self
	}
	pub fn size(mut self, size: impl Into<Vec2>) -> Self {
		self.size = size.into();
		self
	}
	pub fn width(mut self, width: f32) -> Self {
		self.size.x = width;
		self
	}
	pub fn height(mut self, height: f32) -> Self {
		self.size.y = height;
		self
	}
	pub fn min_size(mut self, min_size: impl Into<Vec2>) -> Self {
		self.min_size = min_size.into();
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
	pub fn sense(mut self, sense: Sense) -> Self {
		self.sense = sense;
		self
	}
	pub fn show(&mut self, ui: &mut Ui) -> Response {
		ui.add_sized(
			self.size,
			Button::new(&self.center_text)
				.left_text(&self.left_text)
				.right_text(&self.right_text)
				.min_size(self.min_size)
				.fill(self.fill)
				.corner_radius(self.corner_radius)
				.sense(self.sense),
		)
		// ORIGINAL COPY / OLD VERSION
		// let open_task_button = ui.add_sized(
		//     [ui.available_width(), Self::BUTTON_HEIGHT],
		//     Button::new("")
		//         .left_text(&task.title)
		//         .min_size(Self::BUTTON_SIZE)
		//         .fill(Self::BUTTON_COLOR)
		//         .corner_radius(0)
		//         .sense(Sense::click_and_drag()),
		// );
		// if open_task_button.clicked() {
		//     self.opened_task_id = Some(task.id);
		// }
	}
}
